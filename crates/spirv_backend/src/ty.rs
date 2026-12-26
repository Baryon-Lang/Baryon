//! How each type is held in a kernel, and what of it is not supported there.
//!
//! In a variable or a value, a type is a SPIR-V number, condition, record or array. In device
//! memory it lies exactly as `types::layout` says, as it does on the host, since a copy between
//! the two moves bytes unchanged.
//!
//! A struct a loop takes as an argument may have fields a kernel cannot hold, such as a text
//! beside the array the loop fills. An unsigned number that is always 0 stands for such a field,
//! and the statement that uses the field itself is what is not supported.

use crate::Unsupported;
use crate::function::Writer;
use crate::module::Id;
use types::{Declared, Layout, Primitive, Type, TypeKind};

/// What kind of number a scalar is, which picks the instruction for each operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Number {
    /// A `bool`.
    Bool,
    /// An integer, or an enum's variant number.
    Integer {
        /// Its width.
        bits: u32,
        /// Whether it can be negative.
        signed: bool,
    },
    /// A float of this width.
    Float(u32),
}

/// How a kernel holds a type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Form<'db> {
    /// It holds nothing, as `None` does.
    Nothing,
    /// One number.
    Number(Number),
    /// A tuple's items, a struct's fields, or a complex number's two parts. The form of an item
    /// or a field may be an error: [`Writer::stand_in`] is held in its place.
    Record(Vec<Type<'db>>),
    /// A `Fixed` array.
    Fixed {
        /// Its element type.
        element: Type<'db>,
        /// Its length in each dimension.
        lengths: Vec<u64>,
    },
    /// A device array's handle: 64-bit words, in the order [`header`] numbers them.
    Handle {
        /// Its element type.
        element: Type<'db>,
        /// Its number of dimensions.
        rank: u32,
    },
}

/// The kind of the number that stands for a field a kernel cannot hold.
const STAND_IN: Number = Number::Integer {
    bits: 32,
    signed: false,
};

/// Where each word of a device array's handle lies, as `types::layout` lays it out.
pub(crate) mod header {
    /// The device address of the first element. Word 0 is the runtime's own.
    pub(crate) const ADDRESS: u32 = 1;

    /// The length of `dimension`.
    pub(crate) fn length(dimension: u32) -> u32 {
        2 + dimension
    }

    /// The stride of `dimension`, in elements, of an array of `rank` dimensions.
    pub(crate) fn stride(rank: u32, dimension: u32) -> u32 {
        2 + rank + dimension
    }

    /// How many words the handle of an array of `rank` dimensions has.
    pub(crate) fn words(rank: u32) -> u32 {
        2 + 2 * rank
    }
}

impl<'db> Writer<'_, 'db> {
    /// The error that a kernel cannot hold a value of type `ty`.
    pub(crate) fn no_type(&self, ty: Type<'db>) -> Unsupported {
        Unsupported::new(format!("a value of type `{}`", ty.display(self.db)))
    }

    /// How a kernel holds `ty`.
    pub(crate) fn form(&self, ty: Type<'db>) -> Result<Form<'db>, Unsupported> {
        let record = |fields: Vec<Type<'db>>| {
            let nothing = |&field: &Type<'db>| self.form(field) == Ok(Form::Nothing);
            if fields.is_empty() || fields.iter().any(nothing) {
                return Err(self.no_type(ty));
            }
            Ok(Form::Record(fields))
        };
        match ty.kind(self.db) {
            TypeKind::None => Ok(Form::Nothing),
            TypeKind::Primitive(Primitive::Bool) => Ok(Form::Number(Number::Bool)),
            TypeKind::Primitive(Primitive::Integer(integer)) => Ok(Form::Number(Number::Integer {
                bits: integer.bits(),
                signed: integer.is_signed(),
            })),
            TypeKind::Primitive(Primitive::Float(float)) => {
                Ok(Form::Number(Number::Float(float.bits())))
            }
            TypeKind::Primitive(Primitive::Complex(_)) => match self.complex_part(ty) {
                Some(part) => record(vec![part, part]),
                None => Err(self.no_type(ty)),
            },
            TypeKind::Quantity { value, .. } => self.form(*value),
            TypeKind::Tuple(items) => record(items.clone()),
            TypeKind::Struct(nominal) => match (self.program.declared)(nominal) {
                Declared::Struct(fields) => record(fields),
                Declared::Enum { .. } => Err(self.no_type(ty)),
            },
            TypeKind::Enum(_) => {
                let bytes = self.layout(ty)?.size();
                let bits = u32::try_from(bytes * 8).map_err(|_| self.no_type(ty))?;
                Ok(Form::Number(Number::Integer {
                    bits,
                    signed: false,
                }))
            }
            TypeKind::Fixed { element, shape } if shape.elements() > 0 => Ok(Form::Fixed {
                element: *element,
                lengths: shape.lengths().to_vec(),
            }),
            TypeKind::DeviceArray { element, rank } => Ok(Form::Handle {
                element: *element,
                rank: *rank,
            }),
            _ => Err(self.no_type(ty)),
        }
    }

    /// Whether something has to happen when a `ty` goes away: its own `__del__`, one of a part
    /// of it, or giving back a device array's memory. A part a kernel cannot hold may own
    /// anything, so it counts as one that does.
    pub(crate) fn owns(&self, ty: Type<'db>) -> Result<bool, Unsupported> {
        if let TypeKind::Struct(nominal) = ty.kind(self.db)
            && (self.program.destructor)(nominal)
        {
            return Ok(true);
        }
        match self.form(ty)? {
            Form::Nothing | Form::Number(_) => Ok(false),
            Form::Handle { .. } => Ok(true),
            Form::Fixed { element, .. } => self.owns(element),
            Form::Record(fields) => {
                for field in fields {
                    if self.form(field).is_err() || self.owns(field)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }

    /// The kind of number `ty` is.
    pub(crate) fn number(&self, ty: Type<'db>) -> Result<Number, Unsupported> {
        match self.form(ty)? {
            Form::Number(number) => Ok(number),
            _ => Err(self.no_type(ty)),
        }
    }

    /// The size and alignment of a `ty` in memory.
    pub(crate) fn layout(&self, ty: Type<'db>) -> Result<Layout, Unsupported> {
        types::layout(self.db, ty, self.program.declared).map_err(|_| self.no_type(ty))
    }

    /// The SPIR-V type that holds a `ty` in a variable or a value.
    pub(crate) fn held(&mut self, ty: Type<'db>) -> Result<Id, Unsupported> {
        Ok(match self.form(ty)? {
            Form::Nothing => self.module.void(),
            Form::Number(number) => self.scalar(number),
            Form::Record(fields) => {
                let members = fields
                    .into_iter()
                    .map(|field| match self.form(field) {
                        Ok(_) => self.held(field),
                        Err(_) => Ok(self.scalar(STAND_IN)),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                self.module.structure(&members)
            }
            Form::Fixed { element, lengths } => {
                let element = self.held(element)?;
                self.module.array(element, lengths.iter().product())
            }
            Form::Handle { rank, .. } => {
                let word = self.module.integer(64);
                self.module
                    .structure(&vec![word; header::words(rank) as usize])
            }
        })
    }

    /// What a record holds in the place of a field of a type a kernel cannot hold.
    pub(crate) fn stand_in(&mut self) -> Id {
        self.module.constant(32, 0)
    }

    /// The SPIR-V type of a scalar in a variable or a value.
    pub(crate) fn scalar(&mut self, number: Number) -> Id {
        match number {
            Number::Bool => self.module.bool(),
            Number::Integer { bits, .. } => self.module.integer(bits),
            Number::Float(bits) => self.module.float(bits),
        }
    }
}

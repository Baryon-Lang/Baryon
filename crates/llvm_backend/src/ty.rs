//! How each language type is represented in LLVM IR.
//!
//! The representations follow the memory layouts in [`types::layout`], so a value the backend
//! stores has the size and alignment every other stage expects:
//!
//! | Type | LLVM type |
//! | --- | --- |
//! | `bool` | `i1` in registers, which LLVM stores as one byte |
//! | `i8` … `i64`, `u8` … `u64` | `i8` … `i64`; LLVM integers carry no sign, the operations do |
//! | `f32`, `f64` | `float`, `double` |
//! | `complex64`, `complex128` | `{ float, float }`, `{ double, double }`: the real part, then the imaginary part |
//! | an enum without data | the unsigned integer its layout gives it, such as `i8` |
//! | a tuple, or a struct | a literal structure of its items or fields in declaration order |
//! | a lambda that reads variables | a tuple of them |
//! | `None` | `{}`, no bytes, as an item, a field or an element; nothing on its own: a function returning it returns `void` |
//! | `Fixed[T, (n, m)]` | nested arrays `[n x [m x T]]`, row-major (decision 0008) |
//! | `Raises[T, E1 \| E2]` | `{ i8, [n x iA] }`: the tag, then room for the largest of `T` and the errors |
//! | `Array[T, rank]` | its header `{ ptr, [rank x i64], [rank x i64] }`: the elements, each length, each stride |
//! | `DeviceArray[T, rank]` | `{ ptr, i64, [rank x i64], [rank x i64] }`: the runtime's handle, the address on the device, each length, each stride |
//! | `T \| None` | `{ T, i1 }`: the value, then whether it is present; `None` is all zeros |
//! | `T \| None` where `T` is a struct that holds itself (decision 0076) | `ptr`: the `T` on the heap, null for `None` |
//! | `A \| B \| C`, a union (decision 0032) | `{ iT, [n x iA] }`: the tag, then room for the largest member (the `unions` module) |
//! | `str` | `{ ptr, i64 }`: the bytes, then the length word with its two flags (decision 0022) |
//!
//! A list is the header `crate::list::HEADER`. Any other type is [`Unsupported`].

use crate::text::TEXT;
use crate::{ClassNames, Unsupported};
use types::{Declared, Float, Mode, Nominal, Primitive, Type, TypeKind};

/// What representing and printing a type needs: the database types are read from, what each
/// struct and enum declares, and the names `print` writes for it.
#[derive(Clone, Copy)]
pub(crate) struct Types<'a, 'db> {
    /// The database types are read from.
    pub(crate) db: &'db dyn database::Db,
    /// What each struct or enum declares, with its type arguments substituted.
    pub(crate) declared: &'a dyn Fn(&Nominal<'db>) -> Declared<'db>,
    /// The name of each struct or enum and of its fields or members.
    pub(crate) names: &'a dyn Fn(&Nominal<'db>) -> ClassNames<'db>,
    /// The `__del__` of each struct whose class has one (decision 0063).
    pub(crate) destructor: &'a dyn Fn(&Nominal<'db>) -> Option<crate::Destructor<'db>>,
    /// The `copy` method of each struct whose class defines one, by its symbol.
    pub(crate) copier: &'a dyn Fn(&Nominal<'db>) -> Option<String>,
    /// The method that writes each struct whose class has `__str__` or `__repr__` (decision
    /// 0108): the one for a value inside another when the flag is set.
    pub(crate) shown_by: &'a crate::ShownBy<'a, 'db>,
    /// The compiler of `prange` loops that run on a device (decision 0093).
    pub(crate) compile: &'a crate::CompileKernel<'a, 'db>,
    /// Which functions LLVM can compute eight at a time in a loop that calls them.
    pub(crate) helper: &'a crate::FindHelper<'a, 'db>,
}

/// The LLVM representation of a language type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Repr {
    /// A type with no value to store: `None`, or a function passed as an argument, whose type
    /// already names it.
    Empty,
    /// A type LLVM holds in a register or memory, written as LLVM writes it, such as `double`.
    Value(String),
}

impl<'db> Types<'_, 'db> {
    /// The representation of `ty`, or what is not supported yet.
    pub(crate) fn repr(&self, ty: Type<'db>) -> Result<Repr, Unsupported> {
        match ty.kind(self.db) {
            // A function value takes no bytes: its type names the function (decision 0026).
            TypeKind::None | TypeKind::Callable { .. } => Ok(Repr::Empty),
            TypeKind::Function { captures, .. } if captures.is_empty() => Ok(Repr::Empty),
            _ => self.value(ty).map(Repr::Value),
        }
    }

    /// The type of item or field `position` of the tuple or struct type `ty`, or of part
    /// `position` of a complex number: 0 the real part, 1 the imaginary part.
    pub(crate) fn field(&self, ty: Type<'db>, position: u32) -> Result<Type<'db>, Unsupported> {
        self.fields(ty)
            .get(position as usize)
            .copied()
            .ok_or_else(|| self.unsupported(ty))
    }

    /// The types of all that [`field`](Self::field) finds in `ty`; none for any other type.
    pub(crate) fn fields(&self, ty: Type<'db>) -> Vec<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Complex(complex)) => {
                let part = Type::new(
                    self.db,
                    TypeKind::Primitive(Primitive::Float(complex.part())),
                );
                vec![part, part]
            }
            TypeKind::Tuple(items)
            | TypeKind::Function {
                captures: items, ..
            } => items.clone(),
            TypeKind::Struct(nominal) => match (self.declared)(nominal) {
                Declared::Struct(fields) => fields,
                Declared::Enum { .. } => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    /// The LLVM type of a value of `ty` where one is stored: a `None` is the empty structure.
    pub(crate) fn value(&self, ty: Type<'db>) -> Result<String, Unsupported> {
        match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Bool) => Ok("i1".to_owned()),
            TypeKind::Primitive(Primitive::Integer(integer)) => Ok(format!("i{}", integer.bits())),
            TypeKind::Primitive(Primitive::Float(Float::F32)) => Ok("float".to_owned()),
            TypeKind::Primitive(Primitive::Float(Float::F64)) => Ok("double".to_owned()),
            TypeKind::Primitive(Primitive::Complex(complex)) => {
                Ok(crate::complex::structure(complex.part()))
            }
            TypeKind::Str => Ok(TEXT.to_owned()),
            // Only the text of a struct has one, for the unit it writes (`ClassNames::written`).
            TypeKind::Quantity { value, .. } => self.value(*value),
            TypeKind::None => Ok("{}".to_owned()),
            // A lambda is the variables it reads, as a tuple of them (the decision 0026 amendment
            // of 2026-12-23).
            TypeKind::Tuple(items)
            | TypeKind::Function {
                captures: items, ..
            } => self.structure(items),
            TypeKind::Struct(nominal) => match (self.declared)(nominal) {
                Declared::Struct(fields) => self.structure(&fields),
                Declared::Enum { .. } => Err(self.unsupported(ty)),
            },
            TypeKind::Fixed { element, shape } => {
                let mut nested = self.value(*element)?;
                for length in shape.lengths().iter().rev() {
                    nested = format!("[{length} x {nested}]");
                }
                Ok(nested)
            }
            TypeKind::Fallible { .. } => {
                // A one-byte tag, then the payload at its alignment, as `types::layout` lays it
                // out: the whole is the tag padded to the alignment, then the payload.
                let layout =
                    types::layout(self.db, ty, self.declared).map_err(|_| self.unsupported(ty))?;
                let align = layout.align();
                let count = (layout.size() - align) / align;
                Ok(format!("{{ i8, [{count} x i{}] }}", align * 8))
            }
            // An array of tuples or of optionals, made through a `Copy` bound when a call fixes
            // the element's type parameter to one: written, the checker refuses both, and the
            // optional one is not the array with missing values (issue #975), so neither is built.
            TypeKind::Array { element, .. }
                if matches!(
                    element.kind(self.db),
                    TypeKind::Tuple(_) | TypeKind::Optional(_)
                ) =>
            {
                Err(Unsupported::new(format!(
                    "an array of `{}`, made from `Array[T, ...]` when a call fixes `T` to it,",
                    element.display(self.db)
                )))
            }
            TypeKind::Array { rank, .. } => {
                Ok(format!("{{ ptr, [{rank} x i64], [{rank} x i64] }}"))
            }
            TypeKind::DeviceArray { rank, .. } => {
                Ok(format!("{{ ptr, i64, [{rank} x i64], [{rank} x i64] }}"))
            }
            TypeKind::Union(_) => self.union(ty),
            TypeKind::List(_) => Ok(crate::list::HEADER.to_owned()),
            // A pointer to the runtime's table, null while empty (the `dict` module), or to the
            // runtime's open file or open HDF5 file.
            TypeKind::Dict { .. }
            | TypeKind::Standard(types::StandardType::File | types::StandardType::Hdf5Writer) => {
                Ok("ptr".to_owned())
            }
            // Two levels of `None` would let the one inside fail `is None` while it prints as
            // `None` (issue #973). `monomorphize::flatten_optionals` leaves none, so this reports
            // a stage that builds one.
            TypeKind::Optional(value) if types::admits_none(self.db, *value) => {
                Err(Unsupported::new(format!(
                    "an optional of an optional, made from `T | None` when a call fixes `T` to `{}`,",
                    value.display(self.db)
                )))
            }
            TypeKind::Optional(_) if self.boxed(ty) => Ok("ptr".to_owned()),
            TypeKind::Optional(value) => Ok(format!("{{ {}, i1 }}", self.value(*value)?)),
            // The runtime's `Philox`: 11 words it reads and writes through a pointer.
            TypeKind::Standard(types::StandardType::Philox) => Ok("[11 x i64]".to_owned()),
            TypeKind::Enum(_) => {
                let layout =
                    types::layout(self.db, ty, self.declared).map_err(|_| self.unsupported(ty))?;
                Ok(format!("i{}", layout.size() * 8))
            }
            _ => Err(self.unsupported(ty)),
        }
    }

    /// The literal structure `{ a, b }` of `items`, each stored in order.
    fn structure(&self, items: &[Type<'db>]) -> Result<String, Unsupported> {
        // A function held in a tuple, as in `args=(model, tie)`, takes no bytes, as a function
        // passed as an argument does: its type names it (decision 0095).
        let fields = items
            .iter()
            .map(|&item| match item.kind(self.db) {
                TypeKind::Function { captures, .. } if captures.is_empty() => Ok("{}".to_owned()),
                _ => self.value(item),
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(format!("{{ {} }}", fields.join(", ")))
    }

    /// What a value of `ty` is, for the operators: an integer of a width and sign, a float of a
    /// width, or a `bool`.
    pub(crate) fn number(&self, ty: Type<'db>) -> Option<Number> {
        match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Bool) => Some(Number::Bool),
            TypeKind::Primitive(Primitive::Integer(integer)) => Some(Number::Integer {
                bits: integer.bits(),
                signed: integer.is_signed(),
            }),
            TypeKind::Primitive(Primitive::Float(float)) => Some(Number::Float(float.bits())),
            TypeKind::Enum(_) => {
                let bits = types::layout(self.db, ty, self.declared).ok()?.size() * 8;
                Some(Number::Integer {
                    bits: u32::try_from(bits).ok()?,
                    signed: false,
                })
            }
            _ => None,
        }
    }

    /// What a pointer parameter to a value of `ty` promises LLVM about the memory it points to,
    /// written before the parameter's name: ` align 8 dereferenceable(24)` for a rank-1 array's
    /// header, or nothing for a type with no layout or no bytes.
    ///
    /// A borrowed or `InOut` parameter always points to a whole value of its type, which the
    /// caller keeps alive for the call (decision 0006), so these hold. They let LLVM load
    /// through the pointer before it knows the load is reached: an array's element pointer and
    /// strides are read once before a loop rather than on every element, which in a loop that
    /// checks its indices LLVM could not otherwise move past the branch to the panic (roadmap
    /// 3.3.3). The size and alignment come from [`types::layout`], which the LLVM types of
    /// [`Types::value`] match.
    ///
    /// The promise is about the parameter's own value, such as an array's header, never about
    /// memory the value points to: an empty array's element pointer may be null or dangling, so
    /// nothing here lets LLVM read an element before the code that reads it.
    pub(crate) fn pointee(&self, ty: Type<'db>) -> String {
        match types::layout(self.db, ty, self.declared) {
            Ok(layout) if layout.size() > 0 => format!(
                " align {} dereferenceable({})",
                layout.align(),
                layout.size()
            ),
            _ => String::new(),
        }
    }

    /// The error for a type this backend does not represent yet.
    pub(crate) fn unsupported(&self, ty: Type<'db>) -> Unsupported {
        Unsupported::new(format!("values of type `{}`", ty.display(self.db)))
    }

    /// Whether `ty` is a `T | None` whose `T` is a struct that holds itself, which is a pointer to
    /// its `T` on the heap, null for `None`, rather than the `T` and a flag (decision 0076).
    pub(crate) fn boxed(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Optional(value)
            if types::holds_itself(self.db, *value, self.declared))
    }

    /// Whether a value of `ty` is passed by value when borrowed: a [copied](Self::copied) type
    /// that is not [large](Self::large).
    pub(crate) fn by_value(&self, ty: Type<'db>) -> bool {
        self.copied(ty) && !self.large(ty)
    }

    /// Whether a parameter of `ty` in `mode` is a pointer to memory that the function only reads: a
    /// borrowed one that is not passed [by value](Self::by_value), and a [large](Self::large) one
    /// of a [copied](Self::copied) type that the function owns.
    pub(crate) fn lent(&self, ty: Type<'db>, mode: Mode) -> bool {
        match mode {
            Mode::Borrow => !self.by_value(ty),
            Mode::Owned => self.copied(ty) && self.large(ty),
            Mode::InOut => false,
        }
    }

    /// Whether `ty` is one of the copy types (decision 0006, language reference "Copy types") a
    /// read-only borrow cannot tell apart from a copy.
    pub(crate) fn copied(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Primitive(_)
            | TypeKind::None
            | TypeKind::Enum(_)
            | TypeKind::Callable { .. } => true,
            TypeKind::Tuple(items)
            | TypeKind::Function {
                captures: items, ..
            } => items.iter().all(|&item| self.copied(item)),
            TypeKind::Fixed { element, .. } | TypeKind::Optional(element) => self.copied(*element),
            _ => false,
        }
    }
}

/// The kind of scalar an operator works on, which picks its LLVM instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Number {
    /// `bool`, an `i1`.
    Bool,
    /// An integer of `bits` bits, signed or not.
    Integer {
        /// The width in bits: 8, 16, 32 or 64.
        bits: u32,
        /// Whether its values can be negative.
        signed: bool,
    },
    /// A float of this many bits: 32 or 64.
    Float(u32),
}

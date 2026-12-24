//! Memory layout: how many bytes a value of each type takes, how it must be aligned, and where
//! each field of a record sits.
//!
//! The rules, which the backends and any zero-copy view of the data rely on:
//!
//! - **Primitives** take their width and align to it, except complex numbers, which are two
//!   floats and align like one.
//! - **Records** (structs, tuples) store their fields in declaration order, each at the next
//!   offset that suits its alignment, like a C struct. The compiler never reorders fields, so a
//!   struct's layout is the one its author wrote, and an array of structs can be shared with C,
//!   a `numpy` structured array or a file format byte for byte. Order fields from largest to
//!   smallest to avoid padding.
//! - **`Fixed[T, shape]`** is its elements back to back, row-major (decision 0008), with `T`'s
//!   alignment.
//! - **`Array[T, rank]`** is a header pointing to the elements on the heap: a data pointer,
//!   then the length of each dimension, then the stride of each dimension in elements, all
//!   64-bit. A view of an array has the same header with its own pointer and strides.
//! - **`DeviceArray[T, rank]`** (decision 0093) is a handle on the host: the runtime's name for
//!   the device memory it owns, then what an `Array`'s header holds, whose pointer is an address
//!   on the device that only a kernel can read or write.
//! - **`Array[str, 1]`**, a text array, is two rank-1 array headers, one after the other: its
//!   bytes, then its offsets ([`Type::text_storage`](crate::Type::text_storage)).
//! - **`list[T]`** is a pointer, a length and a capacity; **`str`** a pointer and a length in
//!   bytes.
//! - **`dict[K, V]`** is one pointer to a table the runtime allocates and owns, or null while the
//!   dict is empty (decision 0035). The table's own layout is the runtime's business, so it can
//!   change without touching any other stage.
//! - **`T | None`** is a `T` followed by a one-byte flag, as a record. When `T` is a struct that
//!   [holds itself](crate::holds_itself) (decision 0076), it is instead one pointer to a `T` on
//!   the heap, null for `None`, so the struct has a size.
//! - **Enums** are the smallest unsigned integer that numbers their variants.
//! - **A union** `A | B | C` (decision 0032) is a tag, the smallest unsigned integer that
//!   numbers its members, followed by room for its largest member, aligned for its most aligned
//!   one. The tag is the member's position in the union's canonical order. A union whose members
//!   differ in size wastes the difference in every value of a smaller member.
//! - **`Raises[T, E]`** is a one-byte tag followed by room for the largest of `T` and the errors.
//! - **`Callable`** and a function's own type take no bytes: the function passed is known when
//!   compiling, and the callee is compiled once per function (language reference, "Types",
//!   "Functions as arguments", and decision 0026).

use crate::{Nominal, Primitive, StandardType, Type, TypeKind};
use std::error::Error;
use std::fmt;

/// The size and alignment of a type, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Layout {
    /// Bytes a value occupies, including trailing padding; always a multiple of `align`.
    size: u64,
    /// The address of a value is a multiple of this; always a power of two.
    align: u64,
}

impl Layout {
    /// The layout of a value that occupies no memory.
    pub const EMPTY: Self = Self { size: 0, align: 1 };

    /// A layout of `size` bytes aligned to `align`, or `None` unless `align` is a power of two
    /// and `size` a multiple of it.
    ///
    /// ```
    /// use types::Layout;
    ///
    /// assert!(Layout::new(16, 8).is_some());
    /// assert!(Layout::new(12, 8).is_none());
    /// ```
    #[must_use]
    pub fn new(size: u64, align: u64) -> Option<Self> {
        (align.is_power_of_two() && size.is_multiple_of(align)).then_some(Self { size, align })
    }

    /// Bytes a value occupies, including trailing padding.
    #[must_use]
    pub fn size(self) -> u64 {
        self.size
    }

    /// The alignment: a value's address is a multiple of this.
    #[must_use]
    pub fn align(self) -> u64 {
        self.align
    }

    /// `count` values back to back, or `None` if the size does not fit in a `u64`.
    #[must_use]
    pub fn repeat(self, count: u64) -> Option<Self> {
        Some(Self {
            size: self.size.checked_mul(count)?,
            align: self.align,
        })
    }

    /// Lays out fields in the order given, each at the next offset its alignment allows, and
    /// rounds the total up to the largest alignment. `None` if the size does not fit in a `u64`.
    ///
    /// ```
    /// use types::Layout;
    ///
    /// // A `u8` flag, then an `f64`: 7 bytes of padding between them.
    /// let byte = Layout::new(1, 1).unwrap();
    /// let double = Layout::new(8, 8).unwrap();
    /// let record = Layout::record([byte, double]).unwrap();
    /// assert_eq!(record.offsets(), [0, 8]);
    /// assert_eq!((record.layout().size(), record.layout().align()), (16, 8));
    /// ```
    pub fn record(fields: impl IntoIterator<Item = Layout>) -> Option<Record> {
        let mut offsets = Vec::new();
        let mut end = 0_u64;
        let mut align = 1;
        for field in fields {
            let offset = end.checked_next_multiple_of(field.align)?;
            offsets.push(offset);
            end = offset.checked_add(field.size)?;
            align = align.max(field.align);
        }
        Some(Record {
            layout: Self {
                size: end.checked_next_multiple_of(align)?,
                align,
            },
            offsets,
        })
    }
}

/// The layout of a record and the offset of each of its fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// The size and alignment of the whole record.
    layout: Layout,
    /// The byte offset of each field, in declaration order.
    offsets: Vec<u64>,
}

impl Record {
    /// The size and alignment of the whole record.
    #[must_use]
    pub fn layout(&self) -> Layout {
        self.layout
    }

    /// The byte offset of each field from the start of the record, in declaration order.
    #[must_use]
    pub fn offsets(&self) -> &[u64] {
        &self.offsets
    }
}

/// What a class declares, as far as layout needs it. The type checker knows this; [`layout()`]
/// asks for it through a callback, so this crate needs no type checker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Declared<'db> {
    /// A struct or error type: its field types in declaration order, with the class's type
    /// arguments already substituted.
    Struct(Vec<Type<'db>>),
    /// An enum: how many variants it has.
    Enum {
        /// The number of variants.
        variants: u64,
    },
}

/// Why a type has no layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// The type contains a type parameter. Layouts exist only once generics are instantiated.
    Generic,
    /// The type is [`TypeKind::Unknown`], from an error already reported.
    Unknown,
    /// A struct contains itself by value, so it would be infinitely large.
    Recursive,
    /// The size does not fit in a `u64`.
    TooLarge,
}

impl fmt::Display for LayoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Generic => "the type has a type parameter, so its size is not known yet",
            Self::Unknown => "the type is unknown because of an earlier error",
            Self::Recursive => "the struct contains itself, so it would be infinitely large",
            Self::TooLarge => "the type is larger than 2^64 bytes",
        })
    }
}

impl Error for LayoutError {}

/// Bytes in a pointer or a 64-bit length.
const WORD: Layout = Layout { size: 8, align: 8 };

/// The layout of a value of type `ty`. `declared` says what a class declares; it is called once
/// for each class the type contains.
///
/// Cost: one visit per type nested in `ty`; nothing is cached, so callers that ask often should
/// cache the result in a query.
///
/// # Errors
///
/// Fails when the type contains a type parameter or an unknown type, when a struct contains
/// itself by value, or when the size does not fit in a `u64`.
pub fn layout<'db>(
    db: &'db dyn salsa::Database,
    ty: Type<'db>,
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
) -> Result<Layout, LayoutError> {
    Layouter {
        db,
        declared,
        open: Vec::new(),
    }
    .layout(ty)
}

/// Computes layouts, remembering which structs are being laid out to catch recursion.
struct Layouter<'a, 'db> {
    /// The database the types are interned in.
    db: &'db dyn salsa::Database,
    /// Says what each class declares.
    declared: &'a dyn Fn(&Nominal<'db>) -> Declared<'db>,
    /// The structs whose layout is being computed, outermost first.
    open: Vec<Type<'db>>,
}

impl<'db> Layouter<'_, 'db> {
    /// The layout of `ty`.
    fn layout(&mut self, ty: Type<'db>) -> Result<Layout, LayoutError> {
        let too_large = LayoutError::TooLarge;
        match ty.kind(self.db) {
            TypeKind::Primitive(primitive) => Ok(primitive_layout(*primitive)),
            TypeKind::Str => WORD.repeat(2).ok_or(too_large),
            TypeKind::List(_) => WORD.repeat(3).ok_or(too_large),
            // One pointer: for a dict, to the runtime's table, null while the dict is empty, so a
            // move copies one word and an empty dict allocates nothing; for a file, to the
            // runtime's open file or open HDF5 file.
            TypeKind::Dict { .. }
            | TypeKind::Standard(StandardType::File | StandardType::Hdf5Writer) => Ok(WORD),
            TypeKind::Standard(StandardType::Philox) => WORD.repeat(11).ok_or(too_large),
            TypeKind::None | TypeKind::Callable { .. } => Ok(Layout::EMPTY),
            // The variables a lambda reads, as a tuple of them; a function's name has none.
            TypeKind::Function { captures, .. } if captures.is_empty() => Ok(Layout::EMPTY),
            // A quantity is stored as its number, and a unit read as a value as the number
            // one (decision 0078).
            TypeKind::Quantity { value, .. } => self.layout(*value),
            TypeKind::Unit(_) => Ok(primitive_layout(Primitive::Float(crate::Float::F64))),
            TypeKind::Tuple(items)
            | TypeKind::Function {
                captures: items, ..
            } => {
                let fields = self.all(items)?;
                Ok(Layout::record(fields).ok_or(too_large)?.layout())
            }
            TypeKind::Optional(value) if crate::holds_itself(self.db, *value, self.declared) => {
                Ok(WORD)
            }
            TypeKind::Optional(value) => {
                let flag = primitive_layout(Primitive::Bool);
                let value = self.layout(*value)?;
                Ok(Layout::record([value, flag]).ok_or(too_large)?.layout())
            }
            TypeKind::Array { rank, .. } => WORD.repeat(1 + 2 * u64::from(*rank)).ok_or(too_large),
            TypeKind::DeviceArray { rank, .. } => {
                WORD.repeat(2 + 2 * u64::from(*rank)).ok_or(too_large)
            }
            // Two rank-1 arrays, the bytes and the offsets, as `Type::text_storage` says.
            TypeKind::TextArray => {
                let buffer = WORD.repeat(3).ok_or(too_large)?;
                Ok(Layout::record([buffer, buffer]).ok_or(too_large)?.layout())
            }
            // The values and the validity bitmap, as `Type::optional_storage` says.
            TypeKind::OptionalArray(_) => match ty.optional_storage(self.db) {
                Some(stored) => self.layout(stored),
                None => Err(LayoutError::Unknown),
            },
            // One rank-1 array per column, two for a column of `str`, a text array, and one
            // more for a column that may hold `None`: a frame is stored as
            // `Type::frame_storage` says. Every part is whole words, so the columns' buffers
            // in a row take the bytes the nested tuples would.
            TypeKind::DataFrame { columns, .. } => {
                let buffer = WORD.repeat(3).ok_or(too_large)?;
                let buffers = columns.iter().flat_map(|column| {
                    let (element, validity) = match column.element.kind(self.db) {
                        TypeKind::Optional(element) => (*element, 1),
                        _ => (column.element, 0),
                    };
                    let text = matches!(element.kind(self.db), TypeKind::Str);
                    std::iter::repeat_n(buffer, validity + if text { 2 } else { 1 })
                });
                Ok(Layout::record(buffers).ok_or(too_large)?.layout())
            }
            TypeKind::Fixed { element, shape } => self
                .layout(*element)?
                .repeat(shape.elements())
                .ok_or(too_large),
            TypeKind::Struct(nominal) => self.structure(ty, nominal),
            TypeKind::Enum(nominal) => match (self.declared)(nominal) {
                Declared::Enum { variants } => Ok(tag(variants)),
                Declared::Struct(_) => Err(LayoutError::Unknown),
            },
            TypeKind::Union(members) => {
                let count = u64::try_from(members.len()).map_err(|_| too_large)?;
                let payload = self.largest(members)?;
                Ok(Layout::record([tag(count), payload])
                    .ok_or(too_large)?
                    .layout())
            }
            TypeKind::Fallible { value, errors } => {
                let mut options = vec![*value];
                options.extend_from_slice(errors);
                let payload = self.largest(&options)?;
                let flag = primitive_layout(Primitive::Bool);
                Ok(Layout::record([flag, payload]).ok_or(too_large)?.layout())
            }
            TypeKind::Parameter { .. } | TypeKind::Unpacked(_) => Err(LayoutError::Generic),
            TypeKind::Unknown => Err(LayoutError::Unknown),
        }
    }

    /// Room for any one of `types`: the largest size and the largest alignment among them.
    fn largest(&mut self, types: &[Type<'db>]) -> Result<Layout, LayoutError> {
        let mut room = Layout::EMPTY;
        for &option in types {
            let option = self.layout(option)?;
            room = Layout {
                size: room.size.max(option.size),
                align: room.align.max(option.align),
            };
        }
        Ok(room)
    }

    /// The layouts of several types, in order.
    fn all(&mut self, types: &[Type<'db>]) -> Result<Vec<Layout>, LayoutError> {
        types.iter().map(|&ty| self.layout(ty)).collect()
    }

    /// The layout of a struct type: its fields as a record.
    fn structure(&mut self, ty: Type<'db>, nominal: &Nominal<'db>) -> Result<Layout, LayoutError> {
        if self.open.contains(&ty) {
            return Err(LayoutError::Recursive);
        }
        let Declared::Struct(fields) = (self.declared)(nominal) else {
            return Err(LayoutError::Unknown);
        };
        self.open.push(ty);
        let fields = self.all(&fields);
        self.open.pop();
        Ok(Layout::record(fields?)
            .ok_or(LayoutError::TooLarge)?
            .layout())
    }
}

/// The layout of a primitive.
fn primitive_layout(primitive: Primitive) -> Layout {
    Layout {
        size: primitive.size(),
        align: primitive.align(),
    }
}

/// The smallest unsigned integer that numbers `variants` variants: one byte up to 256.
fn tag(variants: u64) -> Layout {
    let bytes = match variants {
        0..=0x100 => 1,
        0x101..=0x1_0000 => 2,
        0x1_0001..=0x1_0000_0000 => 4,
        _ => 8,
    };
    Layout {
        size: bytes,
        align: bytes,
    }
}

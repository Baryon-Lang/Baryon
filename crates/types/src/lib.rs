//! Types: how the compiler represents the type of every value, and how big each one is.
//!
//! This interface crate is the vocabulary that the type checker produces and the reference
//! checker, the mid-level IR and the backends read. It holds:
//!
//! - [`Type`]: one type, *interned*: the database stores each distinct type once and hands out
//!   a small id, so comparing two types is comparing two integers and a type costs eight bytes
//!   wherever it is stored. [`TypeKind`] is what the id stands for.
//! - The [primitives](Primitive): `bool` and the fixed-width numbers, `complex64` and
//!   `complex128` among them, with Python's `int`, `float` and `complex` as other names for
//!   `i64`, `f64` and `complex128`.
//! - [`Shape`]: the compile-time dimension lengths of a `Fixed` array.
//! - [`Layout`] and [`layout()`]: the size and alignment of a value of a type in memory, and
//!   the field offsets of a record.
//! - [`FormatSpec`]: a parsed f-string format specification, such as `.6f`, and the check of
//!   it against the kind of value it formats.
//! - [`union()`]: the one canonical form of a union type such as `Periodic | Dirichlet`
//!   (decision 0032).
//! - [`spliced()`]: a bound variadic type parameter, `*Ts`, spliced into the list of types it
//!   stands in (the decision 0026 amendment).
//! - [`spliced_callable()`] and [`borrowing_callable()`]: a `Callable`'s parameters and their
//!   modes kept in step when a `*Ts` splices, and a `Callable` whose parameters are all
//!   read-only borrows (decision 0077).
//! - [`Column`]: one column of a `DataFrame` type, with how a frame
//!   [is stored](Type::frame_storage) (decision 0045).
//! - [`Decomposed`], [`Dimension`], [`BaseUnit`] and [`Exponent`]: a physical unit reduced to
//!   a scale times base units with rational powers, the arithmetic every spelling of units
//!   needs to tell one kind of quantity from another and to convert between units of one kind
//!   (decision 0059; the spelling is decision 0078, roadmap D.36).
//! - [`Unit`]: a unit as a program writes it, which keeps its named factors for printing, and
//!   the two kinds built on it, [`TypeKind::Unit`] and [`TypeKind::Quantity`]. A [`UnitStep`]
//!   in a [`TypedBody`] records where the checker found a conversion, so lowering multiplies
//!   once and erases the unit (decision 0078, roadmap 3.35).
//! - [`Item`], [`Declaration`] and the [`TypeDb`] trait: what each definition declares in
//!   types, which the type checker computes and later stages read.
//!
//! The rules come from the language reference ("Types" and "Arrays") and decisions 0007
//! (`Array` and `Fixed`), 0008 (row-major) and 0014 (number mixing).
//!
//! # Example
//!
//! ```
//! use types::{Float, Primitive, Shape, Type, TypeKind};
//!
//! # #[salsa::db]
//! # #[derive(Clone, Default)]
//! # struct Database { storage: salsa::Storage<Self> }
//! # #[salsa::db]
//! # impl salsa::Database for Database {}
//! let database = Database::default();
//! let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
//! let vec3 = Type::new(
//!     &database,
//!     TypeKind::Fixed { element: f64, shape: Shape::new(vec![3]).unwrap() },
//! );
//! let positions = Type::new(&database, TypeKind::Array { element: vec3, rank: 1 });
//!
//! // Interned: building the same type again gives the same id.
//! let again = Type::new(&database, TypeKind::Array { element: vec3, rank: 1 });
//! assert_eq!(positions, again);
//!
//! let layout = types::layout(&database, vec3, &|_| unreachable!()).unwrap();
//! assert_eq!((layout.size(), layout.align()), (24, 8));
//! ```

mod body;
mod callable;
mod declaration;
mod display;
mod format;
mod frame;
mod interned;
mod layout;
mod optional_array;
mod pack;
mod primitive;
mod recursion;
mod set;
mod shape;
mod text_array;
mod union;
mod unit;

pub use body::{Call, Callee, ItemStore, Key, TypedBody, UnitStep};
pub use callable::{borrowing_callable, spliced_callable};
pub use declaration::{
    Checked, Declaration, Field, MemberValue, Mode, Parameter, Signature, TypeDb, Value,
};
pub use display::Displayed;
pub use format::{Align, FormatClass, FormatError, FormatSpec, Presentation, Sign};
pub use interned::{Item, Type};
pub use layout::{Declared, Layout, LayoutError, Record, layout};
pub use pack::spliced;
pub use primitive::{Complex, Float, Integer, Primitive};
pub use recursion::holds_itself;
pub use shape::Shape;
pub use union::{admits_none, optional, union};
pub use unit::{
    BaseUnit, Conversion, Curve, Decomposed, Dimension, Exponent, IncompatibleUnits, Unit,
};

use database::File;
use syntax::NodeId;

/// A type of the standard library that the compiler knows by name (decision 0028): one whose
/// value is runtime state a Baryon class cannot describe yet. Each one has a fixed layout; the
/// checker types its operations, and lowering and the backend build them as built-in calls rather
/// than Baryon code. A standard type that is plain data, such as `OSError`, is a class in the
/// library's own Baryon source instead (decision 0038).
///
/// ```
/// assert_eq!(types::StandardType::Philox.name(), "Philox");
/// assert!(types::StandardType::File.owns_resources());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub enum StandardType {
    /// `random.Philox`: a Philox4x64-10 counter-based random number generator whose numbers match
    /// `numpy.random.Philox` bit for bit. 88 bytes: the key (2 words), the counter (4 words), the
    /// current block's outputs (4 words) and how many of them are used (1 word). It moves rather
    /// than copies, so a copy can never repeat its original's numbers by accident.
    Philox,
    /// A text file `open` returned (decision 0036, part 3): one word, a pointer to the runtime's
    /// open file, which holds the file and its 64 KiB buffer. It moves rather than copies, and
    /// a drop that is not a `close()` or the end of a `with` block writes out the buffer and
    /// closes the file, panicking if that last write fails.
    File,
    /// The writer behind an `h5by.File` opened to write (decision 0052, amendment of
    /// 2026-11-21): one word, a pointer to the runtime's open HDF5 file, which keeps the
    /// file's structures in memory and writes only what each change touches. Only
    /// `<std>/h5by.byn` names it, as `_Writer`, in a `File`'s `_Writer | None` field. It moves
    /// rather than copies, and its drop flushes the file to the disk and frees the writer;
    /// the file on disk is already complete after each change, so a drop writes nothing new.
    Hdf5Writer,
}

impl StandardType {
    /// The name a program writes the type by.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Philox => "Philox",
            Self::File => "File",
            Self::Hdf5Writer => "_Writer",
        }
    }

    /// The module of the standard library that defines it.
    ///
    /// ```
    /// assert_eq!(types::StandardType::Philox.module(), "random");
    /// assert_eq!(types::StandardType::Hdf5Writer.module(), "h5by");
    /// ```
    #[must_use]
    pub fn module(self) -> &'static str {
        match self {
            Self::Philox => "random",
            Self::File => "builtins",
            Self::Hdf5Writer => "h5by",
        }
    }

    /// Whether a value of the type holds something a drop must release: `File` and
    /// `Hdf5Writer` hold an open file, while `Philox` is only numbers.
    #[must_use]
    pub fn owns_resources(self) -> bool {
        match self {
            Self::Philox => false,
            Self::File | Self::Hdf5Writer => true,
        }
    }
}

/// What a [`Type`] is.
#[derive(Clone, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub enum TypeKind<'db> {
    /// `bool` or a number type.
    Primitive(Primitive),
    /// `str`: immutable UTF-8 text.
    Str,
    /// The type of `None`, and what a function that returns nothing returns.
    None,
    /// `tuple[A, B]`: a fixed number of values, each of its own type.
    Tuple(Vec<Type<'db>>),
    /// `list[T]`: a growable sequence of one type, stored on the heap.
    List(Type<'db>),
    /// `dict[K, V]`: a hash map from keys of type `K` to values of type `V`, in insertion order,
    /// stored on the heap (decision 0035). The checker allows only keys that compare exactly:
    /// integers, `bool`, `str`, enums without data and tuples of them.
    Dict {
        /// The key type.
        key: Type<'db>,
        /// The value type.
        value: Type<'db>,
    },
    /// `T | None`: a `T` or `None`.
    Optional(Type<'db>),
    /// `A | B | C`: a value of exactly one of the member types, such as
    /// `Periodic | Dirichlet | Neumann` (decision 0032). Built only by [`union()`], which keeps
    /// the members in one canonical order: at least two of them besides `None`, none of them a
    /// union or a `T | None`, no repeats, and `None` last when it is a member. A member's
    /// position in this list is its tag.
    Union(Vec<Type<'db>>),
    /// `Array[T, rank]`: an array whose shape is known at run time, on the heap (decision 0007).
    Array {
        /// The element type, always a copy type.
        element: Type<'db>,
        /// The number of dimensions, at least 1.
        rank: u32,
    },
    /// `DeviceArray[T, rank]`: an array in the memory of a GPU, whose shape is known at run time
    /// (decision 0093). It is a type of its own, so every copy between it and an
    /// [`Array`](Self::Array) is a call the program writes, and only a kernel reads or writes
    /// its elements. The value held on the host is a handle that owns the device memory.
    DeviceArray {
        /// The element type, always a copy type of numbers.
        element: Type<'db>,
        /// The number of dimensions, at least 1.
        rank: u32,
    },
    /// `Fixed[T, shape]`: an array whose shape is part of its type, stored inline.
    Fixed {
        /// The element type, always a copy type.
        element: Type<'db>,
        /// The dimension lengths.
        shape: Shape,
    },
    /// `Array[str, 1]`: a text array, the one array whose elements are not a copy type
    /// (decision 0045). It has one dimension and holds `str`s, so it carries nothing else.
    /// Lowering stores it as its [two buffers](Type::text_storage), every element's bytes end
    /// to end and where each one starts, so the mid-level IR and the stages after it see only a
    /// tuple of two arrays of numbers.
    TextArray,
    /// `Array[T | None, 1]`: an array of rank 1 whose elements may be missing (decision 0045,
    /// part 3). It carries `T`, the type of an element that is there: a number, `bool` or
    /// `str`. Lowering stores it as its [values and validity bitmap](Type::optional_storage),
    /// so the mid-level IR and the stages after it see only a tuple of arrays.
    OptionalArray(Type<'db>),
    /// `DataFrame[S]`: a table of named columns, each a rank-1 array, all of one length
    /// (decision 0045). Lowering stores it as its [`columns`](Type::frame_storage), so the
    /// mid-level IR and the stages after it see only a tuple of arrays.
    DataFrame {
        /// The columns, in order. Two frames with the same columns are the
        /// [same table](Type::same_table), whatever struct names their rows.
        columns: Vec<Column<'db>>,
        /// The struct `S` that names the schema, whose fields are the columns, when the frame
        /// was declared with one; `None` for a schema the checker worked out, such as the
        /// result of choosing columns. A row read from the frame is a value of this struct.
        row: Option<Type<'db>>,
    },
    /// A class with the base `Struct` or `Exception`: named fields stored together.
    Struct(Nominal<'db>),
    /// A class with the base `Enum`: one of a fixed set of named constants.
    Enum(Nominal<'db>),
    /// `Callable[[A, InOut[B]], R]`: a function passed as an argument. The modes are part of
    /// the type, as they are of a `def` (card 99), so a function matches only a `Callable` whose
    /// every parameter takes its argument the same way.
    Callable {
        /// The parameter types, in order, without their modes: `B` for `InOut[B]`.
        parameters: Vec<Type<'db>>,
        /// How each parameter takes its argument, one entry per entry of `parameters`, always
        /// the same length. A bare type is a read-only borrow, [`Mode::Borrow`].
        modes: Vec<Mode>,
        /// The return type.
        returns: Type<'db>,
    },
    /// One module-level function's name read as a value, such as `lorenz` in `rk4_step(lorenz, t,
    /// state, h)`, or a lambda written as a call's argument: a type of its own for each function. A
    /// function's name takes no bytes, because the function is known when compiling; a lambda's
    /// value holds the variables it reads, its `captures`. It matches a
    /// [`Callable`](Self::Callable) with the function's signature. A `Callable` parameter is
    /// compiled once per function passed to it, so the call is direct and can be inlined (decision
    /// 0026). A generic function passed with its type arguments written out, `residual[Gaussian]`,
    /// is one instance of it, with those arguments (decision 0092).
    Function {
        /// The function: an item named by the `Name` node of a `def`, or by the `Lambda` node
        /// itself.
        item: Item<'db>,
        /// The type arguments of a generic function's instance, one per type parameter in
        /// declaration order; empty for a function that is not generic. A lambda's are the type
        /// parameters of the function around it, its class's first.
        type_arguments: Vec<Type<'db>>,
        /// Its signature as a [`Callable`](Self::Callable), which diagnostics show in place of
        /// a type the program cannot spell.
        callable: Type<'db>,
        /// The types of the variables a lambda reads from the function around it, in the order
        /// [`Resolution::captured`](database::Resolution::captured) lists them; empty for a
        /// `def` and for a lambda that reads none. The value is laid out as a tuple of them:
        /// each number is copied in, and each value that owns memory is held by a second handle
        /// on it, which is only read and never freed. The value lives no longer than the call it
        /// is an argument of, and nothing changes those variables while the call runs, so the
        /// handles stay good (the decision 0026 amendment of 2026-12-23).
        captures: Vec<Type<'db>>,
    },
    /// A type of the standard library that the compiler builds in until the library can define
    /// it in Baryon (decision 0028), such as `random.Philox`.
    Standard(StandardType),
    /// `Raises[T, E]`: what a function that can fail returns, a `T` or one of the errors.
    Fallible {
        /// The type returned on success.
        value: Type<'db>,
        /// The error types it can raise, at least one.
        errors: Vec<Type<'db>>,
    },
    /// A type parameter, `T` in `def f[T](x: T)`, inside the definition that declares it.
    Parameter {
        /// The file of the declaring definition.
        file: File,
        /// The parameter's `Name` node in that file.
        name: NodeId,
    },
    /// `*Ts`, a variadic type parameter unpacked in place: the last element of a
    /// [`Tuple`](Self::Tuple), `tuple[*Ts]`, or the last parameter of a
    /// [`Callable`](Self::Callable), `Callable[[f64, S, *Ts], S]` (the 0026 amendment). It holds
    /// the [`Parameter`](Self::Parameter) `Ts`, which stands for a list of types of any length.
    /// An instance binds `Ts` to a `Tuple` of those types, and substituting splices them in where
    /// `*Ts` stands, so no `Unpacked` is left in a concrete type.
    Unpacked(Type<'db>),
    /// A unit of measure read as a value, such as `u.km` or `u.km / u.s` (decision 0078). The
    /// unit is the type, so the value takes part in no computation: it is compiled as the
    /// number one.
    Unit(Unit),
    /// `Quantity[f64, u.km]`: a number or an array of numbers with a unit of measure (decision
    /// 0078). The unit is checked at compile time and erased: the value is stored exactly as
    /// its number type is.
    Quantity {
        /// The number type or array type that is stored.
        value: Type<'db>,
        /// The unit the stored number is in.
        unit: Unit,
    },
    /// A type that could not be worked out because of an error already reported. Stages accept
    /// it anywhere without a further error, so one mistake gives one message.
    Unknown,
}

/// One column of a [`DataFrame`](TypeKind::DataFrame): its name and the type of its elements.
#[derive(Clone, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub struct Column<'db> {
    /// The column's name, as the program writes it in `df["name"]` and `df.name`.
    pub name: String,
    /// The type of one element, such as `f64`: the column is an `Array` of it of rank 1.
    pub element: Type<'db>,
}

impl<'db> Column<'db> {
    /// The column with its element type replaced by `change` of it and its name kept, as
    /// putting types in place of type parameters does.
    ///
    /// # Example
    ///
    /// ```
    /// use types::{Column, Float, Primitive, Type, TypeKind};
    ///
    /// # #[salsa::db]
    /// # #[derive(Clone, Default)]
    /// # struct Database { storage: salsa::Storage<Self> }
    /// # #[salsa::db]
    /// # impl salsa::Database for Database {}
    /// let database = Database::default();
    /// let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    /// let unknown = Type::new(&database, TypeKind::Unknown);
    /// let column = Column { name: "price".to_owned(), element: unknown };
    /// assert_eq!(column.map(|_| f64), Column { name: "price".to_owned(), element: f64 });
    /// ```
    #[must_use]
    pub fn map(&self, change: impl FnOnce(Type<'db>) -> Type<'db>) -> Self {
        Self {
            name: self.name.clone(),
            element: change(self.element),
        }
    }
}

/// A type declared by a class: which class, and its type arguments when it is generic.
#[derive(Clone, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub struct Nominal<'db> {
    /// The file that declares the class.
    pub file: File,
    /// The class's `Name` node in that file.
    pub name: NodeId,
    /// The type arguments, in the order of the class's type parameters; empty when it has
    /// none.
    pub arguments: Vec<Type<'db>>,
}

#[cfg(test)]
mod tests;

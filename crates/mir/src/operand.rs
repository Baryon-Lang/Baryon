//! Operands and rvalues: the values a statement computes from.

use crate::{Callee, Place};
use source::Span;
use types::{FormatSpec, Type};

/// A value used by an rvalue, a call or a terminator.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub enum Operand<'db> {
    /// The value at a place, which stays where it is. Only for copy types.
    Copy(Place),
    /// The value at a place, moved out. The place holds nothing until it is assigned again, and
    /// a built body's drop of it does nothing.
    Move(Place),
    /// A value known at compile time.
    Constant(Constant<'db>),
}

/// A value known at compile time, and its type.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub struct Constant<'db> {
    /// The constant's type.
    pub ty: Type<'db>,
    /// Its value.
    pub value: ConstantValue,
}

impl<'db> Constant<'db> {
    /// The float `value` of type `ty`, which must be a float type.
    ///
    /// ```
    /// use mir::{Constant, ConstantValue};
    /// use types::{Float, Primitive, Type, TypeKind};
    /// # #[salsa::db]
    /// # #[derive(Clone, Default)]
    /// # struct Database { storage: salsa::Storage<Self> }
    /// # #[salsa::db]
    /// # impl salsa::Database for Database {}
    /// # #[salsa::db]
    /// # impl database::Db for Database {
    /// #     fn parse(&self, _: database::File) -> &database::ParsedFile { unreachable!() }
    /// #     fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
    /// #         unreachable!()
    /// #     }
    /// # }
    /// # let database = Database::default();
    /// let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
    ///
    /// // Floats are stored by their bits, so a constant can be compared and hashed.
    /// let half = Constant::float(f64, 0.5);
    /// assert_eq!(half.value, ConstantValue::Float(0.5_f64.to_bits()));
    /// ```
    #[must_use]
    pub fn float(ty: Type<'db>, value: f64) -> Self {
        Self {
            ty,
            value: ConstantValue::Float(value.to_bits()),
        }
    }

    /// The integer `value` of type `ty`, which must be an integer type.
    ///
    /// ```
    /// use mir::{Constant, ConstantValue};
    /// use types::{Integer, Primitive, Type, TypeKind};
    /// # #[salsa::db]
    /// # #[derive(Clone, Default)]
    /// # struct Database { storage: salsa::Storage<Self> }
    /// # #[salsa::db]
    /// # impl salsa::Database for Database {}
    /// # #[salsa::db]
    /// # impl database::Db for Database {
    /// #     fn parse(&self, _: database::File) -> &database::ParsedFile { unreachable!() }
    /// #     fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
    /// #         unreachable!()
    /// #     }
    /// # }
    /// # let database = Database::default();
    /// let i64 = Type::new(&database, TypeKind::Primitive(Primitive::Integer(Integer::I64)));
    ///
    /// assert_eq!(Constant::integer(i64, -7).value, ConstantValue::Integer(-7));
    /// ```
    #[must_use]
    pub fn integer(ty: Type<'db>, value: i128) -> Self {
        Self {
            ty,
            value: ConstantValue::Integer(value),
        }
    }
}

/// The value of a [`Constant`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ConstantValue {
    /// `True` or `False`.
    Bool(bool),
    /// An integer of any width. An `i128` holds every value of every integer type.
    Integer(i128),
    /// A float, as the IEEE 754 bits of its `f64` value so constants compare exactly. An `f32`
    /// constant holds a value an `f32` represents exactly.
    Float(u64),
    /// A complex number, as the `f64` bits of its real and imaginary parts.
    Complex {
        /// The real part's bits.
        real: u64,
        /// The imaginary part's bits.
        imaginary: u64,
    },
    /// A string literal.
    Str(String),
    /// `None`, of type `None` or of an optional type.
    None,
}

/// What the right-hand side of an assignment computes.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub enum Rvalue<'db> {
    /// The operand itself.
    Use(Operand<'db>),
    /// A one-operand operation on a number or `bool`.
    Unary(UnaryOperator, Operand<'db>),
    /// A two-operand operation; both operands have the same type, and integer arithmetic wraps.
    Binary(BinaryOperator, Operand<'db>, Operand<'db>),
    /// A two-operand integer operation that also reports overflow: a `tuple[T, bool]` whose
    /// second item is `True` when the result wrapped. A [`Check`](crate::Check) on that flag
    /// follows wherever the build checks overflow, which is decision D.11's to settle.
    CheckedBinary(BinaryOperator, Operand<'db>, Operand<'db>),
    /// A number converted to another number type, as `f64(n)` writes it (decision 0014).
    Convert(Operand<'db>, Type<'db>),
    /// The bits of an integer or a float read as another number type of the same width, such as
    /// an `f64` as the `u64` that holds its bits. No bit changes, so a NaN keeps its payload and
    /// it cannot fail. Only the standard library's own files can ask for it, for the maths
    /// functions of loops on a GPU (decision 0103).
    Reinterpret(Operand<'db>, Type<'db>),
    /// A value built from its parts: a struct's fields or a tuple's items in order, a `Fixed`
    /// array's elements in row-major order, the one value of a present `T | None`, the one
    /// value of a union, whose type names the member it holds (decision 0032), or a new
    /// `list` holding its elements in order, as the display `[a, b, c]` writes it. A list's
    /// buffer is allocated on the heap with room for exactly its elements, none for `[]`, and
    /// running out of memory panics; the place it is assigned to owns and drops it. A `dict`
    /// aggregate has no operands and is the empty `dict`, which allocates nothing; a display
    /// `{k: v}` lowers to it followed by insertions.
    Aggregate(Type<'db>, Vec<Operand<'db>>),
    /// A new `Array` of the given type, with one `i64` length per dimension, outermost first,
    /// allocated on the heap. Its elements are not set: the stage that writes this rvalue writes
    /// every element before anything reads one, as array expansion does when it fills a result.
    /// Every length is zero or more; the writer checks that with an [`Assert`](crate::Check)
    /// first when it is not already known, as it does for an index. Running out of memory panics.
    /// The array is owned by the place it is assigned to, which drops it like any other array.
    NewArray(Type<'db>, Vec<Operand<'db>>),
    /// A [`NewArray`](Self::NewArray) whose elements are all the number 0, or `False`: every byte of
    /// it is zero, so the element type is one whose zero is, a primitive type. Nothing need write
    /// it. A large one costs no pass over its memory, since the operating system gives a program
    /// pages of zeros and each core that writes a part first touches that part, where a loop that
    /// stores the zeros runs on one core and touches all of it.
    ZeroedArray(Type<'db>, Vec<Operand<'db>>),
    /// An owned `Array` read in a new shape, as an array of the given type: the array itself, which
    /// is moved, then one `i64` length per dimension of the new shape, outermost first. The result
    /// holds the array's memory, so nothing is allocated or copied, and the place it is assigned to
    /// drops it (decision 0074, amended 2026-12-24).
    ///
    /// The array is one that owns its elements, which lie in row-major order from the start of its
    /// memory, never a view. The lengths hold as many elements as it has; the writer checks that
    /// with a [`ReshapeSize`](crate::Check::ReshapeSize) check first. Reading an array that keeps
    /// its owner in a new shape is a [`Reshape`](crate::Projection::Reshape) step instead.
    Reshaped(Type<'db>, Vec<Operand<'db>>),
    /// The length of one dimension of the array at the place, as an `i64`; dimension 0 is the
    /// outermost. For a list, dimension 0 is its number of elements, and for a `dict` its number
    /// of keys.
    Length(Place, u32),
    /// The stride of one dimension of the `Array` at the place, as an `i64`: how many elements
    /// apart two neighbours along that dimension lie in memory. Dimension 0 is the outermost.
    /// A new array's last stride is 1; a view's may be any value, negative or zero included
    /// (decision 0008). Bounds-check hoisting reads it to pick a loop copy that indexes without
    /// multiplying by it (roadmap 3.3.1), as [`Body::unit_strides`](crate::Body::unit_strides)
    /// records.
    Stride(Place, u32),
    /// Whether the `T | None` at the place holds a value, as a `bool`.
    IsPresent(Place),
    /// Which error the error value at the place holds: its position in the callee's `Raises`
    /// list, as an `i64`.
    ErrorIndex(Place),
    /// Which member the union at the place holds: its position in the union's canonical order
    /// (`types::union`, decision 0032), as an `i64`. A `match` on a union switches on it and
    /// then reads the member with [`Member`](crate::Projection::Member).
    MemberIndex(Place),
    /// A whole-array expression, such as `a + b * c` over arrays, kept as one tree so array
    /// fusion can see it (decision 0018). Only in [`Phase::Built`](crate::Phase) bodies.
    Elementwise(Box<Elementwise<'db>>),
    /// A new, owned `str` written from its pieces in order: an f-string such as
    /// `f"step {i}: {energy:.6f}"`, a `copy()` of a `str`, which is one piece with the default
    /// specification, or `a + b` of two. Each value is read where it is, as a borrow, and a
    /// specification written in the source has been checked against its type (decision 0022).
    Format(Vec<Piece>),
}

/// One piece of a [`Format`](Rvalue::Format): literal text, or a value written with its format
/// specification.
#[derive(Clone, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub enum Piece {
    /// Text written as it is.
    Text(String),
    /// The number, `bool` or `str` at the place, written as the specification says; the
    /// default specification writes it as `print` does. With that one the place may hold any value
    /// `print` writes, and be a view of an array, `f"{a[1, :]}"`.
    Value(Place, FormatSpec),
    /// The value at the first place, written with the specification at the second, which the
    /// program made as it ran. A `str` there holds the specification's text, `f"{x:{spec}}"`; the
    /// empty one writes the value as `print` does. A tuple holds its parts, for one whose width
    /// or precision alone was computed, `f"{x:{width}.2f}"`: the fields of the runtime's
    /// `FilledSpec`. A specification that is malformed, or that the value's type does not take,
    /// panics, where Python raises `ValueError`.
    Formatted(Place, Place),
    /// The value at the place, written as Python's `repr` writes it, for `f"{x=}"` and
    /// `f"{x!r}"`: as `print` writes it inside a list, so a `str` is quoted.
    Repr(Place),
}

impl Piece {
    /// The places the piece reads: none for literal text, the value, and the specification when
    /// the program made it.
    ///
    /// ```
    /// use mir::{Local, Piece};
    ///
    /// let (value, spec) = (Local::new(1), Local::new(2));
    /// let piece = Piece::Formatted(value.into(), spec.into());
    /// assert_eq!(piece.places().count(), 2);
    /// assert_eq!(Piece::Text("T = ".to_owned()).places().count(), 0);
    /// ```
    pub fn places(&self) -> impl Iterator<Item = &Place> {
        let (value, spec) = match self {
            Self::Text(_) => (None, None),
            Self::Value(value, _) | Self::Repr(value) => (Some(value), None),
            Self::Formatted(value, spec) => (Some(value), Some(spec)),
        };
        value.into_iter().chain(spec)
    }
}

/// One node of a whole-array expression. Leaves are arrays, all of one shape, or scalars that
/// apply to every element; the result has the shape of the arrays.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub enum Elementwise<'db> {
    /// An array or a scalar.
    Leaf(Operand<'db>),
    /// A one-operand operation on every element.
    Unary(UnaryOperator, Box<Elementwise<'db>>),
    /// A two-operand operation on every pair of elements.
    Binary(BinaryOperator, Box<Elementwise<'db>>, Box<Elementwise<'db>>),
    /// A whole-array expression that was its own statement, at the span, before array fusion
    /// (roadmap 3.1) moved it into this one, so its result is never stored as an array.
    ///
    /// Its array leaves are checked against each other first and reported at the span, as the
    /// statement would have been, and the whole subexpression then counts as one array of the
    /// shape of its first array leaf when the enclosing expression's leaves are checked. A
    /// fused program therefore panics where, and with the message, the program as written
    /// would; only the arrays it never builds differ.
    Fused(Box<Elementwise<'db>>, Span),
    /// A function called once for each element, with the elements of its arguments, as `sin(x)`
    /// of an array is (decision 0073). It is a node of the tree like `+`, so it adds no
    /// temporary array and array fusion moves it as it moves any other node.
    Call(Box<ElementCall<'db>>),
}

/// The function of a [`Call`](Elementwise::Call) node and what it is called with: for each
/// element of the result, `callee` gets one element of each argument, each converted to its
/// parameter type, and gives one element of type `returns`, converted to `result`.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub struct ElementCall<'db> {
    /// The function: a [`Builtin::Math`](crate::Builtin::Math) function, which takes its
    /// numbers `Owned`, or a library function of numbers marked `@elementwise`, which borrows
    /// them, its parameters' default mode. Neither has `Raises`, so the call has no error edge.
    pub callee: Callee<'db>,
    /// One subtree per parameter, in order. Each broadcasts against the others as the operands
    /// of [`Binary`](Elementwise::Binary) do.
    pub arguments: Vec<Elementwise<'db>>,
    /// The type each argument's element is converted to before the call, one per argument.
    pub parameters: Vec<Type<'db>>,
    /// The type the callee gives: for a [`Builtin::Math`](crate::Builtin::Math) function, the
    /// float type its parameters share.
    pub returns: Type<'db>,
    /// The type of the element this node gives, which `returns` is converted to: an `int` for
    /// `floor(a)`, whose callee gives a float, as `floor(x)` on a number gives an `int`.
    pub result: Type<'db>,
}

/// A one-operand operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnaryOperator {
    /// `-x` on a number.
    Negate,
    /// `not x` on a `bool`.
    Not,
    /// `~x` on an integer.
    BitNot,
}

/// A two-operand operation on two values of one type. The source's `and` and `or` are not here:
/// they skip their right side, so they lower to branches. `**` is here only for whole arrays,
/// [`Power`](Self::Power); on two numbers it lowers to a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BinaryOperator {
    /// `+`.
    Add,
    /// `-`.
    Subtract,
    /// `*`.
    Multiply,
    /// `/` on floats and complex numbers. Lowering converts integers to floats first, since
    /// `/` on integers gives a float (decision 0014).
    Divide,
    /// `//`: division rounded toward negative infinity, as Python defines it.
    FloorDivide,
    /// `%`: the remainder that has the sign of the divisor, as Python defines it.
    Remainder,
    /// `**` of every pair of elements, only inside an [`Elementwise`] tree (roadmap 1.9.58).
    /// `**` on two numbers is a call instead, of
    /// [`MathFunction::Power`](crate::MathFunction::Power) for floats and complex numbers and a
    /// loop of checked multiplications for integers, and array expansion makes the same per
    /// element, so no other rvalue holds it.
    Power,
    /// `&`.
    BitAnd,
    /// `|`.
    BitOr,
    /// `^`.
    BitXor,
    /// `<<`.
    ShiftLeft,
    /// `>>`: arithmetic on signed integers, logical on unsigned ones.
    ShiftRight,
    /// `==`, giving a `bool`.
    Equal,
    /// `!=`, giving a `bool`.
    NotEqual,
    /// `<`, giving a `bool`.
    Less,
    /// `<=`, giving a `bool`.
    LessEqual,
    /// `>`, giving a `bool`.
    Greater,
    /// `>=`, giving a `bool`.
    GreaterEqual,
}

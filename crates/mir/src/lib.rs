//! The mid-level IR, or MIR: the form every function body takes between the type checker and the
//! backends.
//!
//! A [`Body`] is a list of typed [locals](LocalDeclaration) and a list of
//! [basic blocks](BasicBlock). Each block runs its [statements](Statement) in order and ends in
//! one [`Terminator`], the only place control flow branches. Memory is read and written through
//! [places](Place): a local followed by field, element, slice and value steps, such as
//! `particles[i].velocity` or the view `grid[:, k]`. Decision 0018 explains why the IR has this
//! shape rather than static single assignment form: the reference rules, `noalias` metadata and
//! drops are all stated over places.
//!
//! Where it sits: lowering (an implementation crate) builds one body per function from the typed
//! syntax tree. Drop elaboration, monomorphization and the optimizations rewrite bodies, and the
//! LLVM and Cranelift backends translate them. Every one of those stages reads and writes the types
//! in this crate, and none of them depends on another (decision 0001).
//!
//! What the IR makes explicit, so no later stage guesses:
//!
//! - **Drops**: a [`Drop`](StatementKind::Drop) statement ends each owned value.
//! - **Checks**: an [`Assert`](TerminatorKind::Assert) before each array index and slice
//!   (decision 0010), each division and each checked operation.
//! - **Views**: a slice of an array is a place ending in a [`Slice`](Projection::Slice) step,
//!   and `a.T` and `a.reshape(shape)` end in a [`Transpose`](Projection::Transpose) or
//!   [`Reshape`](Projection::Reshape) step, never a value, because a view is a borrow and
//!   cannot be bound to a name (language reference, "Slices"). An array nobody else holds may
//!   instead move into a new shape, a [`Reshaped`](Rvalue::Reshaped) value that owns its memory.
//! - **Errors**: a call to a function that can fail has an [`ErrorEdge`]; a body fails with
//!   [`Raise`](TerminatorKind::Raise) (decision 0005).
//! - **Argument modes**: each call [`Argument`] is a read-only borrow, an `InOut` borrow or an
//!   owned value, as decision 0006 defines. References never become values.
//! - **Parallel loops**: a `prange` loop's body is a separate [outlined](Body::outlined) body
//!   that runs one iteration, or a chunk of them ([`Body::chunk_end`]). A
//!   [`ParallelFor`](TerminatorKind::ParallelFor) runs it, and lists every place it shares,
//!   every value it reduces into and every array it accumulates into, which the body adds to
//!   only through [`Accumulate`](StatementKind::Accumulate) statements. One that runs on a GPU
//!   can fail, so it has an error edge too.
//! - **Vector loops**: a `simd` loop stays an ordinary loop whose header block is listed in
//!   [`Body::vectorized`], for the backend to vectorize.
//! - **Unit strides**: [`Body::unit_strides`] lists, block by block, arrays whose last stride
//!   a pass has proved is 1, so the backend can find their elements without multiplying by it;
//!   [`Stride`](Rvalue::Stride) reads a stride for that proof.
//! - **Lent values**: [`Body::lent`] lists the locals that hold a second handle on a value
//!   another place owns, so no pass frees one or takes it for an array of its own.
//!
//! [`Body::validate`] checks the structural rules every body keeps, and [`Body::display`] writes
//! the text form used in tests and when debugging the compiler.
//!
//! # Example
//!
//! `def double(x: f64) -> f64: return x * 2.0`, as lowering builds it:
//!
//! ```
//! use mir::{BinaryOperator, Body, Constant, LocalKind, Operand, Place, Rvalue, Statement,
//!     StatementKind, Terminator, TerminatorKind};
//! use source::{FileId, Span};
//! use types::{Float, Mode, Primitive, Type, TypeKind};
//!
//! # #[salsa::db]
//! # #[derive(Clone, Default)]
//! # struct Database { storage: salsa::Storage<Self> }
//! # #[salsa::db]
//! # impl salsa::Database for Database {}
//! # #[salsa::db]
//! # impl database::Db for Database {
//! #     fn parse(&self, _: database::File) -> &database::ParsedFile { unreachable!() }
//! #     fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
//! #         unreachable!()
//! #     }
//! # }
//! let database = Database::default();
//! let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
//! let span = Span::new(FileId::from_index(0), 0, 40);
//!
//! let mut body = Body::new(f64, span);
//! let x = body.push_local(f64, LocalKind::Parameter { name: "x".into(), mode: Mode::Borrow }, span);
//! let entry = body.push_block(Terminator { kind: TerminatorKind::Return, span });
//! body.blocks[entry.index()].statements.push(Statement {
//!     kind: StatementKind::Assign(
//!         Place::from(mir::Local::RETURN),
//!         Rvalue::Binary(
//!             BinaryOperator::Multiply,
//!             Operand::Copy(Place::from(x)),
//!             Operand::Constant(Constant::float(f64, 2.0)),
//!         ),
//!     ),
//!     span,
//! });
//!
//! assert!(body.validate(&database).is_empty());
//! assert_eq!(
//!     body.display(&database).to_string(),
//!     "\
//! fn(_1: f64) -> f64 {
//!     let _0: f64; // return
//!     let _1: f64; // parameter x
//!
//!     bb0: {
//!         _0 = Multiply(copy _1, 2.0_f64);
//!         return;
//!     }
//! }
//! ",
//! );
//! ```

mod array_files;
mod call;
mod check;
mod device;
mod display;
mod files;
mod lines;
mod math;
mod operand;
mod paths;
mod place;
mod statement;
mod text;
mod text_arrays;
mod uses;
mod validate;
mod warnings;

pub use array_files::ArrayFile;
pub use call::{Argument, Builtin, Callee};
pub use check::Check;
pub use device::DeviceMethod;
pub use display::DisplayedBody;
pub use files::FileMethod;
pub use lines::LineReduction;
pub use math::MathFunction;
pub use operand::{
    BinaryOperator, Constant, ConstantValue, ElementCall, Elementwise, Operand, Piece, Rvalue,
    UnaryOperator,
};
pub use paths::PathMethod;
pub use place::{Place, Projection, SliceIndex};
pub use statement::{
    AccumulateOperator, ErrorEdge, Reduction, ReductionOperator, Statement, StatementKind,
    Terminator, TerminatorKind,
};
pub use text::TextMethod;
pub use text_arrays::TextArrayStep;
pub use validate::Invalid;
pub use warnings::WarningsFunction;

use source::Span;
use std::collections::BTreeSet;
use types::{Mode, Type};

/// One function body: its locals and its basic blocks.
///
/// Local [`Local::RETURN`] holds the value the body returns. The parameters follow it, in
/// order, as locals `1..=parameter_count`. Execution starts at block [`BlockId::ENTRY`].
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub struct Body<'db> {
    /// Which forms the body may contain, and so which stages may read it.
    pub phase: Phase,
    /// Every local, indexed by [`Local`].
    pub locals: Vec<LocalDeclaration<'db>>,
    /// How many parameters the function takes; they are locals `1..=parameter_count`.
    pub parameter_count: u32,
    /// Every basic block, indexed by [`BlockId`].
    pub blocks: Vec<BasicBlock<'db>>,
    /// The whole function in the source, for debug information.
    pub span: Span,
    /// The bodies of the function's `prange` loops, each called by a
    /// [`ParallelFor`](TerminatorKind::ParallelFor) that names its position here. They share
    /// the function's phase and type parameters, and pass over them as the function does.
    /// Empty in a function with no `prange`, and in an outlined body itself, since `prange`
    /// loops do not nest.
    pub outlined: Vec<Body<'db>>,
    /// In an outlined body that runs a chunk of iterations in order rather than one, its last
    /// parameter, an `Owned` `i64`: the body runs the iterations from its first parameter up to,
    /// not including, this one (roadmap 2.20). With the loop inside the body, the passes that
    /// make a loop faster see it. `None` in a body that runs one iteration, as a device does, and
    /// in a function.
    pub chunk_end: Option<Local>,
    /// The header block of each `simd` loop, in the order lowering wrote them: the block whose
    /// test decides whether another iteration runs. The loop stays an ordinary loop (decision
    /// 0018); the mark asks the backend to vectorize it, and the checker has already proved
    /// that running its iterations several at a time is safe (decision 0011). Passes that add
    /// blocks keep every existing block's id, so the marks stay on their headers.
    pub vectorized: Vec<BlockId>,
    /// Arrays whose last dimension has stride 1 throughout a block: in block `.0`, the `Array`
    /// at place `.1`, a local or a field of one, has a last stride of 1, so an element's
    /// address needs no multiplication by it, and a backend may leave it out. The pass that
    /// adds an entry has proved it: it tested the stride with [`Stride`](Rvalue::Stride)
    /// before the block runs, and nothing in between can replace the array (roadmap 3.3.1).
    /// Empty until bounds-check hoisting runs; passes that add blocks keep every existing
    /// block's id, so the entries stay on their blocks.
    pub unit_strides: Vec<(BlockId, Place)>,
    /// Locals that hold a second handle on a value another place owns: the branch a conditional
    /// lent, `a if test else b`, copied bit for bit and never dropped (roadmap 1.7.53). Every
    /// other local that owns memory is the only name for it. An array read through one of these
    /// may be the array a statement writes, whatever its name, so a pass that asks whether two
    /// places can share memory by comparing their locals must treat these as sharing with all.
    pub lent: BTreeSet<Local>,
}

impl<'db> Body<'db> {
    /// An empty body in phase [`Phase::Built`] that returns a `returns`, with only the return
    /// local. Add parameters with [`push_local`](Self::push_local) before any other local, then
    /// the blocks, the entry block first.
    ///
    /// ```
    /// use mir::{Body, Local, LocalKind};
    /// use source::{FileId, Span};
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
    /// let body = Body::new(f64, Span::new(FileId::from_index(0), 0, 10));
    /// assert_eq!(body.locals.len(), 1);
    /// assert_eq!(body.locals[Local::RETURN.index()].kind, LocalKind::Return);
    /// assert!(body.blocks.is_empty());
    /// ```
    #[must_use]
    pub fn new(returns: Type<'db>, span: Span) -> Self {
        Self {
            phase: Phase::Built,
            locals: vec![LocalDeclaration {
                ty: returns,
                kind: LocalKind::Return,
                span,
            }],
            parameter_count: 0,
            blocks: Vec::new(),
            span,
            outlined: Vec::new(),
            chunk_end: None,
            vectorized: Vec::new(),
            unit_strides: Vec::new(),
            lent: BTreeSet::new(),
        }
    }

    /// Adds a local of type `ty` and returns it. A parameter also counts toward
    /// [`parameter_count`](Self::parameter_count); add parameters before any other local, or
    /// [`validate`](Self::validate) reports the body.
    ///
    /// ```
    /// use mir::{Body, LocalKind};
    /// use source::{FileId, Span};
    /// use types::{Float, Primitive, Type, TypeKind};
    /// use types::Mode;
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
    /// let span = Span::new(FileId::from_index(0), 0, 10);
    /// let mut body = Body::new(f64, span);
    /// let x = body.push_local(f64, LocalKind::Parameter { name: "x".into(), mode: Mode::Borrow }, span);
    /// let t = body.push_local(f64, LocalKind::Temporary, span);
    /// assert_eq!((x.index(), t.index()), (1, 2));
    /// assert_eq!(body.parameter_count, 1);
    /// ```
    pub fn push_local(&mut self, ty: Type<'db>, kind: LocalKind, span: Span) -> Local {
        if matches!(kind, LocalKind::Parameter { .. }) {
            self.parameter_count += 1;
        }
        self.locals.push(LocalDeclaration { ty, kind, span });
        Local::new(self.locals.len() - 1)
    }

    /// Adds a block with no statements that ends in `terminator`, and returns it.
    ///
    /// ```
    /// use mir::{BlockId, Body, Terminator, TerminatorKind};
    /// use source::{FileId, Span};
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
    /// let span = Span::new(FileId::from_index(0), 0, 10);
    /// let mut body = Body::new(f64, span);
    /// let entry = body.push_block(Terminator { kind: TerminatorKind::Return, span });
    /// assert_eq!(entry, BlockId::ENTRY);
    /// assert!(body.blocks[entry.index()].statements.is_empty());
    /// ```
    pub fn push_block(&mut self, terminator: Terminator<'db>) -> BlockId {
        self.blocks.push(BasicBlock {
            statements: Vec::new(),
            terminator,
        });
        BlockId::new(self.blocks.len() - 1)
    }
}

/// Which forms a body may contain (decision 0018).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    /// As lowering builds it, once per function. Types may contain type parameters, a
    /// [`Drop`](StatementKind::Drop) drops its value only if the value was not moved out, and
    /// whole-array expressions are single [`Elementwise`] rvalues.
    Built,
    /// Ready for a backend: one instance of a function at concrete types, after drop elaboration
    /// and array expansion. No type parameters, every drop unconditional, no `Elementwise`.
    Ready,
}

/// One local: a numbered storage slot in a body, assigned any number of times.
///
/// Locals are small ids; read what one holds from [`Body::locals`] at [`Local::index`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Local(u32);

impl Local {
    /// The local that holds the body's return value, always the first.
    pub const RETURN: Self = Self(0);

    /// The local at `index` in [`Body::locals`].
    ///
    /// # Panics
    ///
    /// If `index` does not fit in a `u32`. A body that large is a compiler bug.
    ///
    /// ```
    /// use mir::Local;
    ///
    /// assert_eq!(Local::new(0), Local::RETURN);
    /// assert_eq!(Local::new(3).index(), 3);
    /// ```
    #[must_use]
    pub fn new(index: usize) -> Self {
        Self(to_u32(index))
    }

    /// The local's position in [`Body::locals`].
    #[must_use]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// What a body knows about one local.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub struct LocalDeclaration<'db> {
    /// The type of the value the local holds.
    pub ty: Type<'db>,
    /// What the local is for.
    pub kind: LocalKind,
    /// Where its value comes from in the source, for debug information.
    pub span: Span,
}

/// What a local is for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LocalKind {
    /// The return value, [`Local::RETURN`].
    Return,
    /// A parameter. A borrowed parameter's storage belongs to the caller: the backend passes it
    /// as a pointer, and nothing else in the IR knows.
    Parameter {
        /// The parameter's name in the source.
        name: String,
        /// How the argument is passed (decision 0006).
        mode: Mode,
    },
    /// A variable the program names.
    Variable {
        /// The variable's name in the source.
        name: String,
    },
    /// A value the compiler introduced: an intermediate result, an error value or a drop flag.
    Temporary,
}

/// The id of one basic block: its position in [`Body::blocks`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(u32);

impl BlockId {
    /// The block execution starts in, always the first.
    pub const ENTRY: Self = Self(0);

    /// The block at `index` in [`Body::blocks`].
    ///
    /// # Panics
    ///
    /// If `index` does not fit in a `u32`. A body that large is a compiler bug.
    ///
    /// ```
    /// use mir::BlockId;
    ///
    /// assert_eq!(BlockId::new(0), BlockId::ENTRY);
    /// assert_eq!(BlockId::new(2).index(), 2);
    /// ```
    #[must_use]
    pub fn new(index: usize) -> Self {
        Self(to_u32(index))
    }

    /// The block's position in [`Body::blocks`].
    #[must_use]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// A straight run of statements that ends in one terminator. Control enters only at the top and
/// leaves only through the terminator.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub struct BasicBlock<'db> {
    /// The statements, run in order.
    pub statements: Vec<Statement<'db>>,
    /// Where control goes next.
    pub terminator: Terminator<'db>,
}

/// Converts a position in a body's locals or blocks to the `u32` an id stores.
///
/// # Panics
///
/// If `index` does not fit in a `u32`: no function has four billion locals or blocks, so a body
/// that does is a compiler bug.
fn to_u32(index: usize) -> u32 {
    let converted = u32::try_from(index);
    assert!(
        converted.is_ok(),
        "a body has fewer than 2^32 locals and blocks"
    );
    converted.unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests;

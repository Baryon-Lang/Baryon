//! The SPIR-V backend: writes the body of a `prange` loop over device arrays as a compute
//! kernel that Vulkan runs on a GPU (decision 0093, roadmap 4.5.2).
//!
//! It is an *implementation* crate, as `docs/architecture.md` defines the kinds: it reads the
//! mid-level IR, which it does not change, and returns the words of a SPIR-V module, which it
//! writes itself with no compiler and no library in between. Loading the kernel, sending it to
//! a device and reporting its failures belong to the host.
//!
//! # What a kernel is
//!
//! [`kernel()`] takes an *outlined* body, which computes one iteration, and returns a [`Kernel`].
//! Its module needs Vulkan 1.2 and has the entry point `main`, which computes iterations. With
//! reductions it also has `combine`, which joins their results. Both read three 64-bit push
//! constants:
//!
//! | Offset | `main` | `combine` |
//! | --- | --- | --- |
//! | 0 | The device address of the arguments | The same |
//! | 8 | The first iteration of the dispatch | The first block of the dispatch |
//! | 16 | Not read | How many blocks apart the results are |
//!
//! The arguments are one run of device memory:
//!
//! | Offset | Contents |
//! | --- | --- |
//! | 0 | The number of iterations |
//! | 8 | The device address of the failure record |
//! | 16 | One device address per number reduced, where its results go; a complex number is two |
//! | [`Kernel::arguments`] | Each argument of the loop, laid out as `types::layout` says |
//! | The end | [`Kernel::tables`], the constants the kernel looks up |
//!
//! Every group of [`Kernel::group`] threads computes that many consecutive iterations, so a
//! dispatch starts at a multiple of the group's size and the host may split a long loop into
//! several dispatches at any such multiple without changing a bit of the result.
//!
//! # Reductions
//!
//! A reduction combines contributions in a tree that depends only on the number of iterations
//! (decision 0093): neighbours first, then neighbouring pairs, and so on. `main` combines each
//! block of 256 iterations and stores one result per block. `combine` does the same to 256
//! results, `stride` blocks apart; the host dispatches it with strides 1, 256, 65536 and so on
//! until one result is left, and combines that with the variable's value before the loop. The sum
//! of complex numbers is two sums, of the real parts and of the imaginary parts.
//!
//! # Failed checks
//!
//! A panic cannot stop a program from a device. The first check that fails writes the failure
//! record, 32 bytes the host clears first: a 32-bit flag, the check's position in
//! [`Kernel::checks`], and up to three 64-bit values the message reports. The thread it failed
//! in stops, and the host panics once the loop has ended.
//!
//! # Example
//!
//! The kernel of a loop whose body does nothing:
//!
//! ```
//! use mir::{BasicBlock, Body, LocalDeclaration, LocalKind, Terminator, TerminatorKind};
//! use source::{FileId, Span};
//! use spirv_backend::{Loop, Program, kernel};
//! use types::{Integer, Mode, Primitive, Type, TypeKind};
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
//!
//! let database = Database::default();
//! let span = Span::new(FileId::from_index(0), 0, 1);
//! let mut body = Body::new(Type::new(&database, TypeKind::None), span);
//! body.locals.push(LocalDeclaration {
//!     ty: Type::new(&database, TypeKind::Primitive(Primitive::Integer(Integer::I64))),
//!     kind: LocalKind::Parameter { name: "i".to_owned(), mode: Mode::Owned },
//!     span,
//! });
//! body.parameter_count = 1;
//! body.blocks.push(BasicBlock {
//!     statements: Vec::new(),
//!     terminator: Terminator { kind: TerminatorKind::Return, span },
//! });
//!
//! let program = Program {
//!     declared: &|_| unreachable!("the loop names no struct"),
//!     destructor: &|_| false,
//!     function: &|_, _| None,
//!     math: &|_| None,
//!     wraps: false,
//! };
//! let kernel = kernel(&database, &Loop { body: &body, reductions: &[] }, &program)?;
//! // Every SPIR-V module starts with this number.
//! assert_eq!(kernel.words[0], 0x0723_0203);
//! assert_eq!(kernel.group, 64);
//! # Ok::<(), spirv_backend::Unsupported>(())
//! ```

mod arithmetic;
mod calls;
mod code;
mod complex;
mod control;
mod convert;
mod exact;
mod failure;
mod floor;
mod function;
mod graph;
mod kernel;
mod memory;
mod messages;
mod module;
mod opcode;
mod place;
mod reduce;
mod remainder;
mod routine;
mod tables;
mod ty;

pub use failure::{FailedCheck, Failure};
pub use kernel::{Kernel, Loop, kernel};

use mir::{Body, MathFunction};
use source::Span;
use std::fmt;
use types::{Declared, Item, Nominal, Type};

/// Finds the ready body of a function at its type arguments; `None` when it has none.
pub type FindFunction<'a, 'db> = dyn Fn(Item<'db>, &[Type<'db>]) -> Option<&'a Body<'db>> + 'a;

/// What the backend asks of the program a loop is part of.
pub struct Program<'a, 'db> {
    /// What each struct and enum declares, as `types::layout` asks for it.
    pub declared: &'a dyn Fn(&Nominal<'db>) -> Declared<'db>,
    /// Whether a struct has a `__del__`, which would have to run when its value goes away.
    pub destructor: &'a dyn Fn(&Nominal<'db>) -> bool,
    /// The functions the loop's body may call.
    pub function: &'a FindFunction<'a, 'db>,
    /// The program's function that computes a function of `math` for an `f64`, for those that
    /// Vulkan lets each device round its own way (decision 0103); `None` when it has none.
    pub math: &'a dyn Fn(MathFunction) -> Option<Item<'db>>,
    /// Whether integer arithmetic wraps on overflow, as a release build's does, instead of
    /// failing a check.
    pub wraps: bool,
}

/// Something a loop on a device does that this backend does not compile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported {
    /// What is not supported, as a phrase: "a value of type `str`".
    what: String,
    /// The statement that does it, in the loop or in a function it calls.
    span: Option<Span>,
}

impl Unsupported {
    /// The error for `what`.
    fn new(what: impl Into<String>) -> Self {
        Self {
            what: what.into(),
            span: None,
        }
    }

    /// The same error in the statement at `span`, unless it already says where it is.
    fn at(self, span: Span) -> Self {
        Self {
            span: self.span.or(Some(span)),
            ..self
        }
    }

    /// The statement that does it, in the loop or in a function it calls, when one does.
    #[must_use]
    pub fn span(&self) -> Option<Span> {
        self.span
    }
}

impl fmt::Display for Unsupported {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "a loop on a GPU does not support {} yet",
            self.what
        )
    }
}

impl std::error::Error for Unsupported {}

#[cfg(test)]
mod tests;

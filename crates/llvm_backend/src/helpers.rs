//! Small functions of a program that a loop calls and that take an exponential, a sine or a
//! cosine, such as `def bell(z: f64) -> f64: return exp(-0.5 * z * z)` (roadmap 1.13.29).
//!
//! LLVM puts such a function into the loop that calls it, and could then compute eight of its
//! calls at once as in a loop that holds the mathematics itself (the `eight_lanes` module), if
//! two marks were there: one on the call of the mathematical function, which is written with the
//! helper, and one on the loop, which is written with its caller. Neither changes a result or
//! makes LLVM put more functions into loops than it did.
//!
//! The mark on the loop asks for eight iterations to a step, which would be a poor choice for a
//! loop with no such mathematics. So the caller asks about each function its loop calls, by the
//! callback of [`Module::helpers`], which answers from the [`Helper`] of each body.

use crate::Module;
use crate::eight_lanes::{has_eight, mathematics};
use crate::flow::{passed_by, predecessors, successors};
use crate::math::is_intrinsic;
use mir::{Body, Callee, MathFunction, TerminatorKind};
use types::{Float, Item, Primitive, Type, TypeKind};

/// The most statements and calls a [`Helper`] may have. LLVM puts a function of more into its
/// callers only now and then.
const LARGEST: usize = 100;

/// What a caller needs to know of a function to compute eight of its calls at once.
///
/// ```
/// # use source::{FileId, Span};
/// # use types::{Float, Primitive, Type, TypeKind};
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
/// # let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
/// # let span = Span::new(FileId::from_index(0), 0, 0);
/// use mir::{Body, Terminator, TerminatorKind};
///
/// // A function that only returns: small enough, with no mathematics.
/// let mut body = Body::new(f64, span);
/// body.push_block(Terminator { kind: TerminatorKind::Return, span });
/// let helper = llvm_backend::Helper::of(&database, &body).unwrap();
/// assert!(!helper.mathematics);
/// assert!(helper.calls.is_empty());
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Helper<'db> {
    /// Whether it takes an exponential, a sine or a cosine of an `f64` itself.
    pub mathematics: bool,
    /// The functions it calls, with their type arguments. It qualifies only if they all do.
    pub calls: Vec<(Item<'db>, Vec<Type<'db>>)>,
}

impl<'db> Helper<'db> {
    /// What a caller needs to know of the function of `body`, or `None` when LLVM could not
    /// compute eight of its calls at once: it is large, holds a loop or a check that can stop the
    /// program, calls a function that can fail or is not known, makes a call behind a test, or
    /// takes both a sine and a cosine, which one call gives.
    ///
    /// Cost: a look at each block, and for each call a walk over the blocks.
    #[must_use]
    pub fn of(database: &'db dyn database::Db, body: &Body<'db>) -> Option<Self> {
        let size = |block: &mir::BasicBlock<'db>| block.statements.len() + 1;
        if body.blocks.iter().map(size).sum::<usize>() > LARGEST {
            return None;
        }
        let kind = |block: usize| &body.blocks[block].terminator.kind;
        let mut helper = Self {
            mathematics: false,
            calls: Vec::new(),
        };
        let mut taken = Vec::new();
        let mut ends = Vec::new();
        let mut called = Vec::new();
        for index in 0..body.blocks.len() {
            match kind(index) {
                TerminatorKind::Goto(_)
                | TerminatorKind::Branch { .. }
                | TerminatorKind::Switch { .. }
                | TerminatorKind::Unreachable => {}
                TerminatorKind::Return => ends.push(index),
                TerminatorKind::Call {
                    callee:
                        Callee::Function {
                            item,
                            type_arguments,
                        },
                    error: None,
                    ..
                } => {
                    helper.calls.push((*item, type_arguments.clone()));
                    called.push(index);
                }
                terminator => {
                    let function = mathematics(terminator)?;
                    helper.mathematics |=
                        has_eight(terminator) && gives_f64(database, body, terminator);
                    taken.push(function);
                    if !is_intrinsic(function) {
                        called.push(index);
                    }
                }
            }
        }
        let predecessors = predecessors(body);
        let both = taken.contains(&MathFunction::Sin) && taken.contains(&MathFunction::Cos);
        let tested = || {
            called
                .iter()
                .any(|&call| passed_by(&predecessors, call, &ends, 0))
        };
        (!both && !has_loop(body) && !tested()).then_some(helper)
    }
}

/// Whether the call `terminator` of `body` puts an `f64` into a local.
fn gives_f64<'db>(
    database: &'db dyn database::Db,
    body: &Body<'db>,
    terminator: &TerminatorKind<'db>,
) -> bool {
    let TerminatorKind::Call { destination, .. } = terminator else {
        return false;
    };
    let f64 = TypeKind::Primitive(Primitive::Float(Float::F64));
    destination.projections.is_empty()
        && *body.locals[destination.local.index()].ty.kind(database) == f64
}

/// Whether some way through `body` comes back to a block it has left.
fn has_loop(body: &Body<'_>) -> bool {
    // Blocks no way leads to any more are taken away until none is left, or only loops are.
    let mut entries = vec![0_usize; body.blocks.len()];
    for block in &body.blocks {
        for target in successors(&block.terminator.kind) {
            entries[target.index()] += 1;
        }
    }
    let mut free: Vec<usize> = (0..entries.len()).filter(|&at| entries[at] == 0).collect();
    let mut taken = 0;
    while let Some(block) = free.pop() {
        taken += 1;
        for target in successors(&body.blocks[block].terminator.kind) {
            entries[target.index()] -= 1;
            if entries[target.index()] == 0 {
                free.push(target.index());
            }
        }
    }
    taken < body.blocks.len()
}

/// Answers whether LLVM can compute eight calls of a function, at these type arguments, at once:
/// `None` when it cannot, and otherwise whether the function, or one it calls, takes an
/// exponential, a sine or a cosine.
pub type FindHelper<'a, 'db> = dyn Fn(Item<'db>, &[Type<'db>]) -> Option<bool> + 'a;

/// The callback a module without [`Module::helpers`] uses: nothing is known of any function.
pub(crate) fn none(_: Item<'_>, _: &[Type<'_>]) -> Option<bool> {
    None
}

impl<'a, 'db> Module<'a, 'db> {
    /// Gives the module `helper`, which tells whether LLVM can compute eight calls of a function
    /// at once, from the [`Helper`] of its body and of those it calls. Without it, a loop that
    /// takes its mathematics through a function computes one iteration at a time, with the same
    /// results.
    ///
    /// ```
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
    /// let database = Database::default();
    /// let sources = source::SourceMap::new();
    /// let declared = |_: &types::Nominal<'_>| types::Declared::Struct(Vec::new());
    /// let symbol = |_: &types::Item<'_>, _: &[types::Type<'_>]| String::new();
    /// let names = |_: &types::Nominal<'_>| llvm_backend::ClassNames::default();
    /// let helper = |_: types::Item<'_>, _: &[types::Type<'_>]| Some(true);
    /// let mut module =
    ///     llvm_backend::Module::new(&database, &sources, &declared, &names, &symbol);
    /// module.helpers(&helper);
    /// assert_eq!(module.finish(), "");
    /// ```
    pub fn helpers(&mut self, helper: &'a FindHelper<'a, 'db>) {
        self.types.helper = helper;
    }
}

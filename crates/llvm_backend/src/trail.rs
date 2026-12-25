//! The trail of an error: where it was raised and each call it left, so that a program an error
//! ends says where, as Python's traceback does.
//!
//! An error is a value that travels back through returns (decision 0005), so nothing on the
//! stack remembers its way once it reaches `main`. A module that traces errors
//! ([`Module::trace_errors`](crate::Module::trace_errors)), as a debug build's does, notes the
//! way as it goes:
//!
//! - a `raise` calls `baryon_rt_error_raised`, which starts a trail. One whose error is caught
//!   in the same function, or waits while a `finally` or an `__exit__` runs, moves its error to
//!   a local first, and the trail starts there, with `baryon_rt_error_started`;
//! - the block at a call's error edge calls `baryon_rt_error_passed`, which adds the call to
//!   the trail;
//! - the trail stays beside the error in the caller, in a slot of its own for each local that may
//!   hold the error, and follows it from local to local. A `raise` of an error with a trail goes
//!   on with that trail, whatever other errors were raised and caught in between: a bare `raise`
//!   is one, and so is a call whose error no `except` catches.
//!
//! Only locals whose error the function can raise have such a slot, so a function that catches
//! all it is given notes nothing. The way of a call that succeeds holds one store at the
//! function's start for each slot, and a module that does not trace has none of this.

use crate::function::Function;
use crate::module::Module;
use mir::{BlockId, Body, Callee, Local, Operand, Place, Rvalue, StatementKind, TerminatorKind};
use source::Span;
use std::collections::HashMap;
use std::fmt::Write as _;

/// The runtime's `Trail`: the last step's number, how many came before it, and where the first is.
const TRAIL: &str = "{ i64, i64, ptr }";

/// What a function notes of the errors that pass through it.
#[derive(Default)]
pub(crate) struct Trail {
    /// Whether each local has a slot for its error's trail; empty in a module that does not
    /// trace errors.
    tracked: Vec<bool>,
    /// The block at each error edge whose error the function may raise.
    edges: HashMap<BlockId, Edge>,
}

/// A call's error edge.
struct Edge {
    /// The call.
    call: Span,
    /// The local that receives the error.
    error: Local,
    /// Whether the callee is a function of the program or a library written in Baryon, which has
    /// noted its own part of the trail; the runtime notes nothing.
    noted: bool,
}

impl Module<'_, '_> {
    /// Has each function note where an error is raised and the calls it leaves, so that a program
    /// an error ends prints them before the error, as Python's traceback does.
    /// Files are named from the directory given to [`debug_info`](Self::debug_info), so call that
    /// first, and both before [`define`](Self::define).
    ///
    /// Cost: at each error raised, a few stores for the `raise` and for each call it leaves; when
    /// none is raised, one store per local that may hold an error to raise. A release build does
    /// not ask for it, and its code is the same as without it.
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
    /// let mut module =
    ///     llvm_backend::Module::new(&database, &sources, &declared, &names, &symbol);
    /// module.debug_info("/home/ada/heat");
    /// module.trace_errors();
    /// assert!(!module.finish().contains("baryon_rt_error"));
    /// ```
    pub fn trace_errors(&mut self) {
        self.constants.traces = true;
    }
}

impl Trail {
    /// What to note in `body`: nothing when its module does not trace errors, as `traces` says.
    pub(crate) fn new(traces: bool, body: &Body<'_>) -> Self {
        if !traces {
            return Self::default();
        }
        let mut tracked = vec![false; body.locals.len()];
        for block in &body.blocks {
            if let TerminatorKind::Raise(error) = &block.terminator.kind
                && let Some(place) = place(error)
            {
                tracked[place.local.index()] = true;
            }
        }
        if !tracked.contains(&true) {
            return Self::default();
        }
        // The locals an error comes from, and those that one comes from.
        let mut grew = true;
        while grew {
            grew = false;
            for (to, from) in moves(body) {
                if tracked[to.index()] && !tracked[from.index()] {
                    tracked[from.index()] = true;
                    grew = true;
                }
            }
        }
        let mut edges = HashMap::new();
        for block in &body.blocks {
            if let TerminatorKind::Call {
                callee,
                error: Some(edge),
                ..
            } = &block.terminator.kind
                && tracked[edge.error.index()]
            {
                let call = block.terminator.span;
                let noted = matches!(callee, Callee::Function { .. });
                let error = edge.error;
                edges.insert(edge.target, Edge { call, error, noted });
            }
        }
        Self { tracked, edges }
    }

    /// Whether `local` has a slot for its error's trail.
    fn tracks(&self, local: Local) -> bool {
        self.tracked.get(local.index()) == Some(&true)
    }

    /// The code at the function's start: each slot, holding no trail.
    pub(crate) fn prologue(&self) -> String {
        let mut code = String::new();
        for (local, _) in self
            .tracked
            .iter()
            .enumerate()
            .filter(|&(_, &tracked)| tracked)
        {
            let _ = writeln!(code, "  %trail{local} = alloca {TRAIL}");
            let _ = writeln!(code, "  store {TRAIL} zeroinitializer, ptr %trail{local}");
        }
        code
    }
}

/// The place `operand` reads, or `None` for a constant.
fn place<'operand>(operand: &'operand Operand<'_>) -> Option<&'operand Place> {
    match operand {
        Operand::Move(place) | Operand::Copy(place) => Some(place),
        Operand::Constant(_) => None,
    }
}

/// Every assignment of `body` that sets a whole local from another place, as the two locals.
fn moves<'body>(body: &'body Body<'_>) -> impl Iterator<Item = (Local, Local)> + 'body {
    let statements = body.blocks.iter().flat_map(|block| &block.statements);
    statements.filter_map(|statement| match &statement.kind {
        StatementKind::Assign(to, Rvalue::Use(from)) if to.projections.is_empty() => {
            Some((to.local, place(from)?.local))
        }
        _ => None,
    })
}

impl<'db> Function<'_, '_, 'db> {
    /// Notes that the error at the error edge whose block is `block`, when it is one, left the
    /// call.
    pub(crate) fn note_edge(&mut self, block: BlockId) {
        let Some(edge) = self.trail.edges.get(&block) else {
            return;
        };
        let (call, slot, noted) = (edge.call, edge.error.index(), edge.noted);
        self.span = call;
        let site = self.site(call);
        self.declare(
            "baryon_rt_error_passed",
            "declare void @baryon_rt_error_passed(ptr, i1 zeroext, ptr) nounwind",
        );
        self.line(&format!(
            "call void @baryon_rt_error_passed(ptr {site}, i1 zeroext {noted}, ptr %trail{slot})"
        ));
    }

    /// Has the trail of the error in `value` follow it to `to`, set to `value` whole. An error
    /// made here has none, and one starts when a `raise` makes the move.
    pub(crate) fn note_move(&mut self, to: &Place, value: &Rvalue<'db>) {
        if !to.projections.is_empty() || !self.trail.tracks(to.local) {
            return;
        }
        let from = match value {
            Rvalue::Use(operand) => place(operand).map(|place| place.local),
            _ => None,
        };
        let trail = match from.filter(|&from| self.trail.tracks(from)) {
            Some(from) => self.emit(&format!("load {TRAIL}, ptr %trail{}", from.index())),
            None => "zeroinitializer".to_owned(),
        };
        let to = to.local.index();
        self.line(&format!("store {TRAIL} {trail}, ptr %trail{to}"));
        // Only a `raise` starts a trail: `e = ValueError("low")` makes an error and raises none.
        if self.constants.is_raise(self.span) {
            let site = self.site(self.span);
            self.declare(
                "baryon_rt_error_started",
                "declare void @baryon_rt_error_started(ptr, ptr) nounwind",
            );
            self.line(&format!(
                "call void @baryon_rt_error_started(ptr {site}, ptr %trail{to})"
            ));
        }
    }

    /// Forgets the trail of the error `destination` held before a call sets it.
    pub(crate) fn note_result(&mut self, destination: &Place) {
        if destination.projections.is_empty() && self.trail.tracks(destination.local) {
            let slot = destination.local.index();
            self.line(&format!("store {TRAIL} zeroinitializer, ptr %trail{slot}"));
        }
    }

    /// Notes that the function raises `error`: with the trail it has, or with a new one that
    /// starts here. The common case, an error passed straight on to the caller, needs no note
    /// beside that of its error edge.
    pub(crate) fn note_raise(&mut self, error: &Operand<'db>) {
        if !self.constants.traces {
            return;
        }
        let tracked = place(error).filter(|place| self.trail.tracks(place.local));
        // In a block that drops nothing, nothing runs between the call and the `raise`, so the
        // error the call raised is still the last the runtime noted. A drop may run a `__del__`,
        // which may raise and catch errors of its own.
        let edge = self.trail.edges.get(&self.block);
        let statements = &self.body.blocks[self.block.index()].statements;
        if edge.is_some_and(|edge| tracked.is_some_and(|place| place.local == edge.error))
            && !statements
                .iter()
                .any(|statement| matches!(statement.kind, StatementKind::Drop(_)))
        {
            return;
        }
        let trail = tracked.map_or_else(
            || "null".to_owned(),
            |place| format!("%trail{}", place.local.index()),
        );
        let site = self.site(self.span);
        self.declare(
            "baryon_rt_error_raised",
            "declare void @baryon_rt_error_raised(ptr, ptr) nounwind",
        );
        self.line(&format!(
            "call void @baryon_rt_error_raised(ptr {site}, ptr {trail})"
        ));
    }

    /// The runtime's `Site` of `span` in this function, as a constant.
    fn site(&mut self, span: Span) -> String {
        let name = self.name.clone();
        self.constants.site(span, &name)
    }
}

//! How each parameter arrives, and which locals a body changes, so a read-only parameter it
//! changes gets a copy of its own.
//!
//! A `Borrow` parameter that is not passed by value arrives as a `noalias readonly` pointer to
//! the caller's memory. The language reference ("Values and references") says a copy type is
//! passed by value: the function holds its own copy and may change it without the caller
//! seeing. A `Copy` struct is passed by pointer all the same, so a body that changed it wrote
//! through the caller's pointer: the caller's value changed, and with the pointer marked
//! `readonly` the store was undefined behaviour that let LLVM read a loop's condition once
//! (roadmap 1.9.161). A parameter this module finds changed is copied into a slot of its own on
//! entry instead; one the body only reads keeps the caller's pointer and costs no copy.

use mir::{Argument, Body, Place, StatementKind, TerminatorKind};

/// How a parameter arrives, which decides where its local lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Passing {
    /// Not a parameter, or a parameter passed by value: the local is a stack slot.
    Slot,
    /// A borrow passed as a pointer: the local is the caller's memory, at the parameter.
    Pointer,
    /// A borrow passed as a pointer that the body changes: the local is a stack slot that
    /// the entry block fills from the caller's memory.
    Copied,
}

/// Whether each local of `body`, by index, is written anywhere in it: assigned whole or in
/// part, added into, dropped, given as a call's destination, or passed where the callee or a
/// `prange` body may change it (`InOut`, a reduction or an accumulation).
///
/// The answer is about the body's text, not its paths: a write in a branch never taken still
/// counts, which at worst copies a parameter that did not need it.
pub(super) fn changed(body: &Body<'_>) -> Vec<bool> {
    let mut changed = vec![false; body.locals.len()];
    let mut mark = |place: &Place| {
        if let Some(flag) = changed.get_mut(place.local.index()) {
            *flag = true;
        }
    };
    for block in &body.blocks {
        for statement in &block.statements {
            match &statement.kind {
                StatementKind::Assign(place, _)
                | StatementKind::Drop(place)
                | StatementKind::Accumulate { place, .. } => mark(place),
            }
        }
        match &block.terminator.kind {
            TerminatorKind::Call {
                arguments,
                destination,
                ..
            } => {
                mark(destination);
                in_out(arguments, &mut mark);
            }
            TerminatorKind::ParallelFor {
                arguments,
                reductions,
                accumulations,
                ..
            } => {
                in_out(arguments, &mut mark);
                for reduction in reductions {
                    mark(&reduction.place);
                }
                for place in accumulations {
                    mark(place);
                }
            }
            _ => {}
        }
    }
    changed
}

/// Marks the place of each `InOut` argument in `arguments`.
fn in_out(arguments: &[Argument<'_>], mark: &mut impl FnMut(&Place)) {
    for argument in arguments {
        if let Argument::InOut(place) = argument {
            mark(place);
        }
    }
}

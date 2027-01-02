//! Reads an array where it is when an expression reads a copy of it, `a.copy() / 2.0`.
//!
//! Lowering writes the copy of an array of two or more dimensions as a call of
//! [`Builtin::Copy`], since a call copies elements that lie next to each other all at once. A
//! call ends its block, so fusion, which looks inside one block, never saw the copy. Here the
//! call becomes the whole-array expression `copy a` at the start of the block it goes to, and
//! the fusion of temporaries decides, by its own rules, whether the reader can read `a`
//! instead. When it cannot, the call is put back.
//!
//! Only an array known to lie in one piece is read this way: a variable, a computed value or a
//! field. A view, and a parameter that may be given one, keep the copy, because reading a
//! column with steps between its elements in an expression can take longer than copying it
//! first: 1.6 times as long for a hundred rows of 3 elements seen from the side.

use crate::fusion;
use mir::{
    Argument, BlockId, Body, Builtin, Callee, Elementwise, Local, LocalKind, Operand, Place,
    Rvalue, Statement, StatementKind, Terminator, TerminatorKind,
};
use types::Mode;

/// Fuses each copy of an array of `body` that one whole-array expression reads, and joins the
/// block after the copy to the one before it.
///
/// The blocks are visited last first, so that both copies of `a.copy() - b.copy()` are fused:
/// once the second is, the reader is in the block that the first goes to.
///
/// Cost: one pass over the body, and for each copy of an array the scan that fuses a temporary.
pub(crate) fn read_in_place(db: &dyn salsa::Database, body: &mut Body<'_>, mentions: &[usize]) {
    for block in (0..body.blocks.len()).rev() {
        let Some(copy) = copy_at(body, block) else {
            continue;
        };
        if is_in_one_piece(body, &copy.array)
            && fusion::is_fusible(db, body, copy.into)
            && entries(body, copy.next) == 1
        {
            fuse_copy(db, body, block, copy, mentions);
        }
    }
}

/// A call of [`Builtin::Copy`] at the end of a block.
pub(crate) struct ArrayCopy {
    /// The array it copies.
    pub(crate) array: Place,
    /// The local it copies into.
    pub(crate) into: Local,
    /// The block it goes to.
    pub(crate) next: BlockId,
}

/// The copy that ends `block` of `body`; `None` for any other terminator.
pub(crate) fn copy_at(body: &Body<'_>, block: usize) -> Option<ArrayCopy> {
    match &body.blocks[block].terminator.kind {
        TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Copy),
            arguments,
            destination,
            target,
            error: None,
        } if destination.projections.is_empty() => match arguments.as_slice() {
            [Argument::Borrow(array)] => Some(ArrayCopy {
                array: array.clone(),
                into: destination.local,
                next: *target,
            }),
            _ => None,
        },
        _ => None,
    }
}

/// Whether the elements of the array at `place` lie next to each other whatever the program does:
/// it is no view, and no parameter that a caller may give a view.
fn is_in_one_piece(body: &Body<'_>, place: &Place) -> bool {
    let borrowed = place.projections.is_empty()
        && body
            .locals
            .get(place.local.index())
            .is_none_or(|declaration| {
                matches!(
                    declaration.kind,
                    LocalKind::Parameter {
                        mode: Mode::Borrow | Mode::InOut,
                        ..
                    }
                )
            });
    !borrowed && !place.is_view()
}

/// How many times the terminators of `body` name `block` as a place to go to.
fn entries(body: &Body<'_>, block: BlockId) -> usize {
    body.blocks
        .iter()
        .map(|from| match &from.terminator.kind {
            TerminatorKind::Goto(target) | TerminatorKind::Assert { target, .. } => {
                usize::from(*target == block)
            }
            TerminatorKind::Branch {
                then, otherwise, ..
            } => usize::from(*then == block) + usize::from(*otherwise == block),
            TerminatorKind::Switch {
                cases, otherwise, ..
            } => {
                cases.iter().filter(|(_, target)| *target == block).count()
                    + usize::from(*otherwise == block)
            }
            TerminatorKind::Call { target, error, .. }
            | TerminatorKind::ParallelFor {
                target,
                device: error,
                ..
            } => {
                usize::from(*target == block)
                    + usize::from(error.as_ref().is_some_and(|edge| edge.target == block))
            }
            TerminatorKind::Return | TerminatorKind::Raise(_) | TerminatorKind::Unreachable => 0,
        })
        .sum()
}

/// Fuses `copy`, the call that ends `block`, into its reader, or leaves the call as it is. The
/// block after the call must be entered from the call alone.
fn fuse_copy(
    db: &dyn salsa::Database,
    body: &mut Body<'_>,
    block: usize,
    copy: ArrayCopy,
    mentions: &[usize],
) {
    let (into, next) = (copy.into, copy.next.index());
    let span = body.blocks[block].terminator.span;
    let leaf = Elementwise::Leaf(Operand::Copy(copy.array));
    let statement = Statement {
        kind: StatementKind::Assign(into.into(), Rvalue::Elementwise(Box::new(leaf))),
        span,
    };
    body.blocks[next].statements.insert(0, statement);
    while fusion::fuse_one(db, body, next, mentions) {}
    let reader = &mut body.blocks[next];
    if fusion::assigns(&reader.statements[0], into) {
        reader.statements.remove(0);
        return;
    }
    let statements = std::mem::take(&mut reader.statements);
    let gone = Terminator {
        kind: TerminatorKind::Unreachable,
        span,
    };
    let terminator = std::mem::replace(&mut reader.terminator, gone);
    body.blocks[block].statements.extend(statements);
    body.blocks[block].terminator = terminator;
}

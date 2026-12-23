//! The message of a failed `assert`, which a device does not compute.
//!
//! Lowering tests an assertion that has a message to build with a branch, and builds the text on
//! the path taken when the condition is false (roadmap 1.7.44):
//!
//! ```text
//! bb0: branch holds -> [true: bb2, false: bb1]
//! bb1: message = format("assertion failed: ", x)
//!      assert holds (assertion: move message) -> bb3
//! ```
//!
//! A device has no text, so a kernel is written from the body with that branch turned into the
//! assertion it stands for, without the message: `assert holds (assertion) -> bb2`. When it
//! fails, the host quotes the `assert` from the source instead. A message that is a constant
//! needs no branch, and the host prints it.

use database::Db;
use mir::{Body, Check, Local, Operand, Place, TerminatorKind};
use std::borrow::Cow;
use std::collections::BTreeSet;
use types::{Type, TypeKind};

/// `body` without the code that builds the messages of its assertions, and with no type for
/// each local only that code used, so that no variable is made for it. `body` itself when it
/// builds none.
///
/// Cost: one pass over the blocks for a body with no message to build, and otherwise a copy of
/// the body.
pub(crate) fn without_messages<'b, 'db>(
    db: &'db dyn Db,
    body: &'b Body<'db>,
) -> Cow<'b, Body<'db>> {
    let tested: BTreeSet<Local> = body
        .blocks
        .iter()
        .filter_map(|block| match &block.terminator.kind {
            TerminatorKind::Assert {
                condition,
                check:
                    Check::Assertion {
                        message: Some(Operand::Copy(_) | Operand::Move(_)),
                    },
                ..
            } => local(condition),
            _ => None,
        })
        .collect();
    if tested.is_empty() {
        return Cow::Borrowed(body);
    }
    let mut body = body.clone();
    for block in &mut body.blocks {
        if let TerminatorKind::Branch {
            condition, then, ..
        } = &block.terminator.kind
            && local(condition).is_some_and(|condition| tested.contains(&condition))
        {
            block.terminator.kind = TerminatorKind::Assert {
                condition: condition.clone(),
                check: Check::Assertion { message: None },
                target: *then,
            };
        }
    }
    let used = used_locals(&body);
    let nothing = Type::new(db, TypeKind::None);
    let parameters = body.parameter_count as usize;
    for (position, declared) in body.locals.iter_mut().enumerate().skip(parameters + 1) {
        if !used.contains(&Local::new(position)) {
            declared.ty = nothing;
        }
    }
    Cow::Owned(body)
}

/// The local `condition` reads whole, if it reads one.
fn local(condition: &Operand<'_>) -> Option<Local> {
    match condition {
        Operand::Copy(Place { local, projections }) if projections.is_empty() => Some(*local),
        _ => None,
    }
}

/// The locals named in the blocks of `body` that its entry reaches.
fn used_locals(body: &Body<'_>) -> BTreeSet<Local> {
    let mut used = BTreeSet::new();
    let mut seen = vec![false; body.blocks.len()];
    let mut pending = vec![0];
    while let Some(position) = pending.pop() {
        if std::mem::replace(&mut seen[position], true) {
            continue;
        }
        let block = &body.blocks[position];
        for statement in &block.statements {
            used.extend(statement.kind.locals());
        }
        used.extend(block.terminator.kind.locals());
        pending.extend(crate::graph::successors(&block.terminator.kind));
    }
    used
}

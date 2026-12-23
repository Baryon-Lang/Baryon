//! The second loop that finds which of several conversions failed first (roadmap 2.14).
//!
//! A loop whose conversions share one note ([`late_checks`](crate::late_checks)) knows after its
//! last pass that a value was lost, not where. This module adds a copy of the loop's blocks to the
//! body, reached only then. The copy starts from the first pass again and checks each conversion
//! at once, so it panics where a loop that never left its checks for later would have.
//!
//! # When a loop can run again
//!
//! The copy must read what the first run read:
//!
//! - **Locals.** One that a pass reads before writing, such as the counter or a running sum, is
//!   saved before the loop and set back before the copy.
//! - **Elements.** Those the loop stored are not set back, so a loop that reads an array it also
//!   stores into, as one that brightens an image in place, is refused. Two names never share
//!   elements where one of them is stored into: a view has no name, and a call cannot lend an
//!   array it changes through another argument ("Values and references").
//!
//! The copy costs nothing until a value is lost: LLVM keeps it apart from the loop that runs.

use crate::eight_lanes::successors;
use crate::late_checks::{Replay, operands};
use mir::{
    Argument, BlockId, Body, Local, LocalKind, Operand, Place, Projection, Rvalue, Statement,
    StatementKind, Terminator, TerminatorKind,
};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

/// A counted loop with no loop inside it.
pub(crate) struct Loop {
    /// The block each pass starts at.
    pub(crate) header: usize,
    /// Its blocks, in an order in which each comes after every block a pass runs before it.
    pub(crate) order: Vec<usize>,
}

/// Adds to `written`, a copy of `body` or one to be made, the loop that runs `held` again, where
/// it can: `before` holds the blocks that jump to the loop's header.
pub(crate) fn add_replay<'db>(
    body: &Body<'db>,
    held: &Loop,
    before: &[usize],
    written: &mut Cow<'_, Body<'db>>,
) -> Option<Replay> {
    let outside: Vec<usize> = before
        .iter()
        .copied()
        .filter(|index| !held.order.contains(index))
        .collect();
    let jumps = |&index: &usize| {
        matches!(
            body.blocks[index].terminator.kind,
            TerminatorKind::Goto(_) | TerminatorKind::Branch { .. }
        )
    };
    if !(outside.iter().all(jumps) && elements_stay(body, held)) {
        return None;
    }
    let carried = carried(body, held);
    let written = written.to_mut();
    let span = body.blocks[held.header].terminator.span;
    let header = BlockId::new(held.header);
    let end = |kind| Terminator { kind, span };

    let entry = written.push_block(end(TerminatorKind::Goto(header)));
    let saving = written.push_block(end(TerminatorKind::Goto(header)));
    for local in carried {
        let ty = body.locals[local.index()].ty;
        let saved = written.push_local(ty, LocalKind::Temporary, span);
        let set = |to: Local, from: Local| Statement {
            kind: StatementKind::Assign(to.into(), Rvalue::Use(Operand::Copy(from.into()))),
            span,
        };
        written.blocks[saving.index()]
            .statements
            .push(set(saved, local));
        written.blocks[entry.index()]
            .statements
            .push(set(local, saved));
    }
    for index in outside {
        redirect(&mut written.blocks[index].terminator.kind, |target| {
            if target == header { saving } else { target }
        });
    }

    let copies: BTreeMap<BlockId, BlockId> = held
        .order
        .iter()
        .map(|&index| {
            let copy = written.push_block(body.blocks[index].terminator.clone());
            written.blocks[copy.index()]
                .statements
                .clone_from(&body.blocks[index].statements);
            (BlockId::new(index), copy)
        })
        .collect();
    let renamed = |target: BlockId| copies.get(&target).copied().unwrap_or(target);
    for &copy in copies.values() {
        redirect(&mut written.blocks[copy.index()].terminator.kind, renamed);
    }
    let header = renamed(header);
    written.blocks[entry.index()].terminator.kind = TerminatorKind::Goto(header);
    Some(Replay { entry, header })
}

/// Sends each jump of `terminator`, of a kind a late loop holds, to where `to` says.
fn redirect(terminator: &mut TerminatorKind<'_>, to: impl Fn(BlockId) -> BlockId) {
    match terminator {
        TerminatorKind::Goto(target) | TerminatorKind::Call { target, .. } => *target = to(*target),
        TerminatorKind::Branch {
            then, otherwise, ..
        } => {
            *then = to(*then);
            *otherwise = to(*otherwise);
        }
        TerminatorKind::Switch {
            cases, otherwise, ..
        } => {
            for (_, target) in cases {
                *target = to(*target);
            }
            *otherwise = to(*otherwise);
        }
        _ => {}
    }
}

/// Whether the loop reads from no array or struct field it stores into, so a second run reads what
/// the first did.
fn elements_stay(body: &Body<'_>, held: &Loop) -> bool {
    let mut stored: Vec<&Place> = Vec::new();
    let mut read: Vec<&Place> = Vec::new();
    for &index in &held.order {
        for statement in &body.blocks[index].statements {
            if let StatementKind::Assign(place, rvalue) = &statement.kind {
                stored.push(place);
                read.extend(operands(rvalue));
            }
        }
    }
    let parts = |places: Vec<&Place>| -> Vec<(Local, Vec<Projection>)> {
        places
            .into_iter()
            .filter(|place| !place.projections.is_empty())
            .map(|place| {
                let fields = place
                    .projections
                    .iter()
                    .take_while(|step| matches!(step, Projection::Field(_)));
                (place.local, fields.cloned().collect())
            })
            .collect()
    };
    let read = parts(read);
    parts(stored).iter().all(|(local, fields)| {
        read.iter().all(|(other, others)| {
            local != other || !(fields.starts_with(others) || others.starts_with(fields))
        })
    })
}

/// The locals a pass of the loop may read before it writes them, and that the loop writes.
fn carried(body: &Body<'_>, held: &Loop) -> BTreeSet<Local> {
    let mut written: BTreeSet<Local> = BTreeSet::new();
    // What every path from the start of the pass to the start of each block has written.
    let mut before: BTreeMap<usize, BTreeSet<Local>> = BTreeMap::new();
    let mut early: BTreeSet<Local> = BTreeSet::new();
    for &index in &held.order {
        let mut so_far = before.remove(&index).unwrap_or_default();
        let mut read = |place: &Place, so_far: &BTreeSet<Local>| {
            let indices = place.projections.iter().flat_map(|step| match step {
                Projection::Index(indices) => indices.as_slice(),
                _ => &[],
            });
            let locals = indices.copied().chain([place.local]);
            early.extend(locals.filter(|local| !so_far.contains(local)));
        };
        let block = &body.blocks[index];
        for statement in &block.statements {
            if let StatementKind::Assign(place, rvalue) = &statement.kind {
                for place in operands(rvalue) {
                    read(place, &so_far);
                }
                if place.projections.is_empty() {
                    so_far.insert(place.local);
                    written.insert(place.local);
                } else {
                    read(place, &so_far);
                }
            }
        }
        match &block.terminator.kind {
            TerminatorKind::Branch { condition: on, .. }
            | TerminatorKind::Switch { value: on, .. } => {
                if let Operand::Copy(place) | Operand::Move(place) = on {
                    read(place, &so_far);
                }
            }
            TerminatorKind::Call {
                arguments,
                destination,
                ..
            } => {
                for argument in arguments {
                    if let Argument::Owned(Operand::Copy(place) | Operand::Move(place)) = argument {
                        read(place, &so_far);
                    }
                }
                so_far.insert(destination.local);
                written.insert(destination.local);
            }
            _ => {}
        }
        for target in successors(&block.terminator.kind) {
            before
                .entry(target.index())
                .and_modify(|held| held.retain(|local| so_far.contains(local)))
                .or_insert_with(|| so_far.clone());
        }
    }
    early.retain(|local| written.contains(local));
    early
}

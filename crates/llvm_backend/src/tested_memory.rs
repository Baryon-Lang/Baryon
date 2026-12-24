//! Which loops read or write an element behind a test that LLVM could only reach one iteration at
//! a time (roadmap 1.13.30).
//!
//! In `if u[i] < c: total += exp(-x[i])`, eight iterations share the exponential, but `x[i]` may
//! be read only for those whose test holds: LLVM does not know that the other elements are there.
//! The oldest processors a program runs on cannot load some of a register's elements only, so LLVM
//! writes a jump around each of the eight loads. In random order each is mispredicted half the
//! time, and the loop took three to five times as long as one iteration at a time.
//!
//! Where the index checks of `x[i]` are made before the loop, the `bounds_hoisting` crate reads it
//! before the test instead, for every iteration (roadmap 2.30). LLVM would move such a read back to
//! where it is used, so the block that makes it says that it [may do something else](reads_early).
//!
//! An element that every iteration reads anyway, as `x[i]` in `if x[i] < c: total += exp(-x[i])`,
//! needs no jump: LLVM loads all eight. A store behind the test needs one for each of the eight,
//! which stands in for the jump of the test itself, so one store costs nothing more, and two or
//! three cost more than the shared exponential gains.

use mir::{Argument, BasicBlock, Body, Local, Operand, Place, Projection, Rvalue, StatementKind};
use mir::{Statement, TerminatorKind};
use std::collections::BTreeSet;

/// Whether the `skipped` blocks of the loop of `blocks` write more than one element, or read one
/// that not every iteration of the loop reads.
///
/// Cost: a look at each statement of the loop, and at the loop's statements again for each index.
pub(crate) fn reached_by_some(
    body: &Body<'_>,
    blocks: &BTreeSet<usize>,
    skipped: &BTreeSet<usize>,
) -> bool {
    let mut always = Vec::new();
    for &block in blocks.difference(skipped) {
        for statement in &body.blocks[block].statements {
            always.extend(reads(statement).unwrap_or_default());
        }
        always.extend(passed(&body.blocks[block].terminator.kind).unwrap_or_default());
    }
    let always: Vec<Place> = (always.into_iter())
        .map(|place| counted(body, blocks, place))
        .collect();
    let some = |places: Option<Vec<&Place>>| {
        places.is_none_or(|places| {
            (places.into_iter()).any(|place| !always.contains(&counted(body, blocks, place)))
        })
    };
    let mut stores = 0;
    for &block in skipped {
        let block = &body.blocks[block];
        for statement in &block.statements {
            stores += usize::from(
                matches!(&statement.kind, StatementKind::Assign(place, _) if is_element(place)),
            );
            if some(reads(statement)) {
                return true;
            }
        }
        if let TerminatorKind::Call { destination, .. } = &block.terminator.kind {
            stores += usize::from(is_element(destination));
        }
        if some(passed(&block.terminator.kind)) {
            return true;
        }
    }
    stores > 1
}

/// Whether `block` ends in a test, and right before it reads an element that the test is not of:
/// one the `bounds_hoisting` crate reads there for the block behind the test.
///
/// LLVM moves an instruction used in one later block into that block, unless another between them
/// may touch memory, so a loop whose iterations share calls behind a test has a call of
/// `llvm.sideeffect` written after the read. It becomes no instruction in the program, and LLVM
/// still computes eight iterations at once around it.
pub(crate) fn reads_early(block: &BasicBlock<'_>) -> bool {
    let TerminatorKind::Branch { condition, .. } = &block.terminator.kind else {
        return false;
    };
    matches!(
        block.statements.last().map(|statement| &statement.kind),
        Some(StatementKind::Assign(place, Rvalue::Use(value)))
            if element(value).is_some()
                && !matches!(condition, Operand::Copy(tested) if tested == place)
    )
}

/// Whether `place` is an element of an array or a list, or in one.
fn is_element(place: &Place) -> bool {
    let steps = &place.projections;
    steps
        .iter()
        .any(|step| !matches!(step, Projection::Field(_)))
}

/// The elements `statement` reads, or `None` when it does more with memory than read them.
fn reads<'a>(statement: &'a Statement<'_>) -> Option<Vec<&'a Place>> {
    let StatementKind::Assign(_, value) = &statement.kind else {
        return None;
    };
    let operands = match value {
        Rvalue::Use(operand) | Rvalue::Unary(_, operand) | Rvalue::Convert(operand, _) => {
            vec![operand]
        }
        Rvalue::Binary(_, left, right) | Rvalue::CheckedBinary(_, left, right) => {
            vec![left, right]
        }
        Rvalue::Length(..) | Rvalue::Stride(..) => Vec::new(),
        _ => return None,
    };
    Some(operands.into_iter().filter_map(element).collect())
}

/// The elements `terminator` reads, or `None` when it passes memory to a call.
fn passed<'a>(terminator: &'a TerminatorKind<'_>) -> Option<Vec<&'a Place>> {
    match terminator {
        TerminatorKind::Call { arguments, .. } => {
            let mut found = Vec::new();
            for argument in arguments {
                match argument {
                    Argument::Owned(operand) => found.extend(element(operand)),
                    Argument::Borrow(place) if !is_element(place) => {}
                    _ => return None,
                }
            }
            Some(found)
        }
        TerminatorKind::Branch { condition, .. } => Some(element(condition).into_iter().collect()),
        TerminatorKind::Switch { value, .. } => Some(element(value).into_iter().collect()),
        _ => Some(Vec::new()),
    }
}

/// The element `operand` reads, if it reads one.
fn element<'a>(operand: &'a Operand<'_>) -> Option<&'a Place> {
    match operand {
        Operand::Copy(place) | Operand::Move(place) => is_element(place).then_some(place),
        Operand::Constant(_) => None,
    }
}

/// `place` with each index replaced by the local it is a copy of. Lowering copies the counter of a
/// loop into a local of its own for each `a[i]`, so two reads of one element name two locals.
fn counted(body: &Body<'_>, blocks: &BTreeSet<usize>, place: &Place) -> Place {
    let mut place = place.clone();
    for step in &mut place.projections {
        if let Projection::Index(indices) = step {
            for index in indices {
                *index = origin(body, blocks, *index);
            }
        }
    }
    place
}

/// The local that `local` is a copy of all through the loop of `blocks`, or `local` itself.
fn origin(body: &Body<'_>, blocks: &BTreeSet<usize>, mut local: Local) -> Local {
    // Each step goes to another local, and a loop that copies in a circle has fewer than these.
    for _ in 0..body.locals.len() {
        let mut values = (blocks.iter())
            .flat_map(|&block| &body.blocks[block].statements)
            .filter_map(|statement| match &statement.kind {
                StatementKind::Assign(place, value) if place.local == local => Some(value),
                _ => None,
            });
        match (values.next(), values.next()) {
            (Some(Rvalue::Use(Operand::Copy(from))), None) if from.projections.is_empty() => {
                local = from.local;
            }
            _ => break,
        }
    }
    local
}

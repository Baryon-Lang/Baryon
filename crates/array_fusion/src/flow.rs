//! What the `handed_on` module asks about a body many times, noted once: the ways between its
//! blocks, and for each local the blocks that name it, where it is dropped and what shares it.
//!
//! A body is then read once, not once for each array: a function that copies an array on each of
//! a thousand branches builds as fast as it did without the step (roadmap 2.81).

use crate::touches::{Touch, fills, holds, shares, uses_at_end, walk, ways_on};
use mir::{
    Argument, Body, Callee, Operand, Place, Projection, Rvalue, StatementKind, TerminatorKind,
};
use std::collections::BTreeSet;
use types::{Type, TypeKind};

/// What a body does with each of its locals, and the ways from block to block.
///
/// It stays right while copies become moves: a move names the same places in the same block.
pub(crate) struct Flow {
    /// The blocks that each block goes to.
    pub(crate) next: Vec<Vec<usize>>,
    /// The blocks that go to each block.
    before: Vec<Vec<usize>>,
    /// The blocks that name each local, in order.
    named: Vec<Vec<usize>>,
    /// The places of each local that a statement drops.
    dropped: Vec<Vec<Place>>,
    /// The places of each local whose arrays another name may reach.
    shared: Vec<Vec<Place>>,
}

impl Flow {
    /// What `body` does, in one pass over it.
    pub(crate) fn of<'db>(db: &'db dyn salsa::Database, body: &Body<'db>) -> Self {
        let next: Vec<Vec<usize>> = body
            .blocks
            .iter()
            .map(|block| ways_on(&block.terminator.kind))
            .collect();
        let mut before = vec![Vec::new(); next.len()];
        for (block, targets) in next.iter().enumerate() {
            for &target in targets {
                before[target].push(block);
            }
        }
        let mut named: Vec<Vec<usize>> = vec![Vec::new(); body.locals.len()];
        let mut dropped = vec![Vec::new(); body.locals.len()];
        for (position, block) in body.blocks.iter().enumerate() {
            let mut locals = block.terminator.kind.locals();
            for statement in &block.statements {
                locals.extend(statement.kind.locals());
                if let StatementKind::Drop(gone) = &statement.kind {
                    dropped[gone.local.index()].push(gone.clone());
                }
            }
            for local in locals {
                let blocks = &mut named[local.index()];
                if blocks.last() != Some(&position) {
                    blocks.push(position);
                }
            }
        }
        let mut by_local = vec![Vec::new(); body.locals.len()];
        for place in shared(db, body) {
            by_local[place.local.index()].push(place);
        }
        Self {
            next,
            before,
            named,
            dropped,
            shared: by_local,
        }
    }

    /// Whether the body drops the array at `place`, and no other name may reach it.
    pub(crate) fn is_dropped_alone(&self, place: &Place) -> bool {
        let local = place.local.index();
        self.dropped[local].iter().any(|gone| holds(gone, place))
            && !self.shared[local]
                .iter()
                .any(|shared| shares(shared, place))
    }

    /// The blocks that name the array at `place` or go to one of `live`, in order: no other
    /// block can hold its last read.
    pub(crate) fn around(&self, place: &Place, live: &BTreeSet<usize>) -> BTreeSet<usize> {
        let mut around: BTreeSet<usize> = self.named[place.local.index()].iter().copied().collect();
        around.extend(live.iter().flat_map(|&block| &self.before[block]));
        around
    }

    /// The blocks at whose start the array at `place` is still to be read: on some path from
    /// there it is used before it is dropped or replaced.
    ///
    /// Cost: one look at each block that names the array, and a step for each block it lives
    /// through.
    pub(crate) fn live(&self, body: &Body<'_>, place: &Place) -> BTreeSet<usize> {
        let named = &self.named[place.local.index()];
        let mut live = BTreeSet::new();
        let mut open = Vec::new();
        for &block in named {
            let from = &body.blocks[block];
            let used = match walk(from, 0, place) {
                Touch::Use => true,
                Touch::End => false,
                Touch::None => uses_at_end(&from.terminator.kind, place),
            };
            if used {
                live.insert(block);
                open.push(block);
            }
        }
        while let Some(block) = open.pop() {
            for &from in &self.before[block] {
                let passes = named.binary_search(&from).is_err()
                    || (matches!(walk(&body.blocks[from], 0, place), Touch::None)
                        && !fills(&body.blocks[from].terminator.kind, block, place));
                if passes && live.insert(from) {
                    open.push(from);
                }
            }
        }
        live
    }
}

/// The places of `body` whose arrays another name may reach: the lent locals, each place that a
/// statement or a call copies a handle of, as it does to lend an array to a conditional or to hold
/// a view of one in a `T | None`, and each that a built-in call reads to give a text that lies in
/// it, as an element of a column of text does.
fn shared<'db>(db: &'db dyn salsa::Database, body: &Body<'db>) -> Vec<Place> {
    let mut shared: Vec<Place> = body.lent.iter().copied().map(Place::from).collect();
    for block in &body.blocks {
        for statement in &block.statements {
            match &statement.kind {
                StatementKind::Assign(_, Rvalue::Use(operand)) => {
                    shared.extend(handle(operand));
                }
                StatementKind::Assign(
                    _,
                    Rvalue::Aggregate(_, operands) | Rvalue::Reshaped(_, operands),
                ) => shared.extend(operands.iter().filter_map(handle)),
                _ => {}
            }
        }
        let TerminatorKind::Call {
            callee,
            arguments,
            destination,
            ..
        } = &block.terminator.kind
        else {
            continue;
        };
        let lends = matches!(callee, Callee::Builtin(_))
            && body
                .locals
                .get(destination.local.index())
                .is_none_or(|declaration| !is_own(db, declaration.ty));
        shared.extend(arguments.iter().filter_map(|argument| match argument {
            Argument::Owned(operand) => handle(operand),
            Argument::Borrow(place) if lends => Some(place.clone()),
            _ => None,
        }));
    }
    shared
}

/// The place that `operand` copies a handle of, unless it is an element, which is a value.
fn handle(operand: &Operand<'_>) -> Option<Place> {
    let is_element = |place: &Place| {
        let mut projections = place.projections.iter();
        projections.any(|projection| matches!(projection, Projection::Index(_)))
    };
    match operand {
        Operand::Copy(place) if !is_element(place) => Some(place.clone()),
        _ => None,
    }
}

/// Whether a `ty` that a built-in call gives holds nothing of the call's arguments: a number, an
/// array or a tuple of them.
fn is_own<'db>(db: &'db dyn salsa::Database, ty: Type<'db>) -> bool {
    match ty.kind(db) {
        TypeKind::Primitive(_) | TypeKind::None | TypeKind::Array { .. } => true,
        TypeKind::Tuple(items) => items.iter().all(|&item| is_own(db, item)),
        _ => false,
    }
}

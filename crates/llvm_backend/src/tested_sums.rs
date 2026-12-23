//! Sums that a loop adds to only behind a test, `if r < cutoff: total += exp(-r)`, written so that
//! LLVM can compute eight of the loop's iterations at once (roadmap 1.13.30).
//!
//! LLVM adds the floats of eight iterations in index order, one after the other, but only where
//! every iteration adds: it does not see a sum in one that some iterations leave alone. So such an
//! iteration adds -0.0 instead, the one float that leaves every other as it is, 0.0 and -0.0
//! included:
//!
//! ```text
//! for r in radii:                  for r in radii:
//!     if r < cutoff:                   term = -0.0
//!         total += exp(-r)             if r < cutoff:
//!                                          term = exp(-r)
//!                                      total += term
//! ```
//!
//! Only the loops whose tested calls [`Lanes`] shares between eight iterations are changed, and
//! in them only a sum that nothing else in the loop reads or writes. LLVM turns a cheap test into
//! the same form by itself.

use crate::eight_lanes::{Lanes, Loop};
use crate::ty::Types;
use mir::{
    BinaryOperator, Body, Constant, Local, LocalKind, Operand, Place, Rvalue, Statement,
    StatementKind,
};
use std::collections::{BTreeMap, BTreeSet};
use types::{Float, Mode, Primitive, TypeKind};

/// `body` with the additions its tested calls feed moved past their tests, or `None` when there
/// is none to move. `in_memory` holds the locals something may read through their address, which
/// are left alone.
///
/// Cost: a look at each call, and for a loop with a tested call a look at each of its blocks.
pub(crate) fn moved<'db>(
    types: Types<'_, 'db>,
    body: &Body<'db>,
    in_memory: &BTreeSet<usize>,
) -> Option<Body<'db>> {
    let lanes = Lanes::new(types, body);
    let mut changed: Option<Body<'db>> = None;
    for held in lanes.loops.iter().filter(|held| held.shares_tested()) {
        for (block, index, sum) in additions(types.db, body, held) {
            let kind = &body.locals[sum.index()].kind;
            let lent = matches!(
                kind,
                LocalKind::Parameter {
                    mode: Mode::InOut,
                    ..
                }
            );
            if lent || in_memory.contains(&sum.index()) {
                continue;
            }
            move_past(
                changed.get_or_insert_with(|| body.clone()),
                held,
                block,
                index,
                sum,
            );
        }
    }
    changed
}

/// Each `sum = sum + term` of an `f64` that some iterations of `held` skip and whose `sum`
/// nothing else in the loop names: its block, its place in the block, and `sum`.
fn additions<'db>(
    database: &'db dyn database::Db,
    body: &Body<'db>,
    held: &Loop,
) -> Vec<(usize, usize, Local)> {
    let mut named: BTreeMap<Local, usize> = BTreeMap::new();
    let mut found = Vec::new();
    for &block in &held.blocks {
        let statements = &body.blocks[block].statements;
        for (index, statement) in statements.iter().enumerate() {
            for local in statement.kind.locals() {
                *named.entry(local).or_default() += 1;
            }
            if held.skipped.contains(&block)
                && let StatementKind::Assign(place, Rvalue::Binary(BinaryOperator::Add, left, _)) =
                    &statement.kind
                && place.projections.is_empty()
                && matches!(left, Operand::Copy(from) | Operand::Move(from) if from == place)
                && matches!(
                    body.locals[place.local.index()].ty.kind(database),
                    TypeKind::Primitive(Primitive::Float(Float::F64))
                )
            {
                found.push((block, index, place.local));
            }
        }
        for local in body.blocks[block].terminator.kind.locals() {
            *named.entry(local).or_default() += 1;
        }
    }
    // The addition itself names its sum twice.
    found.retain(|(_, _, sum)| named.get(sum) == Some(&2));
    found
}

/// Makes statement `index` of `block`, `sum = sum + term`, store its term only, and the end of
/// every iteration of `held` add it: -0.0, set at the start, where the statement did not run.
fn move_past(body: &mut Body<'_>, held: &Loop, block: usize, index: usize, sum: Local) {
    let statement = &mut body.blocks[block].statements[index];
    let span = statement.span;
    let StatementKind::Assign(place, Rvalue::Binary(_, _, term)) = &mut statement.kind else {
        return;
    };
    let zero = Operand::Constant(Constant::float(body.locals[sum.index()].ty, -0.0));
    let term = std::mem::replace(term, zero.clone());
    let kept = Local::new(body.locals.len());
    *place = kept.into();
    statement.kind = StatementKind::Assign(kept.into(), Rvalue::Use(term));
    body.push_local(body.locals[sum.index()].ty, LocalKind::Temporary, span);
    let assign = |place: Local, value| Statement {
        kind: StatementKind::Assign(place.into(), value),
        span,
    };
    let start = &mut body.blocks[held.header.index()].statements;
    start.insert(0, assign(kept, Rvalue::Use(zero)));
    let copy = |local: Local| Operand::Copy(Place::from(local));
    let add = Rvalue::Binary(BinaryOperator::Add, copy(sum), copy(kept));
    body.blocks[held.last].statements.push(assign(sum, add));
}

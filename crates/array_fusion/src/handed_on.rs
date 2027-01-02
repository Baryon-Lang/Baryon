//! Hands an array on instead of copying it, and frees it once nothing reads it again.
//!
//! `df = df.fillna(0.0)` copies each column that it leaves alone, since the frame may be read
//! later. When nothing reads the old frame again, the column itself can go into the new one. And
//! `df = df[mask]` needs both frames at once only if the old one waits for the end of the
//! statement: each column can be freed as soon as its chosen rows are written, so a table is
//! never in memory twice (roadmap 3.13.48).
//!
//! Both need the same proof, that on every path from here the array is dropped or replaced before
//! anything reads it. Only an array with one owner counts: a variable, a computed value or an
//! `Owned` parameter, or a part of a tuple of one, which is how a frame and a column of text or
//! with missing values are stored. Never a [lent](mir::Body::lent) local, nor one that a caller
//! keeps.
//!
//! No program can see the difference. Arrays have no destructor, and the drops written at the
//! end of the scope stay: drop elaboration, which runs next, removes those of what is gone.

use crate::copies;
use crate::flow::Flow;
use crate::touches::{Touch, fills, touch, uses_at_end, walk};
use mir::{
    Argument, BasicBlock, Body, Builtin, Callee, Elementwise, LocalKind, Operand, Place,
    Projection, Rvalue, Statement, StatementKind, TerminatorKind,
};
use std::collections::{BTreeSet, HashMap, HashSet};
use types::{Mode, Type, TypeKind};

/// Turns each copy of an array of `body` that is not read again into a move of it.
///
/// Cost: one pass over the body, and for each array copied one look at the blocks that name it.
pub(crate) fn move_copies<'db>(db: &'db dyn salsa::Database, body: &mut Body<'db>) {
    let mut arrays = Arrays {
        flow: Flow::of(db, body),
        live: HashMap::new(),
    };
    for block in 0..body.blocks.len() {
        for index in 0..body.blocks[block].statements.len() {
            let Some(array) = copied(&body.blocks[block].statements[index].kind) else {
                continue;
            };
            if !is_read_by_call(&body.blocks[block], index)
                && is_owned_array(db, body, &arrays.flow, array)
                && arrays.is_done_with(body, array, (block, index + 1))
            {
                let moved = Rvalue::Use(Operand::Move(array.clone()));
                if let StatementKind::Assign(_, value) =
                    &mut body.blocks[block].statements[index].kind
                {
                    *value = moved;
                }
            }
        }
        move_called_copy(db, body, &mut arrays, block);
    }
}

/// Whether statement `index` of `block` writes an expression that the call after it takes the sum,
/// the smallest or the largest element of. Array expansion finds the two by their standing next to
/// each other and never stores the expression, so a copy there costs nothing and has to stay one.
fn is_read_by_call(block: &BasicBlock<'_>, index: usize) -> bool {
    index + 1 == block.statements.len()
        && matches!(
            block.terminator.kind,
            TerminatorKind::Call {
                callee: Callee::Builtin(
                    Builtin::Sum | Builtin::SumAlong | Builtin::Min | Builtin::Max
                ),
                ..
            }
        )
}

/// The array that `statement` makes a copy of in a local of its own.
fn copied<'a>(statement: &'a StatementKind<'_>) -> Option<&'a Place> {
    let StatementKind::Assign(into, Rvalue::Elementwise(tree)) = statement else {
        return None;
    };
    match &**tree {
        Elementwise::Leaf(Operand::Copy(array)) if into.projections.is_empty() => Some(array),
        _ => None,
    }
}

/// Moves the array that the call at the end of `block` copies, when it is not read again: an
/// array of two or more dimensions is copied by a call.
fn move_called_copy<'db>(
    db: &'db dyn salsa::Database,
    body: &mut Body<'db>,
    arrays: &mut Arrays,
    block: usize,
) {
    let Some(copy) = copies::copy_at(body, block) else {
        return;
    };
    if !is_owned_array(db, body, &arrays.flow, &copy.array)
        || !arrays.is_done_with(body, &copy.array, (copy.next.index(), 0))
    {
        return;
    }
    let from = &mut body.blocks[block];
    let moved = Rvalue::Use(Operand::Move(copy.array));
    from.statements.push(Statement {
        kind: StatementKind::Assign(copy.into.into(), moved),
        span: from.terminator.span,
    });
    from.terminator.kind = TerminatorKind::Goto(copy.next);
}

/// Frees each part of a tuple, such as a column of a frame, once nothing reads it again, where
/// the scope or the statement would only end later.
///
/// A drop in a built body frees the value only if it is still there, so it may stand wherever
/// nothing can read the array any more: after the last statement that does, or after the call that
/// follows it at once, and at the start of each block that is entered with the array there and
/// doesn't read it.
///
/// Cost: one pass over the body, and for each part a walk back over the blocks it lives through.
pub(crate) fn free_early<'db>(db: &'db dyn salsa::Database, body: &mut Body<'db>) {
    let flow = Flow::of(db, body);
    let mut drops: Vec<(usize, usize, Place)> = Vec::new();
    for place in parts_read(body) {
        if is_owned_array(db, body, &flow, &place) {
            let found = last_uses(body, &flow, &place);
            drops.extend(
                found
                    .into_iter()
                    .map(|(block, at)| (block, at, place.clone())),
            );
        }
    }
    // From the end of each block, so that the positions before stay right, and with the parts that go
    // to one position in order.
    drops.reverse();
    drops.sort_by_key(|&(block, at, _)| (block, std::cmp::Reverse(at)));
    for (block, at, place) in drops {
        let block = &mut body.blocks[block];
        let near = block.statements.get(at.saturating_sub(1));
        let span = near.map_or(block.terminator.span, |statement| statement.span);
        let kind = StatementKind::Drop(place);
        block.statements.insert(at, Statement { kind, span });
    }
}

/// The parts of tuples that `body` lends to a call, a parallel loop or a whole-array expression
/// or reads an element of, each once.
fn parts_read(body: &Body<'_>) -> Vec<Place> {
    let mut parts = Vec::new();
    let mut noted = HashSet::new();
    let mut add = |place: &Place| {
        let fields = place
            .projections
            .iter()
            .take_while(|projection| matches!(projection, Projection::Field(_)))
            .count();
        let part = Place {
            local: place.local,
            projections: place.projections[..fields].to_vec(),
        };
        if fields > 0 && noted.insert(part.clone()) {
            parts.push(part);
        }
    };
    for block in &body.blocks {
        for statement in &block.statements {
            match &statement.kind {
                StatementKind::Assign(_, Rvalue::Use(Operand::Copy(read))) => add(read),
                StatementKind::Assign(_, Rvalue::Elementwise(tree)) => leaves(tree, &mut add),
                _ => {}
            }
        }
        if let TerminatorKind::Call { arguments, .. }
        | TerminatorKind::ParallelFor { arguments, .. } = &block.terminator.kind
        {
            for argument in arguments {
                if let Argument::Borrow(place) = argument {
                    add(place);
                }
            }
        }
    }
    parts
}

/// Gives each place that a leaf of the whole-array expression `tree` reads to `add`.
fn leaves(tree: &Elementwise<'_>, add: &mut dyn FnMut(&Place)) {
    match tree {
        Elementwise::Leaf(Operand::Copy(read)) => add(read),
        Elementwise::Leaf(_) => {}
        Elementwise::Unary(_, operand) | Elementwise::Fused(operand, _) => leaves(operand, add),
        Elementwise::Binary(_, left, right) => {
            leaves(left, add);
            leaves(right, add);
        }
        Elementwise::Call(call) => {
            for argument in &call.arguments {
                leaves(argument, add);
            }
        }
    }
}

/// Where the array at `place` can be freed: each block and the position in it before which a
/// drop goes.
fn last_uses(body: &Body<'_>, flow: &Flow, place: &Place) -> BTreeSet<(usize, usize)> {
    let live = flow.live(body, place);
    let mut found = BTreeSet::new();
    for block in flow.around(place, &live) {
        let from = &body.blocks[block];
        let uses = uses_at_end(&from.terminator.kind, place);
        let last = from
            .statements
            .iter()
            .rposition(|statement| !matches!(touch(&statement.kind, place), Touch::None));
        let goes_on = flow.next[block].iter().any(|next| live.contains(next));
        if uses || goes_on {
            let gone = flow.next[block].iter().filter(|next| !live.contains(next));
            found.extend(gone.map(|&next| (next, 0)));
        } else if let Some(last) = last
            && matches!(touch(&from.statements[last].kind, place), Touch::Use)
        {
            if is_read_by_call(from, last) {
                found.extend(flow.next[block].iter().map(|&next| (next, 0)));
            } else {
                found.insert((block, last + 1));
            }
        }
    }
    // A drop that the block makes next anyway is not written twice.
    found.retain(|&(block, at)| {
        let mut rest = body.blocks[block].statements.iter().skip(at);
        let next = rest.find(|statement| {
            !matches!(statement.kind, StatementKind::Drop(_))
                || !matches!(touch(&statement.kind, place), Touch::None)
        });
        !next.is_some_and(|next| matches!(touch(&next.kind, place), Touch::End))
    });
    found
}

/// Whether `place` is an array that `body` owns under this name alone: a local that no caller
/// keeps and no other name shares, or a part of a tuple that is one, and that the body drops. A
/// temporary that is never dropped may hold a handle of what another place owns, as the pair of a
/// loop over `enumerate(arrays)` does.
fn is_owned_array<'db>(
    db: &'db dyn salsa::Database,
    body: &Body<'db>,
    flow: &Flow,
    place: &Place,
) -> bool {
    let Some(declaration) = body.locals.get(place.local.index()) else {
        return false;
    };
    let kept = match declaration.kind {
        LocalKind::Parameter { mode, .. } => mode != Mode::Owned,
        LocalKind::Return => true,
        LocalKind::Variable { .. } | LocalKind::Temporary => false,
    };
    if kept || !flow.is_dropped_alone(place) {
        return false;
    }
    part(db, declaration.ty, &place.projections)
        .is_some_and(|ty| matches!(ty.kind(db), TypeKind::Array { .. }))
}

/// The type of the part of a `ty` that `projections` lead to, through tuples alone.
fn part<'db>(
    db: &'db dyn salsa::Database,
    ty: Type<'db>,
    projections: &[Projection],
) -> Option<Type<'db>> {
    projections
        .iter()
        .try_fold(ty, |ty, projection| match (ty.kind(db), projection) {
            (TypeKind::Tuple(items), Projection::Field(position)) => {
                items.get(usize::try_from(*position).ok()?).copied()
            }
            _ => None,
        })
}

/// The arrays of a body, with what was found out about those asked for before.
struct Arrays {
    /// What the body does.
    flow: Flow,
    /// The blocks at whose start each place is still to be read ([`Flow::live`]).
    live: HashMap<Place, BTreeSet<usize>>,
}

impl Arrays {
    /// Whether every path from statement `start.1` of block `start.0` drops or replaces the array
    /// at `place`, or leaves the function, before anything uses it.
    fn is_done_with(&mut self, body: &Body<'_>, place: &Place, start: (usize, usize)) -> bool {
        let (block, first) = start;
        let from = &body.blocks[block];
        match walk(from, first, place) {
            Touch::Use => false,
            Touch::End => true,
            Touch::None => {
                if uses_at_end(&from.terminator.kind, place) {
                    return false;
                }
                let flow = &self.flow;
                let live =
                    (self.live.entry(place.clone())).or_insert_with(|| flow.live(body, place));
                flow.next[block]
                    .iter()
                    .all(|&next| !live.contains(&next) || fills(&from.terminator.kind, next, place))
            }
        }
    }
}

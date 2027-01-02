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
use crate::touches::{Touch, fills, holds, shares, touch, uses_at_end, walk, ways_on};
use mir::{
    Argument, BasicBlock, Body, Builtin, Callee, Elementwise, LocalKind, Operand, Place,
    Projection, Rvalue, Statement, StatementKind, TerminatorKind,
};
use std::collections::BTreeSet;
use types::{Mode, Type, TypeKind};

/// Turns each copy of an array of `body` that is not read again into a move of it.
///
/// Cost: one pass over the body, and for each copy a walk over the statements after it up to the
/// next one that reads, drops or replaces the array.
pub(crate) fn move_copies<'db>(db: &'db dyn salsa::Database, body: &mut Body<'db>) {
    let shared = shared(db, body);
    let flow = Flow::of(body);
    for block in 0..body.blocks.len() {
        for index in 0..body.blocks[block].statements.len() {
            let Some(array) = copied(&body.blocks[block].statements[index].kind) else {
                continue;
            };
            if !is_read_by_call(&body.blocks[block], index)
                && is_owned_array(db, body, &shared, array)
                && is_done_with(body, &flow, array, (block, index + 1))
            {
                let moved = Rvalue::Use(Operand::Move(array.clone()));
                if let StatementKind::Assign(_, value) =
                    &mut body.blocks[block].statements[index].kind
                {
                    *value = moved;
                }
            }
        }
        move_called_copy(db, body, (&shared, &flow), block);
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
    (shared, flow): (&[Place], &Flow),
    block: usize,
) {
    let Some(copy) = copies::copy_at(body, block) else {
        return;
    };
    if !is_owned_array(db, body, shared, &copy.array)
        || !is_done_with(body, flow, &copy.array, (copy.next.index(), 0))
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
    let shared = shared(db, body);
    let mut drops: Vec<(usize, usize, Place)> = Vec::new();
    let flow = Flow::of(body);
    for place in parts_read(body) {
        if is_owned_array(db, body, &shared, &place) {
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
        if fields > 0 && !parts.contains(&part) {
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
    for (block, from) in body.blocks.iter().enumerate() {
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

/// The ways from block to block of a body.
pub(crate) struct Flow {
    /// The blocks that each block goes to.
    next: Vec<Vec<usize>>,
    /// The blocks that go to each block.
    before: Vec<Vec<usize>>,
}

impl Flow {
    /// The ways through `body`.
    fn of(body: &Body<'_>) -> Self {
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
        Self { next, before }
    }

    /// The blocks at whose start the array at `place` is still to be read: on some path from
    /// there it is used before it is dropped or replaced.
    fn live(&self, body: &Body<'_>, place: &Place) -> BTreeSet<usize> {
        let mut live = BTreeSet::new();
        let mut open = Vec::new();
        for (block, from) in body.blocks.iter().enumerate() {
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
                let passes = matches!(walk(&body.blocks[from], 0, place), Touch::None)
                    && !fills(&body.blocks[from].terminator.kind, block, place);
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

/// Whether `place` is an array that `body` owns under this name alone: a local that no caller
/// keeps and no other name shares, or a part of a tuple that is one, and that the body drops. A
/// temporary that is never dropped may hold a handle of what another place owns, as the pair of a
/// loop over `enumerate(arrays)` does.
fn is_owned_array<'db>(
    db: &'db dyn salsa::Database,
    body: &Body<'db>,
    shared: &[Place],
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
    let mut statements = body.blocks.iter().flat_map(|block| &block.statements);
    if kept
        || shared.iter().any(|shared| shares(shared, place))
        || !statements.any(
            |statement| matches!(&statement.kind, StatementKind::Drop(gone) if holds(gone, place)),
        )
    {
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

/// Whether every path from statement `start.1` of block `start.0` drops or replaces the array at
/// `place`, or leaves the function, before anything uses it.
fn is_done_with(body: &Body<'_>, flow: &Flow, place: &Place, start: (usize, usize)) -> bool {
    let (block, first) = start;
    let from = &body.blocks[block];
    match walk(from, first, place) {
        Touch::Use => false,
        Touch::End => true,
        Touch::None => {
            if uses_at_end(&from.terminator.kind, place) {
                return false;
            }
            let live = flow.live(body, place);
            flow.next[block]
                .iter()
                .all(|&next| !live.contains(&next) || fills(&from.terminator.kind, next, place))
        }
    }
}

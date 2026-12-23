//! Finds the loops whose conversions may report a lost value after the loop, as
//! [`late_checks`](crate::late_checks) describes (roadmap 2.14).

use crate::eight_lanes::mathematics;
use crate::flow::{loop_blocks, successors};
use crate::ty::{Number, Types};
use mir::{
    Argument, BinaryOperator, BlockId, Body, ConstantValue, Local, Operand, Place, Projection,
    Rvalue, Statement, StatementKind, TerminatorKind,
};
use source::Span;
use std::collections::{BTreeMap, BTreeSet};
use types::{Type, TypeKind};

/// The fewest conversions worth a late check, those of every pass together, where the source says
/// how many passes there are. LLVM writes so short a loop out pass by pass and then converts values
/// that lie side by side at once; with fewer of them a second loop is not worth its size.
const FEWEST_CONVERSIONS: usize = 8;

/// A counted loop with no loop inside it.
pub(crate) struct Loop {
    /// The block each pass starts at.
    pub(crate) header: usize,
    /// Its blocks, in an order in which each comes after every block a pass runs before it.
    pub(crate) order: Vec<usize>,
}

/// The type converted to, when `statement` converts a number in a way that can lose its value.
pub(crate) fn checked<'db>(
    types: Types<'_, 'db>,
    body: &Body<'db>,
    statement: &Statement<'db>,
) -> Option<Type<'db>> {
    let StatementKind::Assign(_, Rvalue::Convert(operand, to)) = &statement.kind else {
        return None;
    };
    let from = match operand {
        Operand::Copy(place) | Operand::Move(place) => place_type(types, body, place),
        Operand::Constant(constant) => Some(constant.ty),
    };
    let Number::Integer { bits, signed } = types.number(*to)? else {
        return None;
    };
    // Any other place is taken for one whose value may be lost. At worst its note is never made.
    let widens = match from.and_then(|from| types.number(from)) {
        Some(Number::Bool) => true,
        Some(Number::Integer {
            bits: from_bits,
            signed: from_signed,
        }) => widens((from_bits, from_signed), (bits, signed)),
        Some(Number::Float(_)) | None => false,
    };
    (!widens).then_some(*to)
}

/// The type of `place`, where each step to it is a field or an index.
pub(crate) fn place_type<'db>(
    types: Types<'_, 'db>,
    body: &Body<'db>,
    place: &Place,
) -> Option<Type<'db>> {
    let mut ty = body.locals[place.local.index()].ty;
    for step in &place.projections {
        ty = match (step, ty.kind(types.db)) {
            (Projection::Field(position), _) => types.field(ty, *position).ok()?,
            (
                Projection::Index(_),
                &(TypeKind::Array { element, .. }
                | TypeKind::Fixed { element, .. }
                | TypeKind::List(element)),
            ) => element,
            _ => return None,
        };
    }
    Some(ty)
}

/// Whether every value of an integer type, its width in bits and whether it is signed, is a value
/// of another.
pub(crate) fn widens(from: (u32, bool), to: (u32, bool)) -> bool {
    (from.1 == to.1 && to.0 >= from.0) || (!from.1 && to.1 && to.0 > from.0)
}

/// Where the source writes a checked conversion, and the type it converts to.
pub(crate) type Conversion<'db> = (Span, Type<'db>);

/// The loop whose header is block `header`, if it is one that the module's documentation allows,
/// and its checked conversions, one or more, in the order a pass runs them.
pub(crate) fn late_loop<'db>(
    types: Types<'_, 'db>,
    body: &Body<'db>,
    header: usize,
    predecessors: &[Vec<usize>],
) -> Option<(Loop, Vec<Conversion<'db>>)> {
    let block = &body.blocks[header];
    let [test] = block.statements.as_slice() else {
        return None;
    };
    let StatementKind::Assign(
        condition,
        Rvalue::Binary(BinaryOperator::Less, Operand::Copy(counter), stop),
    ) = &test.kind
    else {
        return None;
    };
    let TerminatorKind::Branch {
        condition: Operand::Copy(tested),
        then,
        otherwise,
    } = &block.terminator.kind
    else {
        return None;
    };
    let mut back = predecessors[header]
        .iter()
        .filter_map(|&from| Some((from, loop_blocks(predecessors, from, header)?)));
    let (Some((latch, blocks)), None) = (back.next(), back.next()) else {
        return None;
    };
    let stops = match stop {
        Operand::Copy(place) => {
            place.projections.is_empty() && assignments(body, &blocks, place.local) == 0
        }
        Operand::Move(_) => false,
        Operand::Constant(_) => true,
    };
    let counts = tested == condition
        && counter.projections.is_empty()
        && adds_one(body, latch, counter)
        && assignments(body, &blocks, counter.local) == 1
        && blocks.contains(&then.index())
        && !blocks.contains(&otherwise.index());
    if !(counts && stops && silent(types, body, &blocks, header)) {
        return None;
    }
    let order = running_order(body, &blocks, header)?;
    let conversions: Vec<Conversion<'db>> = order
        .iter()
        .flat_map(|&index| &body.blocks[index].statements)
        .filter_map(|held| checked(types, body, held).map(|to| (held.span, to)))
        .collect();
    let passes = written_stop(body, stop).map(|stop| usize::try_from(stop).unwrap_or(0));
    if passes.is_some_and(|passes| passes.saturating_mul(conversions.len()) < FEWEST_CONVERSIONS) {
        return None;
    }
    let late = !conversions.is_empty()
        && addresses_are_known(body, &blocks)
        && branches_are_known(types, body, &blocks);
    late.then_some((Loop { header, order }, conversions))
}

/// The integer `stop` is where the source writes it: a constant, or a local that is only ever set
/// to one.
fn written_stop(body: &Body<'_>, stop: &Operand<'_>) -> Option<i128> {
    let integer = |operand: &Operand<'_>| match operand {
        Operand::Constant(constant) => match constant.value {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        _ => None,
    };
    let Operand::Copy(place) = stop else {
        return integer(stop);
    };
    let mut values = body
        .blocks
        .iter()
        .flat_map(|block| &block.statements)
        .filter_map(|statement| match &statement.kind {
            StatementKind::Assign(to, rvalue) if to.local == place.local => Some(match rvalue {
                Rvalue::Use(value) => integer(value),
                _ => None,
            }),
            _ => None,
        });
    let first = values.next()??;
    values.all(|value| value == Some(first)).then_some(first)
}

/// Whether block `latch` ends with `counter = Add(copy counter, 1)`.
fn adds_one(body: &Body<'_>, latch: usize, counter: &Place) -> bool {
    let last = body.blocks[latch].statements.last();
    last.is_some_and(|statement| {
        matches!(
            &statement.kind,
            StatementKind::Assign(
                place,
                Rvalue::Binary(BinaryOperator::Add, Operand::Copy(from), Operand::Constant(one)),
            ) if place == counter && from == counter && one.value == ConstantValue::Integer(1)
        )
    })
}

/// How many statements and calls of `blocks` write any part of `local`.
fn assignments(body: &Body<'_>, blocks: &BTreeSet<usize>, local: Local) -> usize {
    let writes = |index: &usize| {
        let block = &body.blocks[*index];
        let called = matches!(&block.terminator.kind,
            TerminatorKind::Call { destination, .. } if destination.local == local);
        let assigned = block.statements.iter().filter(|statement| {
            matches!(&statement.kind,
                StatementKind::Assign(place, _) if place.local == local)
        });
        usize::from(called) + assigned.count()
    };
    blocks.iter().map(writes).sum()
}

/// Whether the loop of `blocks` only computes and stores numbers, and only its `header` leaves
/// it, so nothing shows that it ran on after a lost value.
fn silent<'db>(
    types: Types<'_, 'db>,
    body: &Body<'db>,
    blocks: &BTreeSet<usize>,
    header: usize,
) -> bool {
    blocks.iter().all(|&index| {
        let block = &body.blocks[index];
        let stays = index == header
            || successors(&block.terminator.kind)
                .iter()
                .all(|target| blocks.contains(&target.index()) && target.index() != index);
        let quiet = match &block.terminator.kind {
            TerminatorKind::Goto(_)
            | TerminatorKind::Branch { .. }
            | TerminatorKind::Switch { .. } => true,
            terminator @ TerminatorKind::Call { error: None, .. } => {
                mathematics(terminator).is_some()
            }
            _ => false,
        };
        stays
            && quiet
            && block
                .statements
                .iter()
                .all(|statement| computes(types, body, statement))
    })
}

/// Whether `statement` gives a number or a `bool` to a place, by a step that cannot stop the
/// program other than by a lost value.
fn computes<'db>(types: Types<'_, 'db>, body: &Body<'db>, statement: &Statement<'db>) -> bool {
    let StatementKind::Assign(place, rvalue) = &statement.kind else {
        return false;
    };
    let plain = |place: &Place| {
        place
            .projections
            .iter()
            .all(|step| matches!(step, Projection::Index(_) | Projection::Field(_)))
    };
    let read = |operand: &Operand<'_>| match operand {
        Operand::Copy(place) | Operand::Move(place) => plain(place),
        Operand::Constant(_) => true,
    };
    // The value and overflow flag of `i + 1`, whose check `bounds_hoisting` made before the loop.
    let paired = matches!(rvalue, Rvalue::CheckedBinary(..));
    let scalar = paired
        || !place.projections.is_empty()
        || types.number(body.locals[place.local.index()].ty).is_some();
    let step = match rvalue {
        Rvalue::Use(operand) | Rvalue::Unary(_, operand) | Rvalue::Convert(operand, _) => {
            read(operand)
        }
        Rvalue::Binary(operator, left, right) => {
            // A division or a shift by a lost value would be undefined, even unread.
            let defined = !matches!(
                operator,
                BinaryOperator::FloorDivide
                    | BinaryOperator::Remainder
                    | BinaryOperator::Power
                    | BinaryOperator::ShiftLeft
                    | BinaryOperator::ShiftRight
            ) || matches!(right, Operand::Constant(_));
            defined && read(left) && read(right)
        }
        Rvalue::CheckedBinary(_, left, right) => read(left) && read(right),
        Rvalue::Length(place, _) | Rvalue::Stride(place, _) => plain(place),
        _ => false,
    };
    plain(place) && scalar && step
}

/// Whether no index in `blocks` can depend on a converted value: each is a local that nothing in
/// the loop computes from a conversion, from a call, or from an element of an array, which another
/// array the loop writes may be a view of.
fn addresses_are_known(body: &Body<'_>, blocks: &BTreeSet<usize>) -> bool {
    let statements = || {
        blocks
            .iter()
            .flat_map(|&index| &body.blocks[index].statements)
    };
    // What holds an unknown number: locals first assigned from one, then those computed from them.
    let mut unknown: BTreeSet<usize> = BTreeSet::new();
    for &index in blocks {
        if let TerminatorKind::Call { destination, .. } = &body.blocks[index].terminator.kind {
            unknown.insert(destination.local.index());
        }
    }
    let element = |place: &Place| {
        let is_index = |step: &Projection| !matches!(step, Projection::Field(_));
        place.projections.iter().any(is_index)
    };
    loop {
        let before = unknown.len();
        for statement in statements() {
            if let StatementKind::Assign(place, rvalue) = &statement.kind
                && (matches!(rvalue, Rvalue::Convert(..))
                    || operands(rvalue)
                        .iter()
                        .any(|place| unknown.contains(&place.local.index()) || element(place)))
            {
                unknown.insert(place.local.index());
            }
        }
        if unknown.len() == before {
            break;
        }
    }
    let known = |place: &Place| {
        place.projections.iter().all(|step| match step {
            Projection::Index(indices) => indices
                .iter()
                .all(|index| !unknown.contains(&index.index())),
            _ => true,
        })
    };
    statements().all(|statement| match &statement.kind {
        StatementKind::Assign(place, rvalue) => {
            known(place) && operands(rvalue).into_iter().all(known)
        }
        _ => false,
    })
}

/// Whether no branch in `blocks` tests a number that may come from a lost value. After one, such a
/// branch could go where the program never would, and there store past the end of an array it
/// indexes with `unchecked`, or move an index on.
fn branches_are_known<'db>(
    types: Types<'_, 'db>,
    body: &Body<'db>,
    blocks: &BTreeSet<usize>,
) -> bool {
    // The locals that hold such a number, and the arrays that hold one in any element.
    let mut lost: BTreeSet<Local> = BTreeSet::new();
    let reads = |operand: &Operand<'_>, lost: &BTreeSet<Local>| match operand {
        Operand::Copy(place) | Operand::Move(place) => lost.contains(&place.local),
        Operand::Constant(_) => false,
    };
    loop {
        let before = lost.len();
        for block in blocks.iter().map(|&index| &body.blocks[index]) {
            for statement in &block.statements {
                if let StatementKind::Assign(place, rvalue) = &statement.kind
                    && (checked(types, body, statement).is_some()
                        || operands(rvalue)
                            .iter()
                            .any(|from| lost.contains(&from.local)))
                {
                    lost.insert(place.local);
                }
            }
            if let TerminatorKind::Call {
                arguments,
                destination,
                ..
            } = &block.terminator.kind
                && arguments.iter().any(|argument| match argument {
                    Argument::Owned(operand) => reads(operand, &lost),
                    _ => true,
                })
            {
                lost.insert(destination.local);
            }
        }
        if lost.len() == before {
            break;
        }
    }
    blocks
        .iter()
        .all(|&index| match &body.blocks[index].terminator.kind {
            TerminatorKind::Branch { condition: on, .. }
            | TerminatorKind::Switch { value: on, .. } => !reads(on, &lost),
            _ => true,
        })
}

/// The places `rvalue` reads, for the steps [`computes`] allows.
pub(crate) fn operands<'b>(rvalue: &'b Rvalue<'_>) -> Vec<&'b Place> {
    let place = |operand: &'b Operand<'_>| match operand {
        Operand::Copy(place) | Operand::Move(place) => Some(place),
        Operand::Constant(_) => None,
    };
    match rvalue {
        Rvalue::Use(operand) | Rvalue::Unary(_, operand) | Rvalue::Convert(operand, _) => {
            place(operand).into_iter().collect()
        }
        Rvalue::Binary(_, left, right) | Rvalue::CheckedBinary(_, left, right) => {
            [left, right].into_iter().filter_map(place).collect()
        }
        _ => Vec::new(),
    }
}

/// `blocks` in an order in which each comes after every block a pass runs before it, or `None`
/// when a loop inside the loop, which a lost value could keep from ending, leaves no such order.
fn running_order(body: &Body<'_>, blocks: &BTreeSet<usize>, header: usize) -> Option<Vec<usize>> {
    let inside = |index: usize| {
        successors(&body.blocks[index].terminator.kind)
            .into_iter()
            .map(BlockId::index)
            .filter(|target| blocks.contains(target) && *target != header)
    };
    let mut entries: BTreeMap<usize, usize> = BTreeMap::new();
    for target in blocks.iter().flat_map(|&index| inside(index)) {
        *entries.entry(target).or_default() += 1;
    }
    let mut waiting = vec![header];
    let mut order = Vec::with_capacity(blocks.len());
    while let Some(index) = waiting.pop() {
        order.push(index);
        for target in inside(index) {
            if let Some(count) = entries.get_mut(&target) {
                *count -= 1;
                if *count == 0 {
                    waiting.push(target);
                }
            }
        }
    }
    (order.len() == blocks.len()).then_some(order)
}

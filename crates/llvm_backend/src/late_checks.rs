//! Conversions whose range check reports after the loop they are in, so that LLVM can vectorize
//! the loop (roadmap 2.14).
//!
//! `u8(x[i])` panics when the value does not fit. Written as a branch to the panic, the check
//! leaves the loop from its middle, which LLVM never vectorizes: a loop that stores 6,000 `f32`s
//! as `i32`s took 1.06 ns an element, against 0.16 ns with the check after it. In the loops this
//! module picks, the conversion only notes that a value did not fit, and the loop's one way out
//! reads the note and panics, with the message and the source location the conversion has.
//!
//! # Why it changes nothing a program can see
//!
//! A panic prints its message and ends the program, and nothing can catch it (language
//! reference, "Panics"). So what the loop stores after the first lost value is never read. The
//! loops picked do nothing else that shows, and always end:
//!
//! - It is an innermost loop that counts: the counter goes up by 1 to a stop the loop does not
//!   write, and running out is the only way to leave.
//! - Its statements read, compute and store numbers, and its calls are of mathematical functions.
//!   A loop with any other check, call or drop is left as it is. Bounds checks are gone from the
//!   loops worth vectorizing: `bounds_hoisting` makes a copy of the loop without them.
//! - No index depends on a converted value, or on an element of an array, which may be one the loop
//!   writes. After a lost value those hold any number, which must not become an address.
//!
//! A converted value that did not fit is frozen: LLVM calls the result of such a conversion
//! *poison*, which would make every branch on it undefined, and freezing makes it some number.
//!
//! # Several conversions in a pass
//!
//! The panic must name the conversion that failed first. With one conversion that is known; with
//! more, noting the pass each failed in would need an `i64` apiece, and three `u8`s a pass took
//! 4.9 ns that way, against 3.3 ns with branches and 1.1 ns with one note. So they share the note,
//! and a lost value runs the loop again from its first pass, one value at a time, to the
//! conversion that panics. The `late_replay` module adds that second loop, where it can; a loop
//! it cannot repeat is left as it is.

use crate::eight_lanes::{loop_blocks, mathematics, successors};
use crate::function::{Function, block_label};
use crate::late_replay::{Loop, add_replay};
use crate::ty::{Number, Types};
use mir::{
    BinaryOperator, BlockId, Body, ConstantValue, Local, Operand, Place, Projection, Rvalue,
    Statement, StatementKind, TerminatorKind,
};
use source::Span;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use types::{Type, TypeKind};

/// The loops of a function's body whose conversions report after the loop.
#[derive(Default)]
pub(crate) struct LateChecks<'db> {
    /// The loops, none inside another.
    loops: Vec<LateLoop<'db>>,
}

/// One such loop.
struct LateLoop<'db> {
    /// The block each pass starts at, which leaves the loop when the counter reaches the stop.
    header: usize,
    /// Its blocks, by index, the header among them.
    blocks: BTreeSet<usize>,
    /// Where the source writes one of its checked conversions, for the panic.
    span: Span,
    /// The type that conversion converts to, which the message names.
    to: Type<'db>,
    /// The first block of the loop that finds which conversion to report, where it has several.
    replay: Option<Replay>,
    /// The stack slot of the note, a `bool`, once a block that uses it is written.
    note: Option<String>,
}

/// The loop that runs again after a lost value.
#[derive(Clone, Copy)]
pub(crate) struct Replay {
    /// The block that sets the locals back to what they were before the first pass.
    pub(crate) entry: BlockId,
    /// The block each pass starts at.
    pub(crate) header: BlockId,
}

impl<'db> LateChecks<'db> {
    /// The loops of `body` whose conversions can report after the loop, where nothing is written
    /// yet, and the body to write: `body` itself, or a copy with a second loop for each loop
    /// that converts several times a pass.
    ///
    /// Cost: a look at each statement, and in a body with a checked conversion a few walks over
    /// the blocks of each counted loop.
    pub(crate) fn new<'b>(
        types: Types<'_, 'db>,
        body: &'b Body<'db>,
    ) -> (Cow<'b, Body<'db>>, Self) {
        let mut written = Cow::Borrowed(body);
        let converts = |statement: &Statement<'db>| checked(types, body, statement).is_some();
        if !body
            .blocks
            .iter()
            .any(|block| block.statements.iter().any(converts))
        {
            return (written, Self::default());
        }
        let mut predecessors = vec![Vec::new(); body.blocks.len()];
        for (index, block) in body.blocks.iter().enumerate() {
            for target in successors(&block.terminator.kind) {
                predecessors[target.index()].push(index);
            }
        }
        let mut loops = Vec::new();
        for header in 0..body.blocks.len() {
            let Some((found, conversions)) = late_loop(types, body, header, &predecessors) else {
                continue;
            };
            let replay = match conversions.as_slice() {
                [_] => None,
                _ => match add_replay(types, body, &found, &predecessors[header], &mut written) {
                    Some(replay) => Some(replay),
                    None => continue,
                },
            };
            let (span, to) = conversions[0];
            loops.push(LateLoop {
                header,
                blocks: found.order.into_iter().collect(),
                span,
                to,
                replay,
                note: None,
            });
        }
        (written, Self { loops })
    }

    /// The loop that holds `block`.
    fn around(&mut self, block: BlockId) -> Option<&mut LateLoop<'db>> {
        self.loops
            .iter_mut()
            .find(|held| held.blocks.contains(&block.index()))
    }
}

/// The type converted to, when `statement` converts a number in a way that can lose its value.
fn checked<'db>(
    types: Types<'_, 'db>,
    body: &Body<'db>,
    statement: &Statement<'db>,
) -> Option<Type<'db>> {
    let StatementKind::Assign(_, Rvalue::Convert(operand, to)) = &statement.kind else {
        return None;
    };
    let from = match operand {
        Operand::Copy(place) | Operand::Move(place) => {
            memory_types(types, body, place).and_then(|path| path.last().copied())
        }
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

/// The types `place` passes through, from its local's to its own, where every step is a field or
/// an index.
pub(crate) fn memory_types<'db>(
    types: Types<'_, 'db>,
    body: &Body<'db>,
    place: &Place,
) -> Option<Vec<Type<'db>>> {
    let mut path = vec![body.locals[place.local.index()].ty];
    for step in &place.projections {
        let whole = *path.last()?;
        path.push(match (step, whole.kind(types.db)) {
            (Projection::Field(position), _) => types.field(whole, *position).ok()?,
            (
                Projection::Index(_),
                &(TypeKind::Array { element, .. }
                | TypeKind::Fixed { element, .. }
                | TypeKind::List(element)),
            ) => element,
            _ => return None,
        });
    }
    Some(path)
}

/// Whether every value of an integer type, its width in bits and whether it is signed, is a value
/// of another.
pub(crate) fn widens(from: (u32, bool), to: (u32, bool)) -> bool {
    (from.1 == to.1 && to.0 >= from.0) || (!from.1 && to.1 && to.0 > from.0)
}

/// Where the source writes a checked conversion, and the type it converts to.
type Conversion<'db> = (Span, Type<'db>);

/// The loop whose header is block `header`, if it is one that the module's documentation allows,
/// and its checked conversions, one or more, in the order a pass runs them.
fn late_loop<'db>(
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
    let late = !conversions.is_empty() && addresses_are_known(body, &blocks);
    late.then_some((Loop { header, order }, conversions))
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
    let scalar = !place.projections.is_empty()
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
    loop {
        let before = unknown.len();
        for statement in statements() {
            if let StatementKind::Assign(place, rvalue) = &statement.kind
                && (matches!(rvalue, Rvalue::Convert(..))
                    || operands(rvalue).iter().any(|place| {
                        unknown.contains(&place.local.index()) || !place.projections.is_empty()
                    }))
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
        Rvalue::Binary(_, left, right) => [left, right].into_iter().filter_map(place).collect(),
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

impl<'db> Function<'_, '_, 'db> {
    /// Checks `fits`, whether the value being converted to `to` keeps its value: notes a lost
    /// one, in a loop that reports after it, or panics at once. Returns whether it only noted it,
    /// so that the conversion goes on with a value that does not fit.
    pub(crate) fn check_fits(&mut self, fits: &str, to: Type<'db>) -> bool {
        let Some(note) = self.late_note(self.block) else {
            self.check(fits, &self.lost_value(to));
            return false;
        };
        let lost = self.emit(&format!("xor i1 {fits}, true"));
        let before = self.emit(&format!("load i1, ptr {note}"));
        let either = self.emit(&format!("or i1 {before}, {lost}"));
        self.line(&format!("store i1 {either}, ptr {note}"));
        true
    }

    /// The stack slot of the note of the late loop around `block`, made on first use. The
    /// function's entry clears it: a note that is ever made ends the program, so no later run of
    /// the loop finds it.
    fn late_note(&mut self, block: BlockId) -> Option<String> {
        let made = self.late.around(block)?.note.clone();
        let note = made.unwrap_or_else(|| {
            let note = self.slot("i1");
            let _ = writeln!(self.slots, "  store i1 false, ptr {note}");
            note
        });
        self.late.around(block)?.note = Some(note.clone());
        Some(note)
    }

    /// Writes the branch that ends the header of a late loop, to `then` when `condition` holds
    /// and out to `exit` otherwise, where a value that did not fit panics first, or first runs
    /// the loop again to find which. Returns whether the block being written is such a header.
    pub(crate) fn late_exit(&mut self, condition: &str, then: BlockId, exit: BlockId) -> bool {
        let block = self.block;
        let ends = |held: &LateLoop<'db>| {
            let replays = held.replay.is_some_and(|replay| replay.header == block);
            (held.header == block.index() || replays).then_some((held.span, held.to, held.replay))
        };
        let Some((span, to, replay)) = self.late.loops.iter().find_map(ends) else {
            return false;
        };
        let lost = match replay {
            Some(replay) if replay.header != block => block_label(replay.entry),
            // A loop that runs again always stops inside. Were that ever wrong, the panic would
            // name another of its conversions, and the program would still not go on.
            _ => {
                let here = std::mem::replace(&mut self.span, span);
                let failure = self.failure_block(&self.lost_value(to));
                self.span = here;
                failure
            }
        };
        let Some(note) = self.late_note(block) else {
            self.line(&format!(
                "br i1 {condition}, label %{}, label %{lost}",
                block_label(then)
            ));
            return true;
        };
        let done = self.fresh_block();
        self.line(&format!(
            "br i1 {condition}, label %{}, label %{done}",
            block_label(then)
        ));
        self.line_label(&done);
        let noted = self.emit(&format!("load i1, ptr {note}"));
        self.line(&format!(
            "br i1 {noted}, label %{lost}, label %{}",
            block_label(exit)
        ));
        true
    }
}

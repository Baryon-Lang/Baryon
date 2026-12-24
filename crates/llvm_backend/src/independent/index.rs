//! What the indices of a loop's elements are made of: sums that can be compared.

use super::Element;
use crate::flow::passed_by;
use database::Db;
use mir::{
    Argument, BinaryOperator, Body, Constant, ConstantValue, Local, LocalKind, Operand, Place,
    Projection, Rvalue, SliceIndex, Statement, StatementKind, TerminatorKind,
};
use std::collections::BTreeSet;
use types::{Integer, Primitive, TypeKind};

/// How many assignments an index is followed through.
const DEEPEST: u32 = 16;

/// An index: a constant, the loop's counter times a constant, and values no iteration changes
/// times constants.
///
/// The arithmetic is that of whole numbers. The program's wraps at 64 bits in a release build,
/// and two sums that are equal here are equal there too.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Sum {
    /// What the counter is multiplied by; 0 when the counter is not in the sum.
    counter: i128,
    /// The other values, each once, with what it is multiplied by, which is not 0.
    terms: Vec<(Term, i128)>,
    /// The constant.
    constant: i128,
}

/// A value no iteration changes.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Term {
    /// A local the loop does not set.
    Local(Local),
    /// The length of this dimension of an array the loop does not replace.
    Length(Place, u32),
    /// An operation on two sums without the counter, such as `row * channels` or `row // 8`.
    Computed(BinaryOperator, Box<Sum>, Box<Sum>),
}

impl Sum {
    /// The loop's counter.
    pub(super) fn counter() -> Self {
        Self {
            counter: 1,
            ..Self::default()
        }
    }

    /// The sum of one term.
    fn term(term: Term) -> Self {
        Self {
            terms: vec![(term, 1)],
            ..Self::default()
        }
    }

    /// The constant `constant`.
    pub(super) fn constant(constant: i128) -> Self {
        Self {
            constant,
            ..Self::default()
        }
    }

    /// Whether the sum is a constant.
    fn is_constant(&self) -> bool {
        self.counter == 0 && self.terms.is_empty()
    }

    /// This sum plus `other` times `times`, or `None` when a number leaves `i128`.
    fn plus(&self, other: &Self, times: i128) -> Option<Self> {
        let add = |left: i128, right: i128| left.checked_add(right.checked_mul(times)?);
        let mut terms = self.terms.clone();
        for (term, factor) in &other.terms {
            match terms.iter_mut().find(|(known, _)| known == term) {
                Some((_, known)) => *known = add(*known, *factor)?,
                None => terms.push((term.clone(), add(0, *factor)?)),
            }
        }
        terms.retain(|&(_, factor)| factor != 0);
        Some(Self {
            counter: add(self.counter, other.counter)?,
            terms,
            constant: add(self.constant, other.constant)?,
        })
    }

    /// `left operator right`, when it is known what it is.
    pub(super) fn combine(operator: BinaryOperator, left: Self, right: Self) -> Option<Self> {
        match operator {
            BinaryOperator::Add => left.plus(&right, 1),
            BinaryOperator::Subtract => left.plus(&right, -1),
            BinaryOperator::Multiply if right.is_constant() => {
                Self::default().plus(&left, right.constant)
            }
            BinaryOperator::Multiply if left.is_constant() => {
                Self::default().plus(&right, left.constant)
            }
            _ if left.counter == 0 && right.counter == 0 => Some(Self::term(Term::Computed(
                operator,
                Box::new(left),
                Box::new(right),
            ))),
            _ => None,
        }
    }

    /// The number this sum always lies above `other` in one iteration, when that is known. One
    /// that 64 bits do not hold is not: the program's arithmetic could wrap it to 0.
    fn above(&self, other: &Self) -> Option<i128> {
        let difference = self.plus(other, -1)?;
        (difference.is_constant() && i64::try_from(difference.constant).is_ok())
            .then_some(difference.constant)
    }

    /// Whether this index and `other` are never the same in one iteration.
    pub(super) fn differs(&self, other: &Self) -> bool {
        self.above(other).is_some_and(|above| above != 0)
    }

    /// Whether this index in one iteration and `other` in another are never the same: both are one
    /// sum with the counter in it, or they differ by a constant and no iteration changes either.
    pub(super) fn is_apart(&self, other: &Self) -> bool {
        // A loop would have to run 2 to the 32 times or more for such a multiple to wrap round.
        let counts = self.counter != 0 && i32::try_from(self.counter).is_ok();
        match self.above(other) {
            Some(0) => counts,
            Some(_) => self.counter == 0,
            None => false,
        }
    }
}

/// What an index is worked out in: the database types live in, the function's body, and the
/// [`constants`] of its locals.
pub(super) type Within<'b, 'db> = (&'db dyn Db, &'b Body<'db>, &'b [Option<i128>]);

/// The integer each local of `body` holds for good, by the local's index: that of a local whose
/// every assignment is of the same constant.
///
/// Cost: one walk over the body.
pub(super) fn constants(body: &Body<'_>) -> Vec<Option<i128>> {
    let mut known: Vec<Option<i128>> = vec![None; body.locals.len()];
    let mut varies: Vec<bool> = (body.locals.iter())
        .map(|local| matches!(local.kind, LocalKind::Parameter { .. }))
        .collect();
    for block in &body.blocks {
        for statement in &block.statements {
            let StatementKind::Assign(place, value) = &statement.kind else {
                continue;
            };
            let local = place.local.index();
            match value {
                Rvalue::Use(Operand::Constant(Constant {
                    value: ConstantValue::Integer(value),
                    ..
                })) if place.projections.is_empty()
                    && known[local].is_none_or(|it| it == *value) =>
                {
                    known[local] = Some(*value);
                }
                _ => varies[local] = true,
            }
        }
        for local in changed(&block.terminator.kind) {
            varies[local.index()] = true;
        }
    }
    (known.into_iter().zip(varies))
        .map(|(value, varies)| value.filter(|_| !varies))
        .collect()
}

/// Works out the indices of one loop.
pub(super) struct Indices<'b, 'db> {
    /// The database types live in.
    db: &'db dyn Db,
    /// The function's body.
    body: &'b Body<'db>,
    /// The integer each local holds for good.
    constants: &'b [Option<i128>],
    /// The blocks that jump to each block.
    predecessors: &'b [Vec<usize>],
    /// The loop's blocks, by index.
    blocks: &'b BTreeSet<usize>,
    /// The block each iteration starts at.
    header: usize,
    /// The local that each iteration ends by adding a constant other than 0 to, and nothing else
    /// in the loop sets.
    counter: Local,
}

impl<'b, 'db> Indices<'b, 'db> {
    /// The indices of the loop of `blocks`, which the jump from block `last` back to `header`
    /// closes, or `None` when it does not count.
    pub(super) fn new(
        (db, body, constants): Within<'b, 'db>,
        predecessors: &'b [Vec<usize>],
        blocks: &'b BTreeSet<usize>,
        last: usize,
        header: usize,
    ) -> Option<Self> {
        let StatementKind::Assign(place, Rvalue::Binary(BinaryOperator::Add, from, step)) =
            &body.blocks[last].statements.last()?.kind
        else {
            return None;
        };
        let steps = match step {
            Operand::Constant(step) => step.value != ConstantValue::Integer(0),
            _ => false,
        };
        let counts = place.projections.is_empty() && *from == Operand::Copy(place.clone()) && steps;
        let indices = Self {
            db,
            body,
            constants,
            predecessors,
            blocks,
            header,
            counter: place.local,
        };
        (counts && indices.is_index(place.local) && indices.sets(place.local).len() == 1)
            .then_some(indices)
    }

    /// The array's own index of `element` in each dimension, where block `at` uses it before its
    /// statement `before`; `None` for one this module cannot tell.
    pub(super) fn element(
        &self,
        element: &Element<'_>,
        at: usize,
        before: usize,
    ) -> Vec<Option<Sum>> {
        let value = |local: Local| self.local(local, at, before, 0);
        let mut indices = element.indices.iter().map(|&local| value(local));
        match element.view {
            Some(Projection::Slice(dimensions)) => dimensions
                .iter()
                .filter_map(|dimension| match *dimension {
                    SliceIndex::Index(local) => Some(value(local)),
                    SliceIndex::Range { start, step, .. } => {
                        let index = indices.next().flatten();
                        Some(index.zip(value(step)).and_then(|(index, step)| {
                            let along = Sum::combine(BinaryOperator::Multiply, index, step)?;
                            Sum::combine(BinaryOperator::Add, value(start)?, along)
                        }))
                    }
                    SliceIndex::NewAxis => {
                        indices.next();
                        None
                    }
                })
                .collect(),
            // Dimension `k` of the view is dimension `order[k]` of the array, so each of the
            // array's dimensions takes the index of the view's dimension that names it.
            Some(Projection::Transpose(order)) => {
                let indices: Vec<Option<Sum>> = indices.collect();
                (0u32..)
                    .take(order.len())
                    .map(|dimension| {
                        let position = order.iter().position(|&named| named == dimension)?;
                        indices.get(position)?.clone()
                    })
                    .collect()
            }
            Some(_) => vec![None; element.indices.len()],
            None => indices.collect(),
        }
    }

    /// The value of `local` where block `at` uses it, before its statement `before`.
    fn local(&self, local: Local, at: usize, before: usize, depth: u32) -> Option<Sum> {
        if local == self.counter {
            return Some(Sum::counter());
        }
        if let Some(constant) = self.constants[local.index()] {
            return Some(Sum::constant(constant));
        }
        if !self.is_index(local) {
            return None;
        }
        if self.sets(local).is_empty() {
            return Some(Sum::term(Term::Local(local)));
        }
        let (value, block, index) = self.definition(local, at, before)?;
        match value {
            Rvalue::Use(from) => self.operand(from, block, index, depth),
            Rvalue::Binary(operator, left, right) => {
                self.binary(*operator, [left, right], block, index, depth)
            }
            Rvalue::Length(array, dimension) if !self.replaces(array.local) => array
                .projections
                .iter()
                .all(|step| matches!(step, Projection::Field(_)))
                .then(|| Sum::term(Term::Length(array.clone(), *dimension))),
            _ => None,
        }
    }

    /// The value of `operand` where block `at` uses it, before its statement `before`.
    fn operand(&self, operand: &Operand<'db>, at: usize, before: usize, depth: u32) -> Option<Sum> {
        if depth == DEEPEST {
            return None;
        }
        let place = match operand {
            Operand::Constant(constant) => {
                return match constant.value {
                    ConstantValue::Integer(value) => Some(Sum::constant(value)),
                    _ => None,
                };
            }
            Operand::Copy(place) | Operand::Move(place) => place,
        };
        match place.projections[..] {
            [] => self.local(place.local, at, before, depth + 1),
            // The result of arithmetic whose overflow is checked: field 1 says whether it did.
            [Projection::Field(0)] => match self.definition(place.local, at, before)? {
                (Rvalue::CheckedBinary(operator, left, right), block, index) => {
                    self.binary(*operator, [left, right], block, index, depth + 1)
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// The value of `operator` on `sides` where block `at` computes it in its statement `before`.
    fn binary(
        &self,
        operator: BinaryOperator,
        sides: [&Operand<'db>; 2],
        at: usize,
        before: usize,
        depth: u32,
    ) -> Option<Sum> {
        let [left, right] = sides.map(|side| self.operand(side, at, before, depth));
        Sum::combine(operator, left?, right?)
    }

    /// Whether an iteration may come to `later` after `earlier`, each a block and how many of its
    /// statements run before.
    pub(super) fn follows(&self, later: (usize, usize), earlier: (usize, usize)) -> bool {
        if later.0 == earlier.0 {
            return later.1 > earlier.1;
        }
        let mut seen = BTreeSet::from([self.header]);
        let mut waiting = vec![later.0];
        while let Some(block) = waiting.pop() {
            if block == earlier.0 {
                return true;
            }
            if seen.insert(block) {
                waiting.extend(&self.predecessors[block]);
            }
        }
        false
    }

    /// Whether `local` is an `i64`, which every index is and its arithmetic is done in.
    fn is_index(&self, local: Local) -> bool {
        matches!(
            self.body.locals[local.index()].ty.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(Integer::I64))
        )
    }

    /// The one statement of the loop that sets `local`, with its block and position, when every
    /// way an iteration takes to statement `before` of block `at` passes it.
    fn definition(
        &self,
        local: Local,
        at: usize,
        before: usize,
    ) -> Option<(&'b Rvalue<'db>, usize, usize)> {
        let [Some((value, block, index))] = self.sets(local)[..] else {
            return None;
        };
        let first = if block == at {
            index < before
        } else {
            !passed_by(self.predecessors, block, &[at], self.header)
        };
        first.then_some((value, block, index))
    }

    /// Everything in the loop that sets `local` or a part of it: the value, block and position of
    /// a statement that sets the whole of it, or `None` for anything else.
    fn sets(&self, local: Local) -> Vec<Option<(&'b Rvalue<'db>, usize, usize)>> {
        let mut sets = Vec::new();
        for &block in self.blocks {
            for (index, statement) in self.body.blocks[block].statements.iter().enumerate() {
                match &statement.kind {
                    StatementKind::Assign(place, value) if place.local == local => {
                        sets.push(
                            place
                                .projections
                                .is_empty()
                                .then_some((value, block, index)),
                        );
                    }
                    _ => {}
                }
            }
            if changed(&self.body.blocks[block].terminator.kind).contains(&local) {
                sets.push(None);
            }
        }
        sets
    }

    /// Whether something in the loop may give `local`, which holds an array, another array or
    /// other lengths. Storing an element does not.
    pub(super) fn replaces(&self, local: Local) -> bool {
        self.blocks.iter().any(|&block| {
            let block = &self.body.blocks[block];
            block
                .statements
                .iter()
                .any(|statement| replaced(statement, local))
                || changed(&block.terminator.kind).contains(&local)
        })
    }
}

/// The locals `terminator` may change, or moves something out of.
fn changed(terminator: &TerminatorKind<'_>) -> Vec<Local> {
    let lent = |argument: &Argument<'_>| match argument {
        Argument::InOut(place) | Argument::Owned(Operand::Move(place)) => Some(place.local),
        _ => None,
    };
    match terminator {
        TerminatorKind::Call {
            arguments,
            destination,
            error,
            ..
        } => (arguments.iter().filter_map(lent))
            .chain([destination.local])
            .chain(error.as_ref().map(|edge| edge.error))
            .collect(),
        TerminatorKind::ParallelFor {
            arguments,
            reductions,
            accumulations,
            device,
            ..
        } => (arguments.iter().filter_map(lent))
            .chain(reductions.iter().map(|reduction| reduction.place.local))
            .chain(accumulations.iter().map(|place| place.local))
            .chain(device.as_ref().map(|edge| edge.error))
            .collect(),
        _ => Vec::new(),
    }
}

/// Whether `statement` may give `local` another array: it sets something of it that is not an
/// element, drops it, or moves something out of it.
fn replaced(statement: &Statement<'_>, local: Local) -> bool {
    let moved =
        |operand: &Operand<'_>| matches!(operand, Operand::Move(place) if place.local == local);
    match &statement.kind {
        StatementKind::Assign(place, value) => {
            let set = place.local == local && super::element(place).is_none();
            set || match value {
                Rvalue::Use(operand) | Rvalue::Unary(_, operand) | Rvalue::Convert(operand, _) => {
                    moved(operand)
                }
                Rvalue::Binary(_, left, right) | Rvalue::CheckedBinary(_, left, right) => {
                    moved(left) || moved(right)
                }
                Rvalue::Aggregate(_, operands)
                | Rvalue::NewArray(_, operands)
                | Rvalue::ZeroedArray(_, operands)
                | Rvalue::Reshaped(_, operands) => operands.iter().any(moved),
                _ => false,
            }
        }
        StatementKind::Drop(place) | StatementKind::Accumulate { place, .. } => {
            place.local == local
        }
    }
}

//! Works out which index checks of a counted loop hold on every pass when a few comparisons
//! hold before it starts: those whose index is a sum the `affine` module can hold, and whose
//! length the loop does not change.

use crate::affine::{Affine, Factor};
use crate::loops::{
    CountedLoop, statement_writes, successors, terminator_writes, writes, writes_in,
};
use mir::{
    BinaryOperator, BlockId, Body, Check, ConstantValue, Local, Operand, Place, Projection, Rvalue,
    StatementKind, TerminatorKind, UnaryOperator,
};

/// How deep [`Analysis::value`] follows the assignments an index is computed through.
const DEEPEST: u32 = 16;

/// Where a checked length comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Length {
    /// A constant, a `Fixed` array's.
    Constant(i128),
    /// A local the loop does not write.
    Invariant(Local),
    /// A dimension of an array the loop does not replace, which can be read again before it.
    Read(Place, u32),
}

/// One index check of the loop that can be made before it instead.
pub(crate) struct Hoisted {
    /// The block whose terminator is the check.
    pub(crate) block: usize,
    /// The index.
    pub(crate) index: Affine,
    /// The length it must be below.
    pub(crate) length: Length,
    /// The `CheckedBinary` locals the index is computed through. Their overflow checks cannot
    /// fail when the checks before the loop pass, since each step lies near the index.
    pub(crate) computed: Vec<Local>,
    /// The tests the loop makes the check behind. Where one goes the other way, the check is
    /// never made.
    pub(crate) guards: Vec<Guard>,
}

/// A test in the loop that goes the same way on every pass, such as `if colors < channels:`.
#[derive(Clone)]
pub(crate) struct Guard {
    /// The comparison.
    pub(crate) operator: BinaryOperator,
    /// What is compared.
    pub(crate) sides: [Length; 2],
    /// What it must give for the loop to go on to `target`.
    pub(crate) expected: bool,
    /// The block that only this test leads to.
    target: usize,
}

/// The numbers that the counter of a loop inside the loop goes through: the same on every pass.
pub(crate) struct Range {
    /// The counter.
    pub(crate) counter: Local,
    /// The first.
    pub(crate) start: Length,
    /// One past the last.
    pub(crate) stop: Length,
}

/// Every index check of `counted` that can be made before the loop, and the range of each
/// counter of the loops `inner` inside it whose range is known there. `predecessors` holds the
/// blocks that jump to each block.
pub(crate) fn hoistable(
    body: &Body<'_>,
    counted: &CountedLoop<'_>,
    inner: &[CountedLoop<'_>],
    predecessors: &[Vec<usize>],
) -> (Vec<Hoisted>, Vec<Range>) {
    let (analysis, ranges) = Analysis::new(body, counted, inner, predecessors);
    let checks = counted.blocks.iter();
    let checks = checks.filter_map(|&block| analysis.check(block)).collect();
    (checks, ranges)
}

/// What the analysis of one loop reads.
pub(crate) struct Analysis<'a, 'db> {
    /// The body.
    body: &'a Body<'db>,
    /// The loop.
    counted: &'a CountedLoop<'db>,
    /// The loops inside it whose counter's range is known.
    inner: Vec<&'a CountedLoop<'db>>,
    /// The tests in it that go the same way on every pass.
    guards: Vec<Guard>,
}

/// A position in a body: a block, and the number of its statements that run before it.
pub(crate) type Position = (usize, usize);

impl<'a, 'db> Analysis<'a, 'db> {
    /// The analysis of `counted`, and the range of each counter of the loops `inner` inside it
    /// whose range is known before it. `predecessors` holds the blocks that jump to each block.
    pub(crate) fn new(
        body: &'a Body<'db>,
        counted: &'a CountedLoop<'db>,
        inner: &'a [CountedLoop<'db>],
        predecessors: &[Vec<usize>],
    ) -> (Self, Vec<Range>) {
        let mut analysis = Self {
            body,
            counted,
            inner: Vec::new(),
            guards: Vec::new(),
        };
        analysis.guards = analysis.guards(predecessors);
        let ranges = inner.iter().filter_map(|inner| analysis.range(inner));
        let ranges: Vec<Range> = ranges.collect();
        analysis.inner = inner
            .iter()
            .filter(|inner| ranges.iter().any(|range| range.counter == inner.counter))
            .collect();
        (analysis, ranges)
    }

    /// The local whose value `index`, read at `at`, holds unchanged: the counter of the loop or of
    /// one inside it, or a local the loop does not write.
    pub(crate) fn same_as(&self, index: Local, at: Position) -> Option<Local> {
        let value = self.value(&Place::from(index), at, &mut Vec::new(), 0)?;
        self.plain(&value)
    }

    /// The local `value` is, when it is one alone.
    pub(crate) fn plain(&self, value: &Affine) -> Option<Local> {
        match value.terms.as_slice() {
            [term] if term.is_plain() && value.offset == 0 => Some(match term.factor {
                Factor::Counter => self.counted.counter,
                Factor::Invariant(local) | Factor::Inner(local) => local,
            }),
            _ => None,
        }
    }

    /// The index check that ends block `block`, as lowering writes it, when it can be hoisted:
    ///
    /// ```text
    /// above = GreaterEqual(copy x, 0)
    /// below = Less(copy x, length)
    /// inside = BitAnd(copy above, copy below)
    /// assert(copy inside, index in bounds)
    /// ```
    fn check(&self, block: usize) -> Option<Hoisted> {
        let data = &self.body.blocks[block];
        let TerminatorKind::Assert {
            condition: Operand::Copy(condition),
            check:
                Check::IndexInBounds {
                    index: Operand::Copy(index),
                    length,
                    ..
                },
            ..
        } = &data.terminator.kind
        else {
            return None;
        };
        let ty = self.body.locals.get(index.local.index())?.ty;
        if !index.projections.is_empty() || ty != self.body.locals[self.counted.counter.index()].ty
        {
            return None;
        }
        let end = (block, data.statements.len());
        let (inside, at_inside) = self.last_assignment(condition, end)?;
        let Rvalue::Binary(BinaryOperator::BitAnd, Operand::Copy(above), Operand::Copy(below)) =
            inside
        else {
            return None;
        };
        let (above, at_above) = self.last_assignment(above, at_inside)?;
        let (below, at_below) = self.last_assignment(below, at_inside)?;
        let zero = Operand::Constant(mir::Constant::integer(ty, 0));
        let read = Operand::Copy(index.clone());
        if *above != Rvalue::Binary(BinaryOperator::GreaterEqual, read.clone(), zero)
            || *below != Rvalue::Binary(BinaryOperator::Less, read, length.clone())
        {
            return None;
        }
        let mut computed = Vec::new();
        let value = self.value(index, at_above, &mut computed, 0)?;
        if self.value(index, at_below, &mut computed, 0)? != value
            || (value.terms.is_empty() && value.offset < 0)
        {
            return None;
        }
        let guards = self.guards.iter();
        let guards: Vec<Guard> = guards
            .filter(|guard| dominates(self.body, guard.target, block))
            .cloned()
            .collect();
        // A step to the index that runs before the guard keeps its own overflow check, which the
        // comparisons say nothing of when the guard goes the other way.
        computed.retain(|&local| self.is_behind(&guards, local));
        Some(Hoisted {
            block,
            index: value,
            length: self.length(length, at_below, 0)?,
            computed,
            guards,
        })
    }

    /// Whether the loop sets `local` only behind each of `guards`.
    fn is_behind(&self, guards: &[Guard], local: Local) -> bool {
        guards.is_empty()
            || (self.counted.blocks.iter())
                .filter(|&&block| writes_in(self.body, block, local))
                .all(|&block| {
                    (guards.iter()).all(|guard| dominates(self.body, guard.target, block))
                })
    }

    /// Both ways each test of the loop can go that goes the same way on every pass: a comparison
    /// of two values the loop does not change.
    fn guards(&self, predecessors: &[Vec<usize>]) -> Vec<Guard> {
        let mut guards = Vec::new();
        for &block in &self.counted.blocks {
            let data = &self.body.blocks[block];
            let TerminatorKind::Branch {
                condition: Operand::Copy(condition),
                then,
                otherwise,
            } = &data.terminator.kind
            else {
                continue;
            };
            let Some((Rvalue::Binary(operator, left, right), at)) =
                self.last_assignment(condition, (block, data.statements.len()))
            else {
                continue;
            };
            let int = self.body.locals[self.counted.counter.index()].ty;
            let is_int = |side: &Operand<'db>| match side {
                Operand::Copy(place) => self.body.locals[place.local.index()].ty == int,
                Operand::Constant(constant) => constant.ty == int,
                Operand::Move(_) => false,
            };
            let compares = matches!(
                operator,
                BinaryOperator::Equal
                    | BinaryOperator::NotEqual
                    | BinaryOperator::Less
                    | BinaryOperator::LessEqual
                    | BinaryOperator::Greater
                    | BinaryOperator::GreaterEqual
            );
            if !(compares && is_int(left) && is_int(right)) {
                continue;
            }
            let sides = [left, right].map(|side| self.length(side, at, 0));
            let [Some(left), Some(right)] = sides else {
                continue;
            };
            for (target, expected) in [(then.index(), true), (otherwise.index(), false)] {
                if predecessors[target].len() == 1 {
                    guards.push(Guard {
                        operator: *operator,
                        sides: [left.clone(), right.clone()],
                        expected,
                        target,
                    });
                }
            }
        }
        guards
    }

    /// The range of the counter of `inner`, a loop inside the loop, when it starts and stops at
    /// numbers the loop does not change. One other statement of the loop sets the counter, to its
    /// start, and every way to `inner` passes it.
    fn range(&self, inner: &CountedLoop<'db>) -> Option<Range> {
        let local = inner.counter;
        let mut start = None;
        for &block in &self.counted.blocks {
            let data = &self.body.blocks[block];
            if block == inner.latch {
                continue;
            }
            if terminator_writes(&data.terminator.kind, local) {
                return None;
            }
            for (index, statement) in data.statements.iter().enumerate() {
                if !statement_writes(&statement.kind, local) {
                    continue;
                }
                match &statement.kind {
                    StatementKind::Assign(place, Rvalue::Use(value))
                        if start.is_none() && *place == Place::from(local) =>
                    {
                        start = Some((value, (block, index)));
                    }
                    _ => return None,
                }
            }
        }
        let (value, at) = start?;
        dominates(self.body, at.0, inner.header).then_some(())?;
        Some(Range {
            counter: local,
            start: self.length(value, at, 0)?,
            stop: self.length(&inner.stop, (inner.header, 0), 0)?,
        })
    }

    /// The rvalue the last statement before `(block, position)` that writes `place` assigns
    /// it, when that statement is in the same block and assigns all of `place`.
    fn last_assignment(
        &self,
        place: &Place,
        (block, position): Position,
    ) -> Option<(&'_ Rvalue<'db>, Position)> {
        let statements = &self.body.blocks[block].statements[..position];
        let (index, statement) = statements
            .iter()
            .enumerate()
            .rev()
            .find(|(_, statement)| statement_writes(&statement.kind, place.local))?;
        match &statement.kind {
            StatementKind::Assign(assigned, rvalue)
                if assigned == place && place.projections.is_empty() =>
            {
                Some((rvalue, (block, index)))
            }
            _ => None,
        }
    }

    /// Where the length `operand`, read at `at`, comes from. `depth` counts the steps followed.
    fn length(&self, operand: &Operand<'db>, at: Position, depth: u32) -> Option<Length> {
        match operand {
            Operand::Constant(constant) => match constant.value {
                ConstantValue::Integer(length) => Some(Length::Constant(length)),
                _ => None,
            },
            Operand::Copy(place) if place.projections.is_empty() => {
                if !writes(self.body, &self.counted.blocks, place.local) {
                    return Some(Length::Invariant(place.local));
                }
                let (definition, defined) = self.definition(place.local, at)?;
                match definition {
                    Rvalue::Use(operand) if depth < DEEPEST => {
                        self.length(operand, defined, depth + 1)
                    }
                    Rvalue::Length(array, dimension)
                        if !writes(self.body, &self.counted.blocks, array.local)
                            && array
                                .projections
                                .iter()
                                .all(|step| matches!(step, Projection::Field(_))) =>
                    {
                        Some(Length::Read(array.clone(), *dimension))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The value of `place`, read at `at`, as a sum of terms. `computed` collects the
    /// `CheckedBinary` locals it is computed through; `depth` counts the steps followed.
    fn value(
        &self,
        place: &Place,
        at: Position,
        computed: &mut Vec<Local>,
        depth: u32,
    ) -> Option<Affine> {
        let local = place.local;
        if place.projections.is_empty() {
            if local == self.counted.counter {
                return Some(Affine::factor(Factor::Counter));
            }
            if !writes(self.body, &self.counted.blocks, local) {
                return Some(Affine::factor(Factor::Invariant(local)));
            }
            if let Some(inner) = self.inner.iter().find(|inner| inner.counter == local) {
                // Past the test in the header the counter is below the stop, and in the latch it
                // is on its way there.
                let inside = at.0 != inner.header && at.0 != inner.latch;
                return (inside && inner.blocks.contains(&at.0))
                    .then(|| Affine::factor(Factor::Inner(local)));
            }
        }
        if depth > DEEPEST {
            return None;
        }
        let (definition, defined) = self.definition(local, at)?;
        let (operator, left, right) = match (place.projections.as_slice(), definition) {
            ([], Rvalue::Use(operand)) => return self.operand(operand, defined, computed, depth),
            ([], Rvalue::Binary(operator, left, right)) => (operator, left, right),
            ([Projection::Field(0)], Rvalue::CheckedBinary(operator, left, right)) => {
                computed.push(local);
                (operator, left, right)
            }
            _ => return None,
        };
        let left = self.operand(left, defined, computed, depth)?;
        let right = self.operand(right, defined, computed, depth)?;
        Affine::combine(*operator, left, right)
    }

    /// The value of `operand`, read at `at`, as [`value`](Self::value) gives it.
    fn operand(
        &self,
        operand: &Operand<'db>,
        at: Position,
        computed: &mut Vec<Local>,
        depth: u32,
    ) -> Option<Affine> {
        match operand {
            Operand::Copy(place) => self.value(place, at, computed, depth + 1),
            Operand::Constant(constant) => match constant.value {
                ConstantValue::Integer(offset) => Affine::constant(offset),
                _ => None,
            },
            Operand::Move(_) => None,
        }
    }

    /// The rvalue of the one statement in the loop that writes `local`, and where it is, when
    /// it assigns all of `local` and runs before `at` on every path to `at`: earlier in the
    /// same block, or in a block that dominates `at`'s. Each pass then reads at `at` the value
    /// that statement computed on the same pass.
    fn definition(&self, local: Local, at: Position) -> Option<(&'_ Rvalue<'db>, Position)> {
        let mut found = None;
        for &block in &self.counted.blocks {
            let data = &self.body.blocks[block];
            if terminator_writes(&data.terminator.kind, local) {
                return None;
            }
            for (index, statement) in data.statements.iter().enumerate() {
                if !statement_writes(&statement.kind, local) {
                    continue;
                }
                match &statement.kind {
                    StatementKind::Assign(place, rvalue)
                        if found.is_none() && *place == Place::from(local) =>
                    {
                        found = Some((rvalue, (block, index)));
                    }
                    _ => return None,
                }
            }
        }
        let (rvalue, defined) = found?;
        let runs_first = if defined.0 == at.0 {
            defined.1 < at.1
        } else {
            dominates(self.body, defined.0, at.0)
        };
        runs_first.then_some((rvalue, defined))
    }
}

/// Whether block `first` dominates block `then`: lies on every path to it from the entry. Every
/// block dominates a block no path reaches.
///
/// Cost: one walk over the blocks the entry reaches without `first`. Few checks need the answer,
/// so each walk is worth far less than finding every block's dominators for every loop.
pub(crate) fn dominates(body: &Body<'_>, first: usize, then: usize) -> bool {
    let mut seen = vec![false; body.blocks.len()];
    seen[first] = true;
    let mut pending = vec![0];
    while let Some(block) = pending.pop() {
        if seen[block] {
            continue;
        }
        if block == then {
            return false;
        }
        seen[block] = true;
        pending.extend(
            successors(&body.blocks[block].terminator.kind)
                .into_iter()
                .map(BlockId::index),
        );
    }
    true
}

/// The local whose overflow flag `rvalue` negates, when it is `Not(copy t.1)`: the condition
/// of the overflow check after `t = CheckedBinary(...)`.
pub(crate) fn overflow_flag(rvalue: &Rvalue<'_>) -> Option<Local> {
    match rvalue {
        Rvalue::Unary(UnaryOperator::Not, Operand::Copy(place))
            if place.projections == [Projection::Field(1)] =>
        {
            Some(place.local)
        }
        _ => None,
    }
}

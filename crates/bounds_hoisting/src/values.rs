//! Works out which index checks of a counted loop hold on every pass when a few comparisons
//! hold before it starts: those whose index is a sum the `affine` module can hold, and whose
//! length the loop does not change.

use crate::affine::{Affine, Factor};
use crate::loops::{CountedLoop, statement_writes, successors, terminator_writes, writes};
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
}

/// Every index check of `counted` that can be made before the loop.
pub(crate) fn hoistable(body: &Body<'_>, counted: &CountedLoop<'_>) -> Vec<Hoisted> {
    let analysis = Analysis { body, counted };
    counted
        .blocks
        .iter()
        .filter_map(|&block| analysis.check(block))
        .collect()
}

/// What the analysis of one loop reads.
struct Analysis<'a, 'db> {
    /// The body.
    body: &'a Body<'db>,
    /// The loop.
    counted: &'a CountedLoop<'db>,
}

/// A position in a body: a block, and the number of its statements that run before it.
type Position = (usize, usize);

impl<'db> Analysis<'_, 'db> {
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
        Some(Hoisted {
            block,
            index: value,
            length: self.length(length, at_below)?,
            computed,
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

    /// Where the length `operand`, read at `at`, comes from.
    fn length(&self, operand: &Operand<'db>, at: Position) -> Option<Length> {
        match operand {
            Operand::Constant(constant) => match constant.value {
                ConstantValue::Integer(length) => Some(Length::Constant(length)),
                _ => None,
            },
            Operand::Copy(place) if place.projections.is_empty() => {
                if !writes(self.body, &self.counted.blocks, place.local) {
                    return Some(Length::Invariant(place.local));
                }
                match self.definition(place.local, at)?.0 {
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
fn dominates(body: &Body<'_>, first: usize, then: usize) -> bool {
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

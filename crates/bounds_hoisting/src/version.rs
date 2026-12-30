//! Versions one counted loop: adds a copy of it without the hoisted checks, and a block before
//! both that makes those checks once and picks the copy when they all pass.

use crate::affine::{Affine, Factor, Term};
use crate::loops::{CountedLoop, for_each_target, statement_writes};
use crate::values::{Hoisted, Length, Range, overflow_flag};
use mir::{
    BinaryOperator, BlockId, Body, Check, Constant, ConstantValue, Local, LocalKind, Operand,
    Place, Rvalue, Statement, StatementKind, Terminator, TerminatorKind, UnaryOperator,
};
use source::Span;
use types::{Primitive, Type, TypeKind};

/// Rewrites `body` so control enters `counted` through a new block that tests the `hoisted`
/// checks for every pass at once, given the `ranges` of the counters of the loops inside it. It
/// goes to a copy of the loop without them when they all pass, or to the loop as it was when one
/// does not.
///
/// Adds the copy's headers, and the copies of headers already in `done`, to `done`, with the
/// loop's own header, so no loop is versioned twice. Adds the loop's own header to `keeping`, the
/// loops that keep checks a copy of them lacks, with the copies of headers already there. A copied
/// `simd` header keeps its mark.
pub(crate) fn version<'db>(
    db: &'db dyn salsa::Database,
    body: &mut Body<'db>,
    counted: &CountedLoop<'db>,
    (hoisted, ranges): (&[Hoisted], &[Range]),
    [done, keeping]: [&mut Vec<usize>; 2],
) {
    let first = body.blocks.len();
    let copy_of = |block: usize| {
        counted
            .blocks
            .iter()
            .position(|&member| member == block)
            .map(|position| first + position)
    };
    let Some(fast_header) = copy_of(counted.header) else {
        return;
    };
    let checks: Vec<usize> = hoisted.iter().map(|check| check.block).collect();
    let computed: Vec<Local> = hoisted
        .iter()
        .flat_map(|check| check.computed.iter().copied())
        .collect();
    for &block in &counted.blocks {
        let mut copy = body.blocks[block].clone();
        for_each_target(&mut copy.terminator.kind, &mut |target| {
            if let Some(copied) = copy_of(target.index()) {
                *target = BlockId::new(copied);
            }
        });
        let removed = checks.contains(&block)
            || overflow_checked(&copy.statements, &copy.terminator.kind, &computed);
        if let (true, TerminatorKind::Assert { target, .. }) = (removed, &copy.terminator.kind) {
            copy.terminator.kind = TerminatorKind::Goto(*target);
        }
        body.blocks.push(copy);
    }
    for (position, &block) in counted.blocks.iter().enumerate() {
        if body.vectorized.contains(&BlockId::new(block)) {
            body.vectorized.push(BlockId::new(first + position));
        }
        let marks: Vec<Place> = body
            .unit_strides
            .iter()
            .filter(|(marked, _)| marked.index() == block)
            .map(|(_, place)| place.clone())
            .collect();
        for place in marks {
            body.unit_strides
                .push((BlockId::new(first + position), place));
        }
        if block == counted.header || done.contains(&block) {
            done.push(first + position);
        }
        if keeping.contains(&block) {
            keeping.push(first + position);
        }
    }
    done.push(counted.header);
    keeping.push(counted.header);

    let span = body.blocks[counted.header].terminator.span;
    let int = body.locals[counted.counter.index()].ty;
    let mut checker = PreCheck {
        body,
        ranges,
        statements: Vec::new(),
        int,
        boolean: Type::new(db, TypeKind::Primitive(Primitive::Bool)),
        span,
    };
    let fast = checker.all(counted, hoisted);
    let PreCheck { statements, .. } = checker;
    let pre_check = body.push_block(Terminator {
        kind: TerminatorKind::Branch {
            condition: fast,
            then: BlockId::new(fast_header),
            otherwise: BlockId::new(counted.header),
        },
        span,
    });
    body.blocks[pre_check.index()].statements = statements;
    for &entry in &counted.entries {
        for_each_target(&mut body.blocks[entry].terminator.kind, &mut |target| {
            if target.index() == counted.header {
                *target = pre_check;
            }
        });
    }
}

/// Whether a block of `statements` ending in `terminator` ends in the overflow check of one of
/// the `computed` locals: `condition = Not(copy t.1); assert(copy condition, no overflow)`.
fn overflow_checked(
    statements: &[Statement<'_>],
    terminator: &TerminatorKind<'_>,
    computed: &[Local],
) -> bool {
    let TerminatorKind::Assert {
        condition: Operand::Copy(condition),
        check: Check::NoOverflow(_),
        ..
    } = terminator
    else {
        return false;
    };
    let last = statements
        .iter()
        .rev()
        .find(|statement| statement_writes(&statement.kind, condition.local));
    matches!(
        last.map(|statement| &statement.kind),
        Some(StatementKind::Assign(place, rvalue))
            if place == condition
                && overflow_flag(rvalue).is_some_and(|flag| computed.contains(&flag))
    )
}

/// The longest dimension a loop whose index steps drop their overflow checks may index: far
/// below `i64::MAX`, so the counter, the index and every step between them, each within
/// 2³² of the index (the `values` module), stay inside `i64`.
const LARGEST_LENGTH: i128 = 1 << 62;

/// Builds the statements of the block that makes a loop's hoisted checks before it.
struct PreCheck<'b, 'db> {
    /// The body, for new temporaries.
    body: &'b mut Body<'db>,
    /// The range of each inner loop's counter an index may hold.
    ranges: &'b [Range],
    /// The statements built so far.
    statements: Vec<Statement<'db>>,
    /// The type of the counter and the indices, `i64`.
    int: Type<'db>,
    /// `bool`.
    boolean: Type<'db>,
    /// The loop header's span, for the new statements.
    span: Span,
}

impl<'db> PreCheck<'_, 'db> {
    /// A `bool` that is `True` when every check of `hoisted` passes on every pass of
    /// `counted`, given its counter's value on entry, or is behind a guard that skips it.
    fn all(&mut self, counted: &CountedLoop<'db>, hoisted: &[Hoisted]) -> Operand<'db> {
        let mut all = None;
        for check in hoisted {
            let mut holds = self.holds(counted, check);
            for guard in &check.guards {
                let [left, right] = &guard.sides;
                let (left, right) = (self.length(left), self.length(right));
                let mut skipped = self.compare(guard.operator, left, right);
                if guard.expected {
                    let not = Rvalue::Unary(UnaryOperator::Not, skipped);
                    skipped = self.assign(self.boolean, not);
                }
                holds = self.compare(BinaryOperator::BitOr, skipped, holds);
            }
            all = Some(match all {
                None => holds,
                Some(earlier) => self.both(earlier, holds),
            });
        }
        all.unwrap_or(Operand::Constant(Constant {
            ty: self.boolean,
            value: ConstantValue::Bool(true),
        }))
    }

    /// A `bool` that is `True` when `check` passes on every pass of `counted`. With `r` the sum of
    /// the index's other terms and its constant, and `L` the length, the index lies in `0..L` when:
    ///
    /// - for the counter plus `r`, with the counter in `start..stop`: `start >= -r` and
    ///   `stop <= L - r`;
    /// - for a value the loop does not change plus `r`, `v + r`: `v >= -r` and `v < L - r`;
    /// - for a constant, `k`, which is not negative: `k < L`;
    /// - for the counter multiplied or taken away: the index at `start` and the one at
    ///   `stop - 1` both lie in `0..L`. It rises or falls by one step from pass to pass, so
    ///   every other lies between them. A loop of no passes may fail this, and runs as it was;
    /// - with the counter of an inner loop: the sum of the least value of each term and the sum of
    ///   the largest both lie in `0..L`. A local that multiplies a counter must not be negative,
    ///   so that the counter's first value gives the least.
    ///
    /// Each value in a sum or a product must lie within its [limit](Term::limits) and `L` within
    /// [`LARGEST_LENGTH`], or they could overflow and pass a check that fails in the loop. A
    /// value too large sends control to the loop as it was, which stops where it always did.
    fn holds(&mut self, counted: &CountedLoop<'db>, check: &Hoisted) -> Operand<'db> {
        let length = self.length(&check.length);
        let index = &check.index;
        if index.terms.is_empty() {
            let index = self.integer(index.offset);
            return self.compare(BinaryOperator::Less, index, length);
        }
        let counts = index.terms.iter().filter(|term| term.counts()).count();
        let inner = index.terms.iter().any(|term| term.is_inner());
        let lead = index
            .terms
            .iter()
            .position(|term| term.is_plain() && term.counts() == (counts > 0))
            .filter(|_| counts <= 1 && !inner);
        let mut rest = index.clone();
        let mut holds = if let Some(lead) = lead {
            let lead = rest.terms.remove(lead);
            let (first, last, operator) = match lead.factor {
                Factor::Counter => (
                    Operand::Copy(Place::from(counted.counter)),
                    counted.stop.clone(),
                    BinaryOperator::LessEqual,
                ),
                Factor::Invariant(local) | Factor::Inner(local) => {
                    let value = Operand::Copy(Place::from(local));
                    (value.clone(), value, BinaryOperator::Less)
                }
            };
            self.led(&rest, &first, last, operator, length.clone())
        } else if inner {
            self.corners(counted, index, &length)
        } else {
            self.ends(counted, index, &length)
        };
        let ends = (counts > 0 || inner) && lead.is_none();
        for term in &rest.terms {
            holds = self.within(counted, *term, holds, (ends, inner));
        }
        if check.computed.is_empty() && rest.terms.is_empty() {
            return holds;
        }
        // The overflow checks of the steps are dropped only when the index stays far from
        // `i64`'s limits, which needs a length far below them too. An array with no elements
        // may have a dimension of any length, `Array.zeros((0, 2**63 - 8))` (roadmap 1.9.1132,
        // Neon's issue #1550).
        let largest = self.integer(LARGEST_LENGTH);
        let small = self.compare(BinaryOperator::LessEqual, length, largest);
        self.both(holds, small)
    }

    /// Whether `first >= -rest` and `last operator length - rest`, where no term of `rest` holds
    /// the counter.
    fn led(
        &mut self,
        rest: &Affine,
        first: &Operand<'db>,
        last: Operand<'db>,
        operator: BinaryOperator,
        length: Operand<'db>,
    ) -> Operand<'db> {
        let low = self.integer(-rest.offset);
        let low = self.sum(low, &rest.terms, true, first);
        let above = self.compare(BinaryOperator::GreaterEqual, first.clone(), low);
        let offset = self.integer(rest.offset);
        let limit = self.binary(BinaryOperator::Subtract, length, offset);
        let limit = self.sum(limit, &rest.terms, true, first);
        let below = self.compare(operator, last, limit);
        self.both(above, below)
    }

    /// Whether `index` lies in `0..length` on the first pass of `counted` and on its last.
    fn ends(
        &mut self,
        counted: &CountedLoop<'db>,
        index: &Affine,
        length: &Operand<'db>,
    ) -> Operand<'db> {
        let [first, last] = self.counter_ends(counted, Factor::Counter);
        let [first, last] = [first, last].map(|counter| {
            let offset = self.integer(index.offset);
            let index = self.sum(offset, &index.terms, false, &counter);
            let zero = self.integer(0);
            let above = self.compare(BinaryOperator::GreaterEqual, index.clone(), zero);
            let below = self.compare(BinaryOperator::Less, index, length.clone());
            self.both(above, below)
        });
        self.both(first, last)
    }

    /// Whether `index`, which holds the counter of a loop inside `counted`, lies in `0..length`
    /// with each counter at the end of its range that makes the index least, and with each at the
    /// other end.
    fn corners(
        &mut self,
        counted: &CountedLoop<'db>,
        index: &Affine,
        length: &Operand<'db>,
    ) -> Operand<'db> {
        let mut low_end = self.integer(index.offset);
        let mut high_end = low_end.clone();
        for &term in &index.terms {
            let [first, last] = self.counter_ends(counted, term.factor);
            let (low, high) = if term.constant > 0 {
                (first, last)
            } else {
                (last, first)
            };
            low_end = self.sum(low_end, &[term], false, &low);
            high_end = self.sum(high_end, &[term], false, &high);
        }
        let zero = self.integer(0);
        let above = self.compare(BinaryOperator::GreaterEqual, low_end, zero);
        let below = self.compare(BinaryOperator::Less, high_end, length.clone());
        self.both(above, below)
    }

    /// The values of `factor`, the counter of `counted` or of a loop inside it, on the first pass
    /// and on the last. A local the loop does not change is the same on both.
    fn counter_ends(&mut self, counted: &CountedLoop<'db>, factor: Factor) -> [Operand<'db>; 2] {
        let value_of = |local: Local| Operand::Copy(Place::from(local));
        let ranges = self.ranges;
        let (first, stop) = match factor {
            Factor::Counter => (value_of(counted.counter), counted.stop.clone()),
            Factor::Invariant(local) => return [value_of(local), value_of(local)],
            Factor::Inner(local) => match ranges.iter().find(|range| range.counter == local) {
                Some(range) => (self.length(&range.start), self.length(&range.stop)),
                // No range: ends past every limit, so that the loop runs as it was.
                None => return [i64::MIN, i64::MAX].map(|end| self.integer(i128::from(end))),
            },
        };
        let one = self.integer(1);
        [first, self.binary(BinaryOperator::Subtract, stop, one)]
    }

    /// `value` plus each of `terms`, or less each when `negated`, with `counter` for a counter.
    fn sum(
        &mut self,
        value: Operand<'db>,
        terms: &[Term],
        negated: bool,
        counter: &Operand<'db>,
    ) -> Operand<'db> {
        terms.iter().fold(value, |value, term| {
            let mut product = match term.factor {
                Factor::Counter | Factor::Inner(_) => counter.clone(),
                Factor::Invariant(local) => Operand::Copy(Place::from(local)),
            };
            if let Some(times) = term.times {
                let times = Operand::Copy(Place::from(times));
                product = self.binary(BinaryOperator::Multiply, product, times);
            }
            if term.constant.abs() != 1 {
                let constant = self.integer(term.constant.abs());
                product = self.binary(BinaryOperator::Multiply, product, constant);
            }
            let operator = if (term.constant < 0) == negated {
                BinaryOperator::Add
            } else {
                BinaryOperator::Subtract
            };
            self.binary(operator, value, product)
        })
    }

    /// Whether `holds`, and every value of `term` lies within its limit. The counter's ends are
    /// tested when `ends` says that the index is computed at them, and a local that multiplies it
    /// must not be negative when `rises` says so.
    fn within(
        &mut self,
        counted: &CountedLoop<'db>,
        term: Term,
        mut holds: Operand<'db>,
        (ends, rises): (bool, bool),
    ) -> Operand<'db> {
        let (first_limit, second_limit) = term.limits();
        let mut bound = |checker: &mut Self, value: Operand<'db>, operator, limit| {
            let limit = checker.integer(limit);
            let inside = checker.compare(operator, value, limit);
            holds = checker.both(holds.clone(), inside);
        };
        match term.factor {
            Factor::Counter | Factor::Inner(_) if ends => {
                let [first, last] = self.counter_ends(counted, term.factor);
                bound(self, first, BinaryOperator::GreaterEqual, -first_limit);
                bound(self, last, BinaryOperator::LessEqual, first_limit);
            }
            Factor::Counter | Factor::Inner(_) => {}
            Factor::Invariant(local) => {
                let value = Operand::Copy(Place::from(local));
                bound(
                    self,
                    value.clone(),
                    BinaryOperator::GreaterEqual,
                    -first_limit,
                );
                bound(self, value, BinaryOperator::LessEqual, first_limit);
            }
        }
        if let Some(times) = term.times {
            let value = Operand::Copy(Place::from(times));
            let least = if rises { 0 } else { -second_limit };
            bound(self, value.clone(), BinaryOperator::GreaterEqual, least);
            bound(self, value, BinaryOperator::LessEqual, second_limit);
        }
        holds
    }

    /// `left operator right`, an `i64`.
    fn binary(
        &mut self,
        operator: BinaryOperator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Operand<'db> {
        self.assign(self.int, Rvalue::Binary(operator, left, right))
    }

    /// `left operator right`, a `bool`.
    fn compare(
        &mut self,
        operator: BinaryOperator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Operand<'db> {
        self.assign(self.boolean, Rvalue::Binary(operator, left, right))
    }

    /// Whether `left` and `right` both hold.
    fn both(&mut self, left: Operand<'db>, right: Operand<'db>) -> Operand<'db> {
        self.compare(BinaryOperator::BitAnd, left, right)
    }

    /// The length `length` as an operand, read into a temporary when it is an array's.
    fn length(&mut self, length: &Length) -> Operand<'db> {
        match length {
            Length::Constant(value) => self.integer(*value),
            Length::Invariant(local) => Operand::Copy(Place::from(*local)),
            Length::Read(array, dimension) => {
                self.assign(self.int, Rvalue::Length(array.clone(), *dimension))
            }
        }
    }

    /// The `i64` constant `value`.
    fn integer(&self, value: i128) -> Operand<'db> {
        Operand::Constant(Constant::integer(self.int, value))
    }

    /// The value of `rvalue`, of type `ty`: a new temporary's, or the one an earlier statement
    /// of the block gave the same `rvalue` to, since the block changes nothing any of them reads.
    /// Checks of one loop often share lengths and limits.
    fn assign(&mut self, ty: Type<'db>, rvalue: Rvalue<'db>) -> Operand<'db> {
        let earlier = self
            .statements
            .iter()
            .find_map(|statement| match &statement.kind {
                StatementKind::Assign(place, assigned) if *assigned == rvalue => {
                    Some(place.clone())
                }
                _ => None,
            });
        if let Some(place) = earlier {
            return Operand::Copy(place);
        }
        let local = self.body.push_local(ty, LocalKind::Temporary, self.span);
        self.statements.push(Statement {
            kind: StatementKind::Assign(Place::from(local), rvalue),
            span: self.span,
        });
        Operand::Copy(Place::from(local))
    }
}

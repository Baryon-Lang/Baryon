//! The smallest or largest element of a whole-array expression without storing it (decision
//! 0041, amended): `abs(a - b).max()` of floats or integers.
//!
//! Lowering writes `e.max()` as `t = e`, a call of [`Builtin::Max`](mir::Builtin::Max) on `t`,
//! and a drop of `t`, the shape the `summed` module finds. The expression is expanded with the
//! same length checks and broadcasting as any other, and an empty result panics as an empty
//! array does.
//!
//! Integers narrower than 64 bits are compared one at a time with the best so far, a loop that
//! becomes vector instructions. For floats that loop cannot, since a NaN and the sign of a zero
//! make the answer depend on the order, and for 64-bit integers it is slow. So each row of those
//! is written a run of at most [`RUN`] at a time into a buffer, and [`LANES`] running bests share
//! the buffer's values. Only where the order matters, after a NaN or when the answer is a zero,
//! are floats scanned one by one. The elements are taken in row-major order, and one replaces the
//! best only when it is better or a NaN, as lowering's own scan does, so the bits are the stored
//! array's.
//!
//! Cost: one pass over the operands, and no memory but the buffer.

use super::Expander;
use super::summed::Summed;
use crate::leaves::ArrayLeaf;
use mir::{
    BinaryOperator, BlockId, Check, Constant, Elementwise, Local, Operand, Place, Projection,
    Rvalue, TerminatorKind,
};
use types::{Primitive, Type, TypeKind};

/// The most elements the buffer takes at a time: its length.
const RUN: i128 = super::summed::LEAF as i128;

/// How many running bests a search of the buffer keeps.
const LANES: i128 = 4;

/// The number of values below which the buffer is only scanned one by one.
const SHORT: i128 = 8;

/// The locals and the comparison a one-pass extreme works with.
struct Scan<'db> {
    /// The best element so far.
    best: Local,
    /// The `Fixed` vector a run of values is written into.
    buffer: Local,
    /// `Less` for the smallest, `Greater` for the largest.
    test: BinaryOperator,
    /// The type of the elements.
    element: Type<'db>,
}

/// An operand that copies `local`.
fn copy<'db>(local: Local) -> Operand<'db> {
    Operand::Copy(Place::from(local))
}

impl<'db> Scan<'db> {
    /// The value at `index` of the buffer.
    fn value(&self, index: Local) -> Operand<'db> {
        Operand::Copy(Place::from(self.buffer).project(Projection::Index(vec![index])))
    }
}

impl<'db> Expander<'_, '_, 'db> {
    /// Writes the extreme element of `tree`, whose array leaves are `leaves`, into the
    /// destination of the call `summed` found; `test` is `Less` for the smallest and `Greater`
    /// for the largest.
    pub(super) fn extreme(
        mut self,
        tree: &Elementwise<'db>,
        leaves: &[ArrayLeaf<'db>],
        (summed, test): (&Summed<'db>, BinaryOperator),
    ) {
        let (broadcast, lengths) = self.sum_lengths(tree);
        self.not_empty(&lengths, summed);
        let scan = Scan {
            best: self.local(summed.element),
            buffer: self.local(summed.buffer),
            test,
            element: summed.element,
        };
        if let Some(worst) = worst(self.db, summed.element, test) {
            self.assign(Place::from(scan.best), Rvalue::Use(worst));
        }
        let narrow = matches!(
            summed.element.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(integer)) if integer.bits() < 64
        );
        self.versioned(&broadcast, |this, scaled| {
            let Some((last, outer)) = lengths.split_last() else {
                return;
            };
            if narrow {
                return this.loop_nest(&lengths, |this, indices| {
                    let (value, ty) = this.element(tree, leaves, indices, (&broadcast, scaled));
                    let value = this.convert(value, ty, scan.element);
                    this.keep(test, scan.best, &value);
                });
            }
            this.loop_nest(outer, |this, indices| {
                this.runs(&scan, last, |this, column| {
                    let mut all = indices.to_vec();
                    all.push(column);
                    let (value, ty) = this.element(tree, leaves, &all, (&broadcast, scaled));
                    this.convert(value, ty, scan.element)
                });
            });
        });
        self.assign(summed.destination.clone(), Rvalue::Use(copy(scan.best)));
        self.end_sum(leaves, summed);
    }

    /// Panics, through a [`Check::NotEmpty`] reported at the call, when any of `lengths` is 0.
    fn not_empty(&mut self, lengths: &[Operand<'db>], summed: &Summed<'db>) {
        let outer = std::mem::replace(&mut self.span, summed.span);
        for length in lengths {
            let holds = self.local(self.bool());
            let some = Rvalue::Binary(BinaryOperator::Greater, length.clone(), self.constant(0));
            self.assign(Place::from(holds), some);
            let next = self.new_block();
            let check = TerminatorKind::Assert {
                condition: copy(holds),
                check: Check::NotEmpty { list: false },
                target: next,
            };
            self.finish(check, next);
        }
        self.span = outer;
    }

    /// Takes one row of `length` values into the best element of `scan`, `value` giving the
    /// value in each column, a run of at most [`RUN`] at a time.
    fn runs(
        &mut self,
        scan: &Scan<'db>,
        length: &Operand<'db>,
        value: impl FnOnce(&mut Self, Local) -> Operand<'db>,
    ) {
        let column = self.local(self.i64);
        let (header, exit) = self.open_loop(column, length.clone());
        let run = self.local(self.i64);
        let rest = Rvalue::Binary(BinaryOperator::Subtract, length.clone(), copy(column));
        self.assign(Place::from(run), rest);
        let longer = self.compared(BinaryOperator::Greater, copy(run), self.constant(RUN));
        let (cut, fill) = (self.new_block(), self.new_block());
        self.branch(copy(longer), (cut, fill), cut);
        self.assign(Place::from(run), Rvalue::Use(self.constant(RUN)));
        self.finish(TerminatorKind::Goto(fill), fill);
        self.loop_nest(&[copy(run)], |this, step| {
            let at = this.local(this.i64);
            let sum = Rvalue::Binary(BinaryOperator::Add, copy(column), copy(step[0]));
            this.assign(Place::from(at), sum);
            let element = value(this, at);
            let place = Place::from(scan.buffer).project(Projection::Index(step.to_vec()));
            this.assign(place, Rvalue::Use(element));
        });

        self.search(scan, run);
        let sum = Rvalue::Binary(BinaryOperator::Add, copy(column), copy(run));
        self.assign(Place::from(column), sum);
        self.finish(TerminatorKind::Goto(header), exit);
    }

    /// Takes the first `run` values of the buffer into the best element of `scan`.
    ///
    /// Each of [`LANES`] running bests takes every fourth value, so four comparisons need not
    /// wait for each other, and the best of the four is the answer unless there was a NaN, or it
    /// is a zero that the best was not: then the order matters, and the values are scanned one by
    /// one. So are fewer than [`SHORT`], the quickest for so few.
    fn search(&mut self, scan: &Scan<'db>, run: Local) {
        let (one_by_one, wide, next) = (self.new_block(), self.new_block(), self.new_block());
        let few = self.compared(BinaryOperator::Less, copy(run), self.constant(SHORT));
        self.branch(copy(few), (one_by_one, wide), wide);
        let lanes: Vec<Local> = (0..LANES).map(|_| self.local(scan.element)).collect();
        for &lane in &lanes {
            self.assign(Place::from(lane), Rvalue::Use(copy(scan.best)));
        }
        let groups = self.local(self.i64);
        let count = Rvalue::Binary(BinaryOperator::ShiftRight, copy(run), self.constant(2));
        self.assign(Place::from(groups), count);
        self.loop_nest(&[copy(groups)], |this, group| {
            let first = this.local(this.i64);
            let start = Rvalue::Binary(
                BinaryOperator::Multiply,
                copy(group[0]),
                this.constant(LANES),
            );
            this.assign(Place::from(first), start);
            for (&lane, offset) in lanes.iter().zip(0..) {
                let at = this.local(this.i64);
                let sum = Rvalue::Binary(BinaryOperator::Add, copy(first), this.constant(offset));
                this.assign(Place::from(at), sum);
                this.keep(scan.test, lane, &scan.value(at));
            }
        });
        // The values past the last whole group.
        let (whole, rest) = (self.local(self.i64), self.local(self.i64));
        let taken = Rvalue::Binary(BinaryOperator::Multiply, copy(groups), self.constant(LANES));
        self.assign(Place::from(whole), taken);
        let left = Rvalue::Binary(BinaryOperator::Subtract, copy(run), copy(whole));
        self.assign(Place::from(rest), left);
        self.loop_nest(&[copy(rest)], |this, step| {
            let at = this.local(this.i64);
            let sum = Rvalue::Binary(BinaryOperator::Add, copy(whole), copy(step[0]));
            this.assign(Place::from(at), sum);
            this.keep(scan.test, lanes[0], &scan.value(at));
        });
        for &lane in &lanes[1..] {
            self.keep(scan.test, lanes[0], &copy(lane));
        }

        if !is_float(self.db, scan.element) {
            self.assign(Place::from(scan.best), Rvalue::Use(copy(lanes[0])));
            self.finish(TerminatorKind::Goto(next), one_by_one);
            return self.scan(scan, run, next);
        }
        let ordered = self.local(self.bool());
        let zero = || Operand::Constant(Constant::float(scan.element, 0.0));
        let now = self.compared(BinaryOperator::Equal, copy(lanes[0]), zero());
        let before = self.compared(BinaryOperator::NotEqual, copy(scan.best), zero());
        let both = Rvalue::Binary(BinaryOperator::BitAnd, copy(now), copy(before));
        self.assign(Place::from(ordered), both);
        self.loop_nest(&[copy(run)], |this, step| {
            // `x != x` holds only for NaN.
            let value = scan.value(step[0]);
            let missing = this.compared(BinaryOperator::NotEqual, value.clone(), value);
            let either = Rvalue::Binary(BinaryOperator::BitOr, copy(ordered), copy(missing));
            this.assign(Place::from(ordered), either);
        });
        let take = self.new_block();
        self.branch(copy(ordered), (one_by_one, take), take);
        self.assign(Place::from(scan.best), Rvalue::Use(copy(lanes[0])));
        self.finish(TerminatorKind::Goto(next), one_by_one);
        self.scan(scan, run, next);
    }

    /// Takes the first `run` values of the buffer into the best element of `scan` one by one, and
    /// continues with `next`.
    fn scan(&mut self, scan: &Scan<'db>, run: Local, next: BlockId) {
        let float = is_float(self.db, scan.element);
        self.loop_nest(&[copy(run)], |this, step| {
            let value = scan.value(step[0]);
            let mut replaces = this.compared(scan.test, value.clone(), copy(scan.best));
            if float {
                let missing = this.compared(BinaryOperator::NotEqual, value.clone(), value.clone());
                let either = this.local(this.bool());
                let both = Rvalue::Binary(BinaryOperator::BitOr, copy(replaces), copy(missing));
                this.assign(Place::from(either), both);
                replaces = either;
            }
            let (replace, join) = (this.new_block(), this.new_block());
            this.branch(copy(replaces), (replace, join), replace);
            this.assign(Place::from(scan.best), Rvalue::Use(value));
            this.finish(TerminatorKind::Goto(join), join);
        });
        self.finish(TerminatorKind::Goto(next), next);
    }

    /// Replaces `best` with `value` when it is better, as `test` compares; never with a NaN.
    fn keep(&mut self, test: BinaryOperator, best: Local, value: &Operand<'db>) {
        let better = self.compared(test, value.clone(), copy(best));
        let (replace, join) = (self.new_block(), self.new_block());
        self.branch(copy(better), (replace, join), replace);
        self.assign(Place::from(best), Rvalue::Use(value.clone()));
        self.finish(TerminatorKind::Goto(join), join);
    }

    /// A new `bool` local that holds `left operator right`.
    fn compared(
        &mut self,
        operator: BinaryOperator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Local {
        let holds = self.local(self.bool());
        self.assign(Place::from(holds), Rvalue::Binary(operator, left, right));
        holds
    }
}

/// Whether `ty` is a float type.
fn is_float<'db>(db: &'db dyn salsa::Database, ty: Type<'db>) -> bool {
    matches!(ty.kind(db), TypeKind::Primitive(Primitive::Float(_)))
}

/// The value of the number type `ty` that no other loses to under `test`, where the scan
/// starts: infinity or the type's largest number for `Less`, and minus infinity or its smallest
/// for `Greater`. An array of nothing else gives it, which is its extreme too. `None` when `ty`
/// is neither a float nor an integer.
fn worst<'db>(
    db: &'db dyn salsa::Database,
    ty: Type<'db>,
    test: BinaryOperator,
) -> Option<Operand<'db>> {
    let smallest = test == BinaryOperator::Less;
    let constant = match ty.kind(db) {
        TypeKind::Primitive(Primitive::Float(_)) => {
            let infinity = if smallest {
                f64::INFINITY
            } else {
                f64::NEG_INFINITY
            };
            Constant::float(ty, infinity)
        }
        TypeKind::Primitive(Primitive::Integer(integer)) => {
            let (low, high) = if integer.is_signed() {
                let half = 1_i128 << (integer.bits() - 1);
                (-half, half - 1)
            } else {
                (0, (1_i128 << integer.bits()) - 1)
            };
            Constant::integer(ty, if smallest { high } else { low })
        }
        _ => return None,
    };
    Some(Operand::Constant(constant))
}

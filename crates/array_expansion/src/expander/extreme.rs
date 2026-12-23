//! The smallest or largest element of a whole-array expression without storing it (decision
//! 0041, amended): `abs(a - b).max()` of floats or integers.
//!
//! Lowering writes `e.max()` as `t = e`, a call of [`Builtin::Max`](mir::Builtin::Max) on `t`,
//! and a drop of `t`, the shape the `summed` module finds. The expression is expanded with the
//! same length checks and broadcasting as any other, and an empty result panics as an empty
//! array does. Each row is then written a run of at most [`RUN`] elements at a time into a
//! buffer, and the buffer is taken into the best element so far in two steps: a loop without a
//! branch, which becomes vector instructions, asks whether any element would replace the best,
//! and only then are they compared one by one. The elements are taken in row-major order, and
//! one replaces the best only when it is better or a NaN, as lowering's own scan does, so the
//! bits are the stored array's.
//!
//! Cost: one pass over the operands, and no memory but the buffer.

use super::Expander;
use super::summed::Summed;
use crate::leaves::ArrayLeaf;
use mir::{
    BinaryOperator, Check, Constant, ConstantValue, Elementwise, Local, Operand, Place, Projection,
    Rvalue, TerminatorKind,
};
use types::{Primitive, Type, TypeKind};

/// The most elements the buffer takes at a time: its length.
const RUN: i128 = super::summed::LEAF as i128;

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
        self.versioned(&broadcast, |this, scaled| {
            let Some((last, outer)) = lengths.split_last() else {
                return;
            };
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
        let slot = |step: &[Local]| {
            Operand::Copy(Place::from(scan.buffer).project(Projection::Index(step.to_vec())))
        };
        self.loop_nest(&[copy(run)], |this, step| {
            let at = this.local(this.i64);
            let sum = Rvalue::Binary(BinaryOperator::Add, copy(column), copy(step[0]));
            this.assign(Place::from(at), sum);
            let element = value(this, at);
            let place = Place::from(scan.buffer).project(Projection::Index(step.to_vec()));
            this.assign(place, Rvalue::Use(element));
        });

        let any = self.local(self.bool());
        let no = Constant {
            ty: self.bool(),
            value: ConstantValue::Bool(false),
        };
        self.assign(Place::from(any), Rvalue::Use(Operand::Constant(no)));
        self.loop_nest(&[copy(run)], |this, step| {
            let better = this.replaces(scan, &slot(step));
            let either = Rvalue::Binary(BinaryOperator::BitOr, copy(any), copy(better));
            this.assign(Place::from(any), either);
        });
        let (search, next) = (self.new_block(), self.new_block());
        self.branch(copy(any), (search, next), search);
        self.loop_nest(&[copy(run)], |this, step| {
            let better = this.replaces(scan, &slot(step));
            let (keep, join) = (this.new_block(), this.new_block());
            this.branch(copy(better), (keep, join), keep);
            this.assign(Place::from(scan.best), Rvalue::Use(slot(step)));
            this.finish(TerminatorKind::Goto(join), join);
        });
        self.finish(TerminatorKind::Goto(next), next);
        let sum = Rvalue::Binary(BinaryOperator::Add, copy(column), copy(run));
        self.assign(Place::from(column), sum);
        self.finish(TerminatorKind::Goto(header), exit);
    }

    /// A `bool` local that says whether `value` replaces the best element of `scan`: it is
    /// better, or a NaN.
    fn replaces(&mut self, scan: &Scan<'db>, value: &Operand<'db>) -> Local {
        let better = self.compared(scan.test, value.clone(), copy(scan.best));
        if !is_float(self.db, scan.element) {
            return better;
        }
        // `x != x` holds only for NaN.
        let missing = self.compared(BinaryOperator::NotEqual, value.clone(), value.clone());
        let either = self.local(self.bool());
        let both = Rvalue::Binary(BinaryOperator::BitOr, copy(better), copy(missing));
        self.assign(Place::from(either), both);
        either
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

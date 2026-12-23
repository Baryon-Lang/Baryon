//! The steps of CPython 3.12's float `sum`, which carries the rounding error of each `+` beside
//! the total (Neumaier's sum): shared by the sum of a list (`reductions`) and of a generator
//! (`generators`), whose loops differ.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, Local, MathFunction, Operand, Place, Rvalue, TerminatorKind};
use syntax::NodeId;
use types::Type;

impl<'db> Builder<'db> {
    /// `total += value()` when the list of `length` elements is not empty: the first element
    /// added to the start, plainly.
    pub(crate) fn add_first(
        &mut self,
        total: Local,
        length: &Operand<'db>,
        value: &mut dyn FnMut(&mut Self) -> Operand<'db>,
        node: NodeId,
    ) {
        let int = self.int_type();
        let some = self.temporary(self.boolean_type(), node);
        self.assign(
            Place::from(some),
            Rvalue::Binary(
                BinaryOperator::Greater,
                length.clone(),
                Operand::Constant(Constant::integer(int, 0)),
            ),
            node,
        );
        let (add, join) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(some)), (add, join), node);
        self.start(add);
        let value = value(self);
        self.assign(
            Place::from(total),
            Rvalue::Binary(
                BinaryOperator::Add,
                Operand::Copy(Place::from(total)),
                value,
            ),
            node,
        );
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
    }

    /// One step of Neumaier's sum, of floats of type `ty`: `t = total + value`; the rounding
    /// error of that `+`, found from whichever of the two is larger in magnitude, is added to
    /// `compensation`; then `total = t`.
    pub(crate) fn neumaier_step(
        &mut self,
        (total, compensation): (Local, Local),
        value: Operand<'db>,
        ty: Type<'db>,
        node: NodeId,
    ) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let x = self.temporary(ty, node);
        self.assign(Place::from(x), Rvalue::Use(value), node);
        let sum = self.temporary(ty, node);
        self.assign(
            Place::from(sum),
            Rvalue::Binary(BinaryOperator::Add, copy(total), copy(x)),
            node,
        );
        let (total_size, value_size) = (self.temporary(ty, node), self.temporary(ty, node));
        self.math_call(
            Place::from(total_size),
            MathFunction::Fabs,
            vec![copy(total)],
            node,
        );
        self.math_call(
            Place::from(value_size),
            MathFunction::Fabs,
            vec![copy(x)],
            node,
        );
        let larger = self.temporary(self.boolean_type(), node);
        self.assign(
            Place::from(larger),
            Rvalue::Binary(
                BinaryOperator::GreaterEqual,
                copy(total_size),
                copy(value_size),
            ),
            node,
        );
        let (total_larger, value_larger, join) =
            (self.new_block(), self.new_block(), self.new_block());
        self.branch(copy(larger), (total_larger, value_larger), node);
        for (block, (big, small)) in [(total_larger, (total, x)), (value_larger, (x, total))] {
            self.start(block);
            // The error of `big + small` is `(big - sum) + small`, exactly, when `big` is the
            // larger in magnitude.
            let error = self.temporary(ty, node);
            self.assign(
                Place::from(error),
                Rvalue::Binary(BinaryOperator::Subtract, copy(big), copy(sum)),
                node,
            );
            self.assign(
                Place::from(error),
                Rvalue::Binary(BinaryOperator::Add, copy(error), copy(small)),
                node,
            );
            self.assign(
                Place::from(compensation),
                Rvalue::Binary(BinaryOperator::Add, copy(compensation), copy(error)),
                node,
            );
            self.terminate(TerminatorKind::Goto(join), node);
        }
        self.start(join);
        self.assign(Place::from(total), Rvalue::Use(copy(sum)), node);
    }

    /// `total += compensation` when the compensation is neither zero nor infinite nor NaN, as
    /// CPython ends its sum: `c - c` is zero exactly when `c` is finite.
    pub(crate) fn add_compensation(
        &mut self,
        (total, compensation): (Local, Local),
        ty: Type<'db>,
        node: NodeId,
    ) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let zero_constant = self.number_constant(ty, 0);
        let zero = || Operand::Constant(zero_constant.clone());
        let boolean = self.boolean_type();
        let (nonzero, finite) = (self.temporary(boolean, node), self.temporary(boolean, node));
        self.assign(
            Place::from(nonzero),
            Rvalue::Binary(BinaryOperator::NotEqual, copy(compensation), zero()),
            node,
        );
        let difference = self.temporary(ty, node);
        self.assign(
            Place::from(difference),
            Rvalue::Binary(
                BinaryOperator::Subtract,
                copy(compensation),
                copy(compensation),
            ),
            node,
        );
        self.assign(
            Place::from(finite),
            Rvalue::Binary(BinaryOperator::Equal, copy(difference), zero()),
            node,
        );
        self.assign(
            Place::from(finite),
            Rvalue::Binary(BinaryOperator::BitAnd, copy(finite), copy(nonzero)),
            node,
        );
        let (add, join) = (self.new_block(), self.new_block());
        self.branch(copy(finite), (add, join), node);
        self.start(add);
        self.assign(
            Place::from(total),
            Rvalue::Binary(BinaryOperator::Add, copy(total), copy(compensation)),
            node,
        );
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
    }
}

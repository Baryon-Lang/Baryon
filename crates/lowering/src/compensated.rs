//! The steps of CPython 3.12's float `sum`, which carries the rounding error of each `+` beside
//! the total (Neumaier's sum): shared by the sum of a list (`reductions`) and of a generator
//! (`generators`), whose loops differ.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Rvalue, TerminatorKind};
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
    /// error of that `+` is added to `compensation`; then `total = t`.
    ///
    /// CPython picks the larger of the two in magnitude to find the error with two operations.
    /// Knuth's `TwoSum`, used here, finds the same error, which is exact either way, with five
    /// operations and no choice. That is almost twice as fast, since a choice costs two
    /// magnitudes, a comparison and a selection. The bits are the same but where a total is
    /// exactly the largest finite float: `TwoSum` may overflow there and lose the compensation
    /// (Boldo, Graillat and Muller, "On the robustness of the 2Sum and `Fast2Sum` algorithms").
    pub(crate) fn neumaier_step(
        &mut self,
        (total, compensation): (Local, Local),
        value: Operand<'db>,
        ty: Type<'db>,
        node: NodeId,
    ) {
        let x = self.held_float(Rvalue::Use(value), ty, node);
        let sum = self.combined(BinaryOperator::Add, (total, x), ty, node);
        // The part of `x` that reached the sum, then the part of `total` that did.
        let x_kept = self.combined(BinaryOperator::Subtract, (sum, total), ty, node);
        let total_kept = self.combined(BinaryOperator::Subtract, (sum, x_kept), ty, node);
        let total_lost = self.combined(BinaryOperator::Subtract, (total, total_kept), ty, node);
        let x_lost = self.combined(BinaryOperator::Subtract, (x, x_kept), ty, node);
        let lost = self.combined(BinaryOperator::Add, (total_lost, x_lost), ty, node);
        let compensated = self.combined(BinaryOperator::Add, (compensation, lost), ty, node);
        for (place, local) in [(compensation, compensated), (total, sum)] {
            let value = Rvalue::Use(Operand::Copy(Place::from(local)));
            self.assign(Place::from(place), value, node);
        }
    }

    /// A new temporary holding `left operator right`, floats of type `ty`.
    fn combined(
        &mut self,
        operator: BinaryOperator,
        (left, right): (Local, Local),
        ty: Type<'db>,
        node: NodeId,
    ) -> Local {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        self.held_float(Rvalue::Binary(operator, copy(left), copy(right)), ty, node)
    }

    /// A new temporary of the float type `ty` holding `value`.
    fn held_float(&mut self, value: Rvalue<'db>, ty: Type<'db>, node: NodeId) -> Local {
        let held = self.temporary(ty, node);
        self.assign(Place::from(held), value, node);
        held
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

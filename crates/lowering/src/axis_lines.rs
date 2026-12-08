//! A float sum along one axis in `NumPy`'s order for any layout in memory (issue #853): `NumPy`
//! sums a line pairwise when the line is its innermost loop, the axis whose elements lie
//! closest together, and adds one element at a time otherwise. A new array's innermost axis is
//! its last, but `m.T`'s is its first, and an axis of length 1 is never a loop at all, so
//! `NumPy` sums `m.T.sum(axis=0)` and the one column of an `n × 1` array pairwise.
//!
//! [`sum_by_layout`](Builder::sum_by_layout) tests the layout when the program runs, since a
//! function's `Array` parameter may be a transposed view, and takes one of the two orders
//! [`axes`](crate::axes) describes. The test reads one stride for each dimension, so it costs
//! nothing next to the sum.

use crate::axes::Reduced;
use crate::builder::Builder;
use mir::{
    BinaryOperator, Builtin, Callee, Constant, ConstantValue, Local, Operand, Place, Projection,
    Rvalue, SliceIndex, TerminatorKind,
};
use syntax::NodeId;
use types::{Primitive, Type, TypeDb, TypeKind};

impl<'db> Builder<'db> {
    /// Sums the float elements, of type `element`, of the array of type `ty` along its one
    /// reduced axis: pairwise along each line when that axis is the innermost, else one element
    /// at a time in row-major order, as [`fold_along`](Self::fold_along) adds them.
    pub(crate) fn sum_by_layout(
        &mut self,
        reduced: &Reduced<'_, 'db>,
        (ty, element): (Type<'db>, Type<'db>),
        node: NodeId,
    ) {
        let inner = self.innermost(reduced, ty, node);
        let (pairwise, folded, end) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(inner)), (pairwise, folded), node);
        self.start(pairwise);
        self.sum_lines(reduced, element, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(folded);
        self.fold_along(reduced, element, BinaryOperator::Add, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
    }

    /// A `bool` that holds when the reduced axis is the innermost loop `NumPy` would run: every
    /// kept axis longer than 1 has a stride larger in size than the reduced axis's. A `Fixed`
    /// array is row-major, so there a kept axis's stride is larger exactly when it comes first.
    fn innermost(&mut self, reduced: &Reduced<'_, 'db>, ty: Type<'db>, node: NodeId) -> Local {
        let boolean = self.boolean_type();
        let int = self.int_type();
        let axis = reduced.axes[0];
        let array = matches!(ty.kind(self.db), TypeKind::Array { .. });
        let reduced_stride = array.then(|| self.stride_size(&reduced.source, axis, node));
        let inner = self.temporary(boolean, node);
        self.assign(Place::from(inner), Rvalue::Use(truth(self.db, true)), node);
        let one = Operand::Constant(Constant::integer(int, 1));
        for (dimension, length) in (0..).zip(reduced.lengths) {
            if dimension == axis {
                continue;
            }
            let single = self.temporary(boolean, node);
            let test = Rvalue::Binary(BinaryOperator::Equal, length.clone(), one.clone());
            self.assign(Place::from(single), test, node);
            let wider = match reduced_stride {
                Some(reduced_stride) => {
                    let kept = self.stride_size(&reduced.source, dimension, node);
                    let wider = self.temporary(boolean, node);
                    let operands = (copy(kept), copy(reduced_stride));
                    let test = Rvalue::Binary(BinaryOperator::Greater, operands.0, operands.1);
                    self.assign(Place::from(wider), test, node);
                    copy(wider)
                }
                None => truth(self.db, dimension < axis),
            };
            let either = Rvalue::Binary(BinaryOperator::BitOr, copy(single), wider);
            self.assign(Place::from(single), either, node);
            let both = Rvalue::Binary(BinaryOperator::BitAnd, copy(inner), copy(single));
            self.assign(Place::from(inner), both, node);
        }
        inner
    }

    /// The size of the stride of `dimension` of the `Array` at `source`, `|s|`, computed as
    /// `(s ^ (s >> 63)) - (s >> 63)` without a branch. A stride is never `i64::MIN`.
    fn stride_size(&mut self, source: &Place, dimension: u32, node: NodeId) -> Local {
        let int = self.int_type();
        let stride = self.temporary(int, node);
        self.assign(
            Place::from(stride),
            Rvalue::Stride(source.clone(), dimension),
            node,
        );
        let sign = self.temporary(int, node);
        let shift = Operand::Constant(Constant::integer(int, 63));
        let test = Rvalue::Binary(BinaryOperator::ShiftRight, copy(stride), shift);
        self.assign(Place::from(sign), test, node);
        let flipped = Rvalue::Binary(BinaryOperator::BitXor, copy(stride), copy(sign));
        self.assign(Place::from(stride), flipped, node);
        let size = Rvalue::Binary(BinaryOperator::Subtract, copy(stride), copy(sign));
        self.assign(Place::from(stride), size, node);
        stride
    }

    /// Sums each line along the one reduced axis by the pairwise tree, a call of
    /// [`Builtin::Sum`] on a view of the line, into its place of the result.
    fn sum_lines(&mut self, reduced: &Reduced<'_, 'db>, element: Type<'db>, node: NodeId) {
        let int = self.int_type();
        let axis = reduced.axes[0] as usize;
        let [start, step] = [0, 1].map(|value| {
            let local = self.temporary(int, node);
            let constant = Operand::Constant(Constant::integer(int, value));
            self.assign(Place::from(local), Rvalue::Use(constant), node);
            local
        });
        let length = self.temporary(int, node);
        let along = reduced.lengths[axis].clone();
        self.assign(Place::from(length), Rvalue::Use(along), node);
        let total = self.temporary(element, node);
        self.loop_nest(
            reduced.kept,
            &mut Vec::new(),
            node,
            &mut |builder, outer| {
                let mut entries: Vec<SliceIndex> =
                    outer.iter().copied().map(SliceIndex::Index).collect();
                let range = SliceIndex::Range {
                    start,
                    length,
                    step,
                };
                entries.insert(axis, range);
                let line = reduced.source.clone().project(Projection::Slice(entries));
                let next = builder.new_block();
                builder.terminate(
                    TerminatorKind::Call {
                        callee: Callee::Builtin(Builtin::Sum),
                        arguments: vec![mir::Argument::Borrow(line)],
                        destination: Place::from(total),
                        target: next,
                        error: None,
                    },
                    node,
                );
                builder.start(next);
                let total = Operand::Copy(Place::from(total));
                builder.assign(reduced.at(outer), Rvalue::Use(total), node);
            },
        );
    }
}

/// A copy of the local `local`.
fn copy<'db>(local: Local) -> Operand<'db> {
    Operand::Copy(Place::from(local))
}

/// The `bool` constant `value`.
fn truth(db: &dyn TypeDb, value: bool) -> Operand<'_> {
    Operand::Constant(Constant {
        ty: Type::new(db, TypeKind::Primitive(Primitive::Bool)),
        value: ConstantValue::Bool(value),
    })
}

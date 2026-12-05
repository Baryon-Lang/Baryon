//! Choosing elements of an `Array` of rank 2 or more with another array (roadmap 1.14.16), as
//! `NumPy` does: `a[mask]` with a mask of `a`'s shape gives a rank-1 array of the elements
//! where the mask is `True`, in row-major order, and `a[rows]` with a rank-1 mask or `i64`
//! positions, an array or a `list`, chooses along the first axis, so the result keeps `a`'s
//! rank and its other lengths. Each is a new array built by plain loops; a mask is counted
//! first, so the result is allocated once.

use crate::builder::Builder;
use mir::{Constant, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;

impl<'db> Builder<'db> {
    /// `value[index]`, with `value` an `Array` of rank 2 or more, into `place`.
    ///
    /// A mask of `value`'s rank must match its lengths in every dimension, and a rank-1 mask its
    /// first length; either panics otherwise, where `NumPy` raises `IndexError`. Each position
    /// is bounds-checked against the first length, as an index is. Cost: one allocation, one
    /// pass over the mask to count, and one copy of each chosen element.
    pub(crate) fn selection_of_rank(
        &mut self,
        place: Place,
        (value, index): (NodeId, NodeId),
        node: NodeId,
    ) {
        let (ty, from_type) = (self.ty(node), self.ty(value));
        let source = self.borrow(value);
        let lengths: Vec<Operand<'db>> = (0..self.rank(from_type))
            .map(|dimension| self.length(&source, from_type, dimension, node))
            .collect();
        let (by, by_type) = self.chooser(index);
        let by_rank = self.rank(by_type);
        let lengths_by: Vec<Operand<'db>> = (0..by_rank)
            .map(|dimension| self.length(&by, by_type, dimension, index))
            .collect();
        let result = self.temporary(ty, node);
        let mask = self.element(by_type) == self.boolean_type();
        if mask {
            for (dimension, (length, chosen)) in (0_u32..).zip(lengths.iter().zip(&lengths_by)) {
                self.same_length(dimension, length.clone(), chosen.clone(), index);
            }
        }
        if mask && by_rank > 1 {
            self.masked(result, &source, &by, &lengths, node);
        } else if mask {
            self.masked_rows(result, (&source, &by), &lengths, node);
        } else {
            self.positioned_rows(
                result,
                (&source, &by),
                (&lengths, lengths_by[0].clone()),
                index,
            );
        }
        self.assign(place, Rvalue::Use(Operand::Move(Place::from(result))), node);
    }

    /// The rows of `source` along its first axis where the rank-1 `mask` is `True`, into
    /// `result`: one loop counts them, the array is allocated with that many rows and
    /// `source`'s other `lengths`, and a second loop copies each chosen row in order.
    fn masked_rows(
        &mut self,
        result: Local,
        (source, mask): (&Place, &Place),
        lengths: &[Operand<'db>],
        node: NodeId,
    ) {
        let (int, ty) = (self.int_type(), self.local_type(result));
        let zero = || Rvalue::Use(Operand::Constant(Constant::integer(int, 0)));
        let count = self.temporary(int, node);
        self.assign(Place::from(count), zero(), node);
        self.loop_nest(&lengths[..1], &mut Vec::new(), node, &mut |builder, row| {
            builder.where_set(mask, row, node, &mut |builder| {
                builder.increment(count, node);
            });
        });
        let mut shape = lengths.to_vec();
        shape[0] = Operand::Copy(Place::from(count));
        self.assign(Place::from(result), Rvalue::NewArray(ty, shape), node);
        let next = self.temporary(int, node);
        self.assign(Place::from(next), zero(), node);
        self.loop_nest(&lengths[..1], &mut Vec::new(), node, &mut |builder, row| {
            let row = row[0];
            builder.where_set(mask, &[row], node, &mut |builder| {
                builder.copy_row(result, (source, row, next), &lengths[1..], node);
                builder.increment(next, node);
            });
        });
    }

    /// The rows of `source` at the `i64` positions in the rank-1 array `by`, in that order,
    /// into `result`, with `source`'s other lengths. `lengths` are `source`'s, and `chosen` is
    /// how many positions `by` holds. Each position is bounds-checked against the first length.
    fn positioned_rows(
        &mut self,
        result: Local,
        (source, by): (&Place, &Place),
        (lengths, chosen): (&[Operand<'db>], Operand<'db>),
        node: NodeId,
    ) {
        let ty = self.local_type(result);
        let mut shape = lengths.to_vec();
        shape[0] = chosen.clone();
        self.assign(Place::from(result), Rvalue::NewArray(ty, shape), node);
        self.loop_nest(&[chosen], &mut Vec::new(), node, &mut |builder, at| {
            let row = builder.chosen_position(by, at, &lengths[0], node);
            builder.copy_row(result, (source, row, at[0]), &lengths[1..], node);
        });
    }

    /// Copies the row `row` of `source`, whose lengths after the first are `rest`, to the row
    /// `to` of `result`.
    fn copy_row(
        &mut self,
        result: Local,
        (source, row, to): (&Place, Local, Local),
        rest: &[Operand<'db>],
        node: NodeId,
    ) {
        self.loop_nest(rest, &mut Vec::new(), node, &mut |builder, inner| {
            let mut from = vec![row];
            from.extend_from_slice(inner);
            let mut into = vec![to];
            into.extend_from_slice(inner);
            let read = Operand::Copy(source.clone().project(Projection::Index(from)));
            let at = Place::from(result).project(Projection::Index(into));
            builder.assign(at, Rvalue::Use(read), node);
        });
    }
}

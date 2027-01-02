//! Choosing elements of an `Array` of rank 2 or more with another array (roadmap 1.14.16), as
//! `NumPy` does: `a[mask]` with a mask of `a`'s shape gives a rank-1 array of the elements
//! where the mask is `True`, in row-major order, and `a[rows]` with a rank-1 mask or `i64`
//! positions, an array or a `list`, chooses along the first axis, so the result keeps `a`'s
//! rank and its other lengths. Each is a new array built by plain loops; a mask is counted
//! first, so the result is allocated once.

use crate::builder::Builder;
use mir::{Constant, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::Type;

/// What a mask or positions choose from an `Array` of rank 2 or more.
pub(crate) struct Choice<'db> {
    /// The mask or the positions.
    pub(crate) by: Place,
    /// The array's length in each dimension.
    pub(crate) lengths: Vec<Operand<'db>>,
    /// The length of `by`'s first dimension: the rows a rank-1 mask covers or the number of
    /// positions.
    pub(crate) chosen: Operand<'db>,
    /// Whether `by` is a mask of `bool`s rather than `i64` positions.
    pub(crate) masked: bool,
    /// Whether `by` has rank 1, so it chooses rows; otherwise it is a mask of the array's
    /// shape and chooses elements.
    pub(crate) rows: bool,
    /// The index expression, where a position out of bounds is reported.
    pub(crate) index: NodeId,
}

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
        if self.chooses_beside(node) {
            return self.crossed_selection(place, (value, index), node);
        }
        let (ty, from_type) = (self.ty(node), self.ty(value));
        let source = self.borrow(value);
        let choice = self.choice_of_rank(&source, from_type, index);
        let result = self.temporary(ty, node);
        self.gather(result, &source, &choice, node);
        self.assign(place, Rvalue::Use(Operand::Move(Place::from(result))), node);
    }

    /// What `index` chooses from the array at `source`, of type `ty` and rank 2 or more: the
    /// mask or positions, borrowed or built from a `list`, after checking that a mask is as long
    /// as the array in each dimension it has. A chooser that is the array at `source` or a view
    /// of it, `m[m[0, :]] = 0`, is copied first, so a store does not change it as it reads it
    /// (roadmap 1.9.94).
    pub(crate) fn choice_of_rank(
        &mut self,
        source: &Place,
        ty: Type<'db>,
        index: NodeId,
    ) -> Choice<'db> {
        let lengths: Vec<Operand<'db>> = (0..self.rank(ty))
            .map(|dimension| self.length(source, ty, dimension, index))
            .collect();
        let (mut by, by_type) = self.chooser(index);
        if by.local == source.local {
            by = self.array_copied(&by, by_type, index);
        }
        let by_rank = self.rank(by_type);
        let lengths_by: Vec<Operand<'db>> = (0..by_rank)
            .map(|dimension| self.length(&by, by_type, dimension, index))
            .collect();
        let masked = self.element(by_type) == self.boolean_type();
        if masked {
            for (dimension, (length, chosen)) in (0_u32..).zip(lengths.iter().zip(&lengths_by)) {
                self.same_length(dimension, length.clone(), chosen.clone(), index);
            }
        }
        let chosen = lengths_by
            .first()
            .cloned()
            .unwrap_or_else(|| lengths[0].clone());
        Choice {
            by,
            lengths,
            chosen,
            masked,
            rows: by_rank == 1,
            index,
        }
    }

    /// The elements or rows `choice` makes of the array at `source`, into `result`: a rank-1
    /// array of the elements a full mask chooses, or the rows a rank-1 mask or positions
    /// choose.
    pub(crate) fn gather(
        &mut self,
        result: Local,
        source: &Place,
        choice: &Choice<'db>,
        node: NodeId,
    ) {
        let lengths = &choice.lengths;
        if !choice.rows {
            self.masked(result, source, &choice.by, lengths, node);
        } else if choice.masked {
            self.masked_rows(result, (source, &choice.by), lengths, node);
        } else {
            let chosen = (lengths.as_slice(), choice.chosen.clone());
            self.positioned_rows(result, (source, &choice.by), chosen, choice.index);
        }
    }

    /// The rows of `source` along its first axis where the rank-1 `mask` is `True`, into
    /// `result`: one loop counts them, the array is allocated with that many rows and
    /// `source`'s other `lengths`, and a second loop copies each chosen row in order.
    pub(crate) fn masked_rows(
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
    pub(crate) fn positioned_rows(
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
    pub(crate) fn copy_row(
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

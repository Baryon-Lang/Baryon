//! `a.min(axis=k)` and `a.max(axis=k)` (roadmap 3.9), also along a tuple of axes: the loops
//! that [`axes`](crate::axes) calls for once the result has been made. The rule for one element is
//! that of `a.min()`: a NaN anywhere in a line gives NaN.
//!
//! - **Along the last axes** each line is one or more whole rows, so each row of floats or 64-bit
//!   integers is scanned a stretch at a time, as [`extremes`](crate::extremes) scans the rows of
//!   `a.max()` (roadmap 3.10.18), with the same bits.
//! - **Along other axes** each place of the result starts at its line's first element, and the
//!   loop nest walks the array in row-major order, comparing a row of elements with a row of
//!   results. So does every array of another element type, and a `Fixed` one, which is small.
//!   Each place is written back whether or not it changed, which leaves no branch in the loop, so
//!   the compiler compares several elements at once (roadmap 3.10.29). 64-bit integers, which it
//!   cannot compare so, and rows of a few results are stored only when they are better.
//!
//! Cost: one pass over the array, and along the last axes a second one over each stretch that
//! changes a line's best.

use crate::axes::Reduced;
use crate::builder::Builder;
use crate::extremes::SHORT;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::NodeId;

/// The comparison that replaces the best element so far, with whether the elements are floats,
/// and the locals [`Builder::keep_extreme`] works in.
type Rule = ((BinaryOperator, bool), (Local, Local, Local));

impl<'db> Builder<'db> {
    /// The `smallest` or largest element of each line of `reduced`, an array of type `ty` with
    /// elements of type `element`, into the line's place in the result.
    pub(crate) fn extreme_along(
        &mut self,
        reduced: &Reduced<'_, 'db>,
        (ty, element): (types::Type<'db>, types::Type<'db>),
        smallest: bool,
        node: NodeId,
    ) {
        let test = if smallest {
            BinaryOperator::Less
        } else {
            BinaryOperator::Greater
        };
        let rule = (test, self.is_float(element));
        let scratch = (
            self.temporary(element, node),
            self.temporary(self.boolean_type(), node),
            self.temporary(self.boolean_type(), node),
        );
        let first_axis = reduced.lengths.len() - reduced.axes.len();
        let last_axes = reduced.axes.first().map(|axis| *axis as usize) == Some(first_axis);
        if last_axes && self.has_stretches(ty, element) {
            self.extreme_of_rows(reduced, element, (rule, scratch), node);
        } else {
            self.extreme_in_order(reduced, (rule, scratch), node);
        }
    }

    /// The extreme of each line along the last axes: the best element of a line is kept beside
    /// the array, and each row is scanned a stretch at a time, as `a.max()` scans it.
    fn extreme_of_rows(
        &mut self,
        reduced: &Reduced<'_, 'db>,
        element: types::Type<'db>,
        (rule, scratch): Rule,
        node: NodeId,
    ) {
        let leading = &reduced.lengths[..reduced.kept.len()];
        let Some((row, outside)) = reduced.lengths.split_last() else {
            return;
        };
        let zero = self.zero_index(node);
        let best = self.temporary(element, node);
        self.loop_nest(leading, &mut Vec::new(), node, &mut |builder, outer| {
            let mut first = outer.to_vec();
            first.resize(reduced.lengths.len(), zero);
            let value = reduced.source.clone().project(Projection::Index(first));
            builder.assign(Place::from(best), Rvalue::Use(Operand::Copy(value)), node);
            let scan = (&reduced.source, best, rule, scratch);
            builder.loop_nest(
                outside,
                &mut outer.to_vec(),
                node,
                &mut |builder, indices| {
                    builder.extreme_of_row(scan, indices, row, node);
                },
            );
            let found = Rvalue::Use(Operand::Copy(Place::from(best)));
            builder.assign(reduced.at(outer), found, node);
        });
    }

    /// Sets each place of the result to the first element of its line, then keeps the best of
    /// every element in row-major order.
    fn extreme_in_order(
        &mut self,
        reduced: &Reduced<'_, 'db>,
        (rule, scratch): Rule,
        node: NodeId,
    ) {
        let first = self.zero_index(node);
        self.loop_nest(
            reduced.kept,
            &mut Vec::new(),
            node,
            &mut |builder, outer| {
                let mut indices = outer.to_vec();
                for &axis in reduced.axes {
                    indices.insert(axis as usize, first);
                }
                let value = reduced.source.clone().project(Projection::Index(indices));
                builder.assign(reduced.at(outer), Rvalue::Use(Operand::Copy(value)), node);
            },
        );
        let Some(row) = reduced.lengths.last() else {
            return;
        };
        if self.is_wide_integer(self.local_type(scratch.0)) {
            return self.keep_each(reduced, (rule, scratch), node);
        }
        let last = reduced.lengths.len() - 1;
        if reduced.axes.iter().any(|axis| *axis as usize == last) {
            return self.write_each(reduced, (rule, scratch), node);
        }
        let (short, long, end) = (self.new_block(), self.new_block(), self.new_block());
        let few = Operand::Constant(Constant::integer(self.int_type(), SHORT));
        let test = (BinaryOperator::Less, row.clone(), &few);
        self.branch_if(test, (short, long), node);
        self.start(short);
        self.keep_each(reduced, (rule, scratch), node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(long);
        self.write_each(reduced, (rule, scratch), node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
    }

    /// Takes every element into its place of the result, in row-major order, storing it only when
    /// it is better.
    fn keep_each(&mut self, reduced: &Reduced<'_, 'db>, (rule, scratch): Rule, node: NodeId) {
        self.loop_nest(
            reduced.lengths,
            &mut Vec::new(),
            node,
            &mut |builder, indices| {
                let best = reduced.at(&reduced.without_axes(indices));
                let value = Projection::Index(indices.to_vec());
                let value = reduced.source.clone().project(value);
                builder.keep_extreme(best, value, rule, scratch, node);
            },
        );
    }

    /// Takes every element into its place of the result, in row-major order, writing the place
    /// back whether or not it changed, so the loop holds no branch.
    fn write_each(&mut self, reduced: &Reduced<'_, 'db>, (rule, scratch): Rule, node: NodeId) {
        let kept = self.temporary(self.local_type(scratch.0), node);
        self.loop_nest(
            reduced.lengths,
            &mut Vec::new(),
            node,
            &mut |builder, indices| {
                let best = reduced.at(&reduced.without_axes(indices));
                let value = Projection::Index(indices.to_vec());
                let value = reduced.source.clone().project(value);
                let so_far = Rvalue::Use(Operand::Copy(best.clone()));
                builder.assign(Place::from(kept), so_far, node);
                builder.keep_extreme(Place::from(kept), value, rule, scratch, node);
                let kept = Rvalue::Use(Operand::Copy(Place::from(kept)));
                builder.assign(best, kept, node);
            },
        );
    }

    /// Whether `element` is a 64-bit integer type. SSE2, which every x86-64 processor has, cannot
    /// compare two of them with one instruction, as it does floats and narrower integers.
    pub(crate) fn is_wide_integer(&self, element: types::Type<'db>) -> bool {
        matches!(
            element.kind(self.db),
            types::TypeKind::Primitive(types::Primitive::Integer(integer)) if integer.bits() == 64
        )
    }
}

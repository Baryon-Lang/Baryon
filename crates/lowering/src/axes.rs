//! Reductions along one axis (roadmap 3.9): `a.sum(axis=k)`, `a.prod(axis=k)` (roadmap
//! 1.14.21), `a.min(axis=k)` and `a.max(axis=k)` on an `Array` or a `Fixed` array, and
//! `mask.any(axis=k)` and `mask.all(axis=k)` of `bool`s (roadmap 1.14.37), as loop nests, with
//! `NumPy`'s results.
//!
//! The result has the array's lengths without axis `k`, and each element reduces the line of
//! elements along `k` that passes through it. The order of the additions is `NumPy`'s, so a float
//! sum has the same bits as `numpy.sum(a, axis=k)` (chief designer, 2026-11-11):
//!
//! - Along the innermost axis in memory, each line is added in the pairwise tree of `a.sum()` by
//!   a call of [`Builtin::Sum`] on a view of the line. For one axis, which axis that is depends on
//!   the strides, so [`axis_lines`](crate::axis_lines) tests them when the program runs.
//! - Along any other axis, the result starts at 0 and the loop nest walks the array in row-major
//!   order (decision 0008), adding each element into its place in the result. That adds each line
//!   one element at a time from the first, as `NumPy` does, and reads memory in order.
//!
//! Integer sums use the second form for every axis, since integer addition is exact in any order;
//! each `+` is checked for overflow as the operator is (decision 0030). A product uses the second
//! form for every axis too, starting each place at 1: `NumPy` multiplies one element at a time
//! from the first along every axis, floats included, so the bits are its. `min` and `max` start
//! each place at the line's first element and scan the rest in row-major order with the rule of
//! `a.min()`: a NaN anywhere in a line gives NaN. A `min` or `max` along an axis of length 0
//! panics, as `NumPy`'s does, even when the result would be empty. An array of rank 1 reduces to
//! one number, as `a.sum()` does.
//!
//! A tuple of axes, `a.sum(axis=(0, 2))`, reduces along them together (roadmap 1.14.19), again
//! in `NumPy`'s order, measured against `NumPy` 2.5. The reduced axes that end at the last
//! axis with no kept axis between them span one run of memory, which the pairwise tree sums in
//! one call. When other axes are reduced too, each result starts at 0 and those sums are added
//! into it one at a time, in row-major order. When the last axis is kept, the elements are
//! added that way, as for one axis. `min` and `max` scan every element in row-major order.
//!
//! A sum along an axis of a whole-array expression, `((u - v) * (u - v)).sum(axis=0)`, is a call
//! of [`Builtin::SumAlong`] instead, which array expansion turns into these loops over the
//! expression without storing it (decision 0041, amended).
//!
//! Cost: one pass over the array, plus one call per row for a float sum along the last axis.

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Constant, Local, Operand, Place, Projection, Rvalue,
    SliceIndex, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::TypeKind;

impl<'db> Builder<'db> {
    /// `a.sum(axis)`, `a.prod(axis)`, `a.min(axis)`, `a.max(axis)`, `a.any(axis)` or
    /// `a.all(axis)`, the method `method` of `array` called with the axis argument `axis`, one axis or a tuple of them, into `place`.
    /// A tuple that names every axis reduces the whole array, as the method without an axis
    /// does.
    pub(crate) fn axis_reduction(
        &mut self,
        place: Place,
        method: &str,
        (array, axis): (NodeId, NodeId),
        node: NodeId,
    ) {
        let ty = self.ty(array);
        let rank = self.rank(ty);
        let Some(reduced) = self.axis_positions(axis, rank) else {
            return;
        };
        if reduced.len() == rank as usize {
            return match method {
                "sum" => self.array_sum(place, array, node),
                "prod" => self.array_product(place, array, node),
                "any" | "all" => {
                    let source = self.borrow(array);
                    self.truth_of(place, method == "all", (&source, ty), node);
                }
                _ => self.array_extreme(place, method == "min", array, node),
            };
        }
        let element = self.element(ty);
        if !matches!(element.kind(self.db), TypeKind::Primitive(_)) || self.is_complex(element) {
            return self.unsupported(
                node,
                &format!(
                    "`{method}` along an axis of an array whose elements are not real numbers"
                ),
            );
        }
        let source = self.borrow(array);
        let result_type = self.ty(node);
        if let (&[axis], true) = (reduced.as_slice(), method == "sum")
            && self.just_assigned_expression(&source)
        {
            return self.sum_along_expression(place, (&source, result_type), axis, node);
        }
        self.reduce_along(place, method, (&source, ty, result_type), &reduced, node);
    }

    /// The dimensions, from 0 and in order, that the axis argument `axis` names in an array of
    /// rank `rank`: one constant, or a tuple of them written out. `None`, after reporting it,
    /// when one is not a constant or names no dimension; the checker has reported both already.
    pub(crate) fn axis_positions(&mut self, axis: NodeId, rank: u32) -> Option<Vec<u32>> {
        if self.tree.kind(axis) != SyntaxKind::Tuple {
            return Some(vec![self.axis_position(axis, rank)?]);
        }
        let entries: Vec<NodeId> = self.tree.children_with(axis, Role::Item).collect();
        let mut positions = Vec::new();
        for entry in entries {
            positions.push(self.axis_position(entry, rank)?);
        }
        positions.sort_unstable();
        Some(positions)
    }

    /// The dimension, from 0, that the constant axis argument `axis` names in an array of rank
    /// `rank`, where -1 is the last. `None`, after reporting it, when it is not a constant or
    /// names no dimension; the checker has reported both already.
    pub(crate) fn axis_position(&mut self, axis: NodeId, rank: u32) -> Option<u32> {
        let Some(given) = self.constant_integer(axis) else {
            self.unsupported(axis, "an axis that is not a literal or a `Final` constant");
            return None;
        };
        let position = if given < 0 {
            given + i128::from(rank)
        } else {
            given
        };
        let found = u32::try_from(position).ok().filter(|axis| *axis < rank);
        if found.is_none() {
            self.unsupported(axis, "an axis outside the array");
        }
        found
    }

    /// The reduction `method`, as [`axis_reduction`](Self::axis_reduction) names it, along `axes`, some but not all of
    /// the dimensions of the array at `source`, in order, of type `ty` with real elements, into
    /// `place` as `result_type`, the array's type without those axes. `a.mean(axis=k)` and
    /// `a.var(axis=k)` sum through here too.
    pub(crate) fn reduce_along(
        &mut self,
        place: Place,
        method: &str,
        (source, ty, result_type): (&Place, types::Type<'db>, types::Type<'db>),
        axes: &[u32],
        node: NodeId,
    ) {
        let rank = self.rank(ty);
        let element = self.element(ty);
        let lengths: Vec<Operand<'db>> = (0..rank)
            .map(|dimension| self.length(source, ty, dimension, node))
            .collect();
        let (mut kept, mut along) = (Vec::new(), Vec::new());
        for (dimension, length) in (0..).zip(&lengths) {
            if axes.contains(&dimension) {
                along.push(length.clone());
            } else {
                kept.push(length.clone());
            }
        }
        let trailing = (0..rank)
            .rev()
            .take_while(|dimension| axes.contains(dimension))
            .count();
        let result = self.temporary(result_type, node);
        let start = if let TypeKind::Array { .. } = result_type.kind(self.db) {
            Rvalue::NewArray(result_type, kept.clone())
        } else {
            let Some(zeros) = self.filled(result_type, 0, node) else {
                return;
            };
            Rvalue::Use(zeros)
        };
        self.assign(Place::from(result), start, node);
        let reduced = Reduced {
            source: source.clone(),
            result: Place::from(result),
            lengths: &lengths,
            kept: &kept,
            axes,
        };
        match method {
            "sum" if self.is_float(element) && axes.len() == 1 => {
                self.sum_by_layout(&reduced, (ty, element), node);
            }
            "sum" if self.is_float(element) && trailing > 0 => {
                self.sum_rows(&reduced, (trailing, element), node);
            }
            "sum" => self.fold_along(&reduced, element, BinaryOperator::Add, node),
            "prod" => self.fold_along(&reduced, element, BinaryOperator::Multiply, node),
            "any" | "all" => self.truth_along(&reduced, method == "all", node),
            _ => {
                if self.may_be_empty(ty) {
                    self.not_empty(&along, false, node);
                }
                self.extreme_along(&reduced, (element, method == "min"), node);
            }
        }
        let moved = self.take(Place::from(result), result_type);
        self.assign(place, Rvalue::Use(moved), node);
    }

    /// `e.sum(axis)` of a whole-array expression `e` that has just been computed into the
    /// temporary `source`, into `place` as `result_type`: a call of [`Builtin::SumAlong`], which
    /// array expansion turns into the loops [`reduce_along`](Self::reduce_along) would write,
    /// in the same order, without storing `e` (decision 0041, amended). `source` is dropped
    /// right after the call, so array expansion finds the three statements together.
    fn sum_along_expression(
        &mut self,
        place: Place,
        (source, result_type): (&Place, types::Type<'db>),
        axis: u32,
        node: NodeId,
    ) {
        let result = self.temporary(result_type, node);
        let axis = Operand::Constant(Constant::integer(self.int_type(), i128::from(axis)));
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::SumAlong),
                arguments: vec![Argument::Borrow(source.clone()), Argument::Owned(axis)],
                destination: Place::from(result),
                target: next,
                error: None,
            },
            node,
        );
        self.start(next);
        self.drop_now(source.local, node);
        let moved = self.take(Place::from(result), result_type);
        self.assign(place, Rvalue::Use(moved), node);
    }

    /// Sums the float elements, of type `element`, along the last `trailing` dimensions, all of
    /// them reduced: each block of elements those dimensions span is one run of memory, summed
    /// by the pairwise tree. When no other dimension is reduced, each sum is one place of the
    /// result. Otherwise each place starts at 0 and the sums are added into their places one at
    /// a time, in row-major order, as `NumPy` adds them.
    fn sum_rows(
        &mut self,
        reduced: &Reduced<'_, 'db>,
        (trailing, element): (usize, types::Type<'db>),
        node: NodeId,
    ) {
        let int = self.int_type();
        let range = [0, 1].map(|value| {
            let local = self.temporary(int, node);
            let constant = Operand::Constant(Constant::integer(int, value));
            self.assign(Place::from(local), Rvalue::Use(constant), node);
            local
        });
        let (leading, block) = reduced.lengths.split_at(reduced.lengths.len() - trailing);
        let block: Vec<Local> = block
            .iter()
            .map(|along| {
                let length = self.temporary(int, node);
                self.assign(Place::from(length), Rvalue::Use(along.clone()), node);
                length
            })
            .collect();
        let added = reduced.axes.len() > trailing;
        if added {
            self.zero_each(reduced, element, 0, node);
        }
        let total = self.temporary(element, node);
        self.loop_nest(leading, &mut Vec::new(), node, &mut |builder, outer| {
            let mut entries: Vec<SliceIndex> =
                outer.iter().copied().map(SliceIndex::Index).collect();
            entries.extend(block.iter().map(|&length| SliceIndex::Range {
                start: range[0],
                length,
                step: range[1],
            }));
            let row = reduced.source.clone().project(Projection::Slice(entries));
            let next = builder.new_block();
            builder.terminate(
                TerminatorKind::Call {
                    callee: Callee::Builtin(Builtin::Sum),
                    arguments: vec![Argument::Borrow(row)],
                    destination: Place::from(total),
                    target: next,
                    error: None,
                },
                node,
            );
            builder.start(next);
            let at = reduced.at(&reduced.without_axes(outer));
            let total = Operand::Copy(Place::from(total));
            if added {
                let terms = (Operand::Copy(at.clone()), total);
                builder.arithmetic(at, BinaryOperator::Add, terms, element, node);
            } else {
                builder.assign(at, Rvalue::Use(total), node);
            }
        });
    }

    /// Sets each place of the result to `value`, 0 or 1, of the type `counted`.
    pub(crate) fn zero_each(
        &mut self,
        reduced: &Reduced<'_, 'db>,
        counted: types::Type<'db>,
        value: i64,
        node: NodeId,
    ) {
        let zero = Operand::Constant(self.number_constant(counted, value));
        self.loop_nest(
            reduced.kept,
            &mut Vec::new(),
            node,
            &mut |builder, outer| {
                builder.assign(reduced.at(outer), Rvalue::Use(zero.clone()), node);
            },
        );
    }

    /// Sets each place of the result to 0 for `operator` `+`, or 1 for `*`, then adds or
    /// multiplies every element of the array into its place, in row-major order; a `bool`
    /// element counts as an `int`, so a sum counts the `True` ones.
    pub(crate) fn fold_along(
        &mut self,
        reduced: &Reduced<'_, 'db>,
        element: types::Type<'db>,
        operator: BinaryOperator,
        node: NodeId,
    ) {
        let counted = self.summand(element);
        let start = i64::from(operator == BinaryOperator::Multiply);
        self.zero_each(reduced, counted, start, node);
        self.loop_nest(
            reduced.lengths,
            &mut Vec::new(),
            node,
            &mut |builder, indices| {
                let at = reduced.at(&reduced.without_axes(indices));
                let value = reduced
                    .source
                    .clone()
                    .project(Projection::Index(indices.to_vec()));
                let value = builder.as_summand(value, element, node);
                let terms = (Operand::Copy(at.clone()), value);
                builder.arithmetic(at, operator, terms, counted, node);
            },
        );
    }

    /// Whether the array type `ty` may hold no elements, so a scan for its smallest or largest
    /// needs a [`NotEmpty`](mir::Check::NotEmpty): an `Array` may, and a `Fixed` array does
    /// when a dimension of its shape is 0 (roadmap 1.9.871). A `Fixed` shape is known here, so
    /// a `Fixed` array with no empty dimension skips the check.
    pub(crate) fn may_be_empty(&self, ty: types::Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Array { .. } => true,
            TypeKind::Fixed { shape, .. } => shape.lengths().contains(&0),
            _ => false,
        }
    }

    /// Sets each place of the result to the first element of its line, then keeps the
    /// `smallest` or largest of every element in row-major order.
    fn extreme_along(
        &mut self,
        reduced: &Reduced<'_, 'db>,
        (element, smallest): (types::Type<'db>, bool),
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
        let test = if smallest {
            BinaryOperator::Less
        } else {
            BinaryOperator::Greater
        };
        let float = self.is_float(element);
        let scratch = (
            self.temporary(element, node),
            self.temporary(self.boolean_type(), node),
            self.temporary(self.boolean_type(), node),
        );
        self.loop_nest(
            reduced.lengths,
            &mut Vec::new(),
            node,
            &mut |builder, indices| {
                let best = reduced.at(&reduced.without_axes(indices));
                let value = reduced
                    .source
                    .clone()
                    .project(Projection::Index(indices.to_vec()));
                builder.keep_extreme(best, value, (test, float), scratch, node);
            },
        );
    }

    /// `a.sum()` or, when `method` is `"prod"`, `a.prod()` of `array`, into `place`.
    pub(crate) fn array_fold(&mut self, place: Place, method: &str, array: NodeId, node: NodeId) {
        if method == "prod" {
            self.array_product(place, array, node);
        } else {
            self.array_sum(place, array, node);
        }
    }

    /// `a.prod()` of an `Array` or `Fixed` array of real numbers or `bool`s, of any rank, into
    /// `place` (roadmap 1.14.21): 1, multiplied by every element in row-major order, which is
    /// the order `NumPy` multiplies in, so a float product has its bits. A `bool` counts as an
    /// `int`, as in `a.sum()`, and each integer `*` is checked for overflow as the operator is
    /// (decision 0030). An empty array gives 1. Cost: one pass over the array.
    fn array_product(&mut self, place: Place, array: NodeId, node: NodeId) {
        let ty = self.ty(array);
        let element = self.element(ty);
        if !matches!(element.kind(self.db), TypeKind::Primitive(_)) || self.is_complex(element) {
            let what = "`prod` of an array whose elements are not real numbers";
            return self.unsupported(node, what);
        }
        let source = self.borrow(array);
        let lengths: Vec<Operand<'db>> = (0..self.rank(ty))
            .map(|dimension| self.length(&source, ty, dimension, node))
            .collect();
        let counted = self.summand(element);
        let one = Operand::Constant(self.number_constant(counted, 1));
        let product = self.held(counted, one, node);
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, at| {
            let value = source.clone().project(Projection::Index(at.to_vec()));
            let value = builder.as_summand(value, element, node);
            let terms = (Operand::Copy(Place::from(product)), value);
            let into = Place::from(product);
            builder.arithmetic(into, BinaryOperator::Multiply, terms, counted, node);
        });
        self.assign(
            place,
            Rvalue::Use(Operand::Copy(Place::from(product))),
            node,
        );
    }
}

/// One reduction along an axis, as the loops that build it see it.
pub(crate) struct Reduced<'a, 'db> {
    /// The array reduced, borrowed.
    pub(crate) source: Place,
    /// The new array, or `Fixed` value, the reductions are written into.
    pub(crate) result: Place,
    /// The array's lengths, one per dimension.
    pub(crate) lengths: &'a [Operand<'db>],
    /// The result's lengths: the array's without the axes reduced.
    pub(crate) kept: &'a [Operand<'db>],
    /// The dimensions reduced, from 0, in order.
    pub(crate) axes: &'a [u32],
}

impl Reduced<'_, '_> {
    /// The place in the result at `indices`, one per dimension of the result.
    pub(crate) fn at(&self, indices: &[Local]) -> Place {
        self.result
            .clone()
            .project(Projection::Index(indices.to_vec()))
    }

    /// `indices`, one for each of the array's first dimensions, without those of the
    /// dimensions reduced.
    pub(crate) fn without_axes(&self, indices: &[Local]) -> Vec<Local> {
        let kept = (0..).zip(indices);
        kept.filter(|(dimension, _)| !self.axes.contains(dimension))
            .map(|(_, index)| *index)
            .collect()
    }
}

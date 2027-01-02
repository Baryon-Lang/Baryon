//! Joining the arrays of a list that is not written out in the call: `Array.concatenate(parts)`
//! with `parts: list[Array[f64, 1]]`, and `stack`, `vstack`, `hstack`, `column_stack` and
//! `Array(parts)` alike (roadmap 1.14.79). A program fills such a list in a loop, where it does
//! not know how many arrays there will be.
//!
//! Every array of a list has one type, so the result's rank is known when compiling. The number
//! of arrays and their lengths are read when the program runs. Arrays written out in the call go
//! to [`array_joining`](crate::array_joining), which builds no list.

use crate::builder::Builder;
use mir::{
    BinaryOperator, Constant, Elementwise, Local, Operand, Place, Projection, Rvalue, SliceIndex,
    TerminatorKind,
};
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// The arrays of the list `list`, joined as the function `function` joins them along `axis`,
    /// a constant or `None` for the function's own, into `place`. The list is borrowed, so a
    /// variable stays usable. Every length but the one along the axis is checked against the
    /// first array's. An empty list panics, where `NumPy` raises `ValueError`; `Array([])` of
    /// arrays gives an array whose every length is 0, as `Array` of an empty list of lists does.
    ///
    /// Cost: one allocation, a look at each array's lengths, and one pass over every element.
    pub(crate) fn held_arrays_joined(
        &mut self,
        place: &Place,
        function: &str,
        (list, axis): (NodeId, Option<NodeId>),
        node: NodeId,
    ) {
        let (ty, list_type) = (self.ty(node), self.ty(list));
        let Some(item_type) = self.list_element(list_type, node) else {
            return;
        };
        let rank = self.rank(item_type);
        let stack =
            function == "Array" || function == "stack" || (rank == 1 && is_by_lines(function));
        let axis = match axis {
            Some(axis) => match self.axis_position(axis, self.rank(ty)) {
                Some(axis) => axis as usize,
                None => return,
            },
            None => usize::from(function == "column_stack" || (function == "hstack" && rank > 1)),
        };
        let source = self.borrow(list);
        let int = self.int_type();
        let number = |value| Operand::Constant(Constant::integer(int, value));
        let length = self.length(&source, list_type, 0, node);
        let count = copy(self.held(int, length, node));
        if function != "Array" {
            self.not_empty(std::slice::from_ref(&count), true, node);
        }
        let first = self.first_array_lengths(&source, (item_type, rank), &count, node);
        // The length along the axis, added up as the other lengths are checked.
        // `signs` has its sign bit set once a partial sum has passed what an `int` holds, which
        // only arrays without elements can do; the sum is then made negative, and the new array
        // refuses it, as for arrays written out (roadmap 1.9.122).
        let total = self.held(int, number(0), node);
        let signs = self.held(int, number(0), node);
        self.loop_nest(
            std::slice::from_ref(&count),
            &mut Vec::new(),
            node,
            &mut |builder, at| {
                let item = source.clone().project(Projection::Index(at.to_vec()));
                for (dimension, &expected) in (0_u32..).zip(&first) {
                    let found = builder.length(&item, item_type, dimension, node);
                    let found = copy(builder.held(int, found, node));
                    if stack || dimension as usize != axis {
                        builder.same_length(dimension, copy(expected), found, node);
                    } else {
                        builder.add_to(total, found, node);
                        builder.combine(signs, BinaryOperator::BitOr, copy(total), node);
                    }
                }
            },
        );
        self.combine(
            signs,
            BinaryOperator::BitAnd,
            number(i128::from(i64::MIN)),
            node,
        );
        self.combine(total, BinaryOperator::BitOr, copy(signs), node);
        let mut shape: Vec<Operand<'db>> = first.iter().map(|&length| copy(length)).collect();
        if stack {
            shape.insert(axis, count.clone());
        } else {
            shape[axis] = copy(total);
        }
        let result = self.temporary(ty, node);
        self.assign(Place::from(result), Rvalue::NewArray(ty, shape), node);
        let (start, step) = (
            self.held(int, number(0), node),
            self.held(int, number(1), node),
        );
        self.loop_nest(&[count], &mut Vec::new(), node, &mut |builder, at| {
            let item = source.clone().project(Projection::Index(at.to_vec()));
            let range = |start, length| SliceIndex::Range {
                start,
                length,
                step,
            };
            // The part of the result that this array fills, written as one whole-array store, so
            // that the array's header is read once and not for every element.
            let zero = builder.held(int, number(0), node);
            let mut part: Vec<SliceIndex> =
                first.iter().map(|&length| range(zero, length)).collect();
            if stack {
                part.insert(axis, SliceIndex::Index(at[0]));
            } else {
                let dimension = u32::try_from(axis).unwrap_or(0);
                let along = builder.length(&item, item_type, dimension, node);
                part[axis] = range(start, builder.held(int, along, node));
            }
            let along = match part[axis] {
                SliceIndex::Range { length, .. } if !stack => Some(length),
                _ => None,
            };
            let part = Place::from(result).project(Projection::Slice(part));
            let item = Elementwise::Leaf(Operand::Copy(item));
            builder.assign(part, Rvalue::Elementwise(Box::new(item)), node);
            if let Some(along) = along {
                builder.add_to(start, copy(along), node);
            }
        });
        let moved = self.take(Place::from(result), ty);
        self.assign(place.clone(), Rvalue::Use(moved), node);
    }

    /// The lengths of the first array in the list at `source`, which holds `count` arrays of the
    /// type and rank given: each 0 when the list is empty.
    fn first_array_lengths(
        &mut self,
        source: &Place,
        (item_type, rank): (Type<'db>, u32),
        count: &Operand<'db>,
        node: NodeId,
    ) -> Vec<Local> {
        let int = self.int_type();
        let zero = || Operand::Constant(Constant::integer(int, 0));
        let start = self.held(int, zero(), node);
        let lengths: Vec<Local> = (0..rank).map(|_| self.held(int, zero(), node)).collect();
        let any = self.temporary(self.boolean_type(), node);
        let test = Rvalue::Binary(BinaryOperator::Greater, count.clone(), zero());
        self.assign(Place::from(any), test, node);
        let (read, join) = (self.new_block(), self.new_block());
        self.branch(copy(any), (read, join), node);
        self.start(read);
        let item = source.clone().project(Projection::Index(vec![start]));
        for (dimension, &length) in (0_u32..).zip(&lengths) {
            let found = self.length(&item, item_type, dimension, node);
            self.assign(Place::from(length), Rvalue::Use(found), node);
        }
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
        lengths
    }

    /// Adds `value`, a length, to the `int` in `total`.
    fn add_to(&mut self, total: Local, value: Operand<'db>, node: NodeId) {
        self.combine(total, BinaryOperator::Add, value, node);
    }

    /// `local = local operator value`, without a check.
    fn combine(
        &mut self,
        local: Local,
        operator: BinaryOperator,
        value: Operand<'db>,
        node: NodeId,
    ) {
        let combined = Rvalue::Binary(operator, copy(local), value);
        self.assign(Place::from(local), combined, node);
    }

    /// Whether `list` is a list of arrays that `Array(...)` joins: its items are arrays, and it is
    /// not written out in the call, which [`displays_arrays`](Self::displays_arrays) tells.
    pub(crate) fn holds_arrays(&self, list: NodeId) -> bool {
        match self.ty(list).kind(self.db) {
            TypeKind::List(item) => matches!(item.kind(self.db), TypeKind::Array { .. }),
            _ => false,
        }
    }
}

/// Whether `function` makes rank-1 arrays the rows or the columns of a matrix.
fn is_by_lines(function: &str) -> bool {
    matches!(function, "vstack" | "column_stack")
}

/// A read of `local`.
fn copy<'db>(local: Local) -> Operand<'db> {
    Operand::Copy(Place::from(local))
}

//! `Array.concatenate([a, b, …])` and `Array.stack([a, b, …])` of rank-1 arrays (roadmap
//! 1.14.9): a new array, then one loop for each array of the list that copies its elements
//! to their places. The list is never built; each array is borrowed where it is written.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role};

impl Builder<'_> {
    /// The call `node`, `Array.concatenate(list)` or, when `stack`, `Array.stack(list)`, with
    /// `list` the arrays written out, into `place`.
    ///
    /// `concatenate` allocates an array of the sum of the lengths and copies each array
    /// after the one before. `stack` allocates a matrix with a row for each array and copies
    /// each to its row, after checking, through a [`mir::Check::SameLength`], that every array
    /// is as long as the first; `NumPy` raises `ValueError` there. Cost: one allocation and
    /// one pass over every element.
    pub(crate) fn array_joined(&mut self, place: Place, stack: bool, list: NodeId, node: NodeId) {
        let (ty, int) = (self.ty(node), self.int_type());
        let items: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        let sources: Vec<Place> = items.iter().map(|&item| self.borrow(item)).collect();
        let lengths: Vec<Local> = sources
            .iter()
            .map(|source| {
                let length = self.temporary(int, node);
                self.assign(Place::from(length), Rvalue::Length(source.clone(), 0), node);
                length
            })
            .collect();
        let Some(&first) = lengths.first() else {
            return self.unsupported(node, "joining no arrays");
        };
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let number = |value: i128| Operand::Constant(Constant::integer(int, value));
        let result = self.temporary(ty, node);
        if stack {
            for &length in &lengths[1..] {
                self.same_length(0, copy(first), copy(length), node);
            }
            let rows = i128::try_from(items.len()).unwrap_or(i128::MAX);
            let shape = vec![number(rows), copy(first)];
            self.assign(Place::from(result), Rvalue::NewArray(ty, shape), node);
            for (row, (source, &length)) in (0_i128..).zip(sources.iter().zip(&lengths)) {
                let row = self.held(int, number(row), node);
                self.loop_nest(
                    &[copy(length)],
                    &mut Vec::new(),
                    node,
                    &mut |builder, at| {
                        let from = source.clone().project(Projection::Index(at.to_vec()));
                        let to = Projection::Index(vec![row, at[0]]);
                        let value = Rvalue::Use(Operand::Copy(from));
                        builder.assign(Place::from(result).project(to), value, node);
                    },
                );
            }
        } else {
            let total = self.held(int, number(0), node);
            for &length in &lengths {
                let sum = Rvalue::Binary(BinaryOperator::Add, copy(total), copy(length));
                self.assign(Place::from(total), sum, node);
            }
            let shape = vec![copy(total)];
            self.assign(Place::from(result), Rvalue::NewArray(ty, shape), node);
            let start = self.held(int, number(0), node);
            let to = self.temporary(int, node);
            for (source, &length) in sources.iter().zip(&lengths) {
                self.loop_nest(
                    &[copy(length)],
                    &mut Vec::new(),
                    node,
                    &mut |builder, at| {
                        let sum = Rvalue::Binary(BinaryOperator::Add, copy(start), copy(at[0]));
                        builder.assign(Place::from(to), sum, node);
                        let from = source.clone().project(Projection::Index(at.to_vec()));
                        let into = Place::from(result).project(Projection::Index(vec![to]));
                        builder.assign(into, Rvalue::Use(Operand::Copy(from)), node);
                    },
                );
                let sum = Rvalue::Binary(BinaryOperator::Add, copy(start), copy(length));
                self.assign(Place::from(start), sum, node);
            }
        }
        let moved = self.take(Place::from(result), ty);
        self.assign(place, Rvalue::Use(moved), node);
    }
}

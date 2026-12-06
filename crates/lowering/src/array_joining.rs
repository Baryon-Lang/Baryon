//! `Array.concatenate([a, b, …], axis=k)` and `Array.stack([a, b, …], axis=k)`, of rank-1
//! arrays (roadmap 1.14.9) and of any rank (1.14.15): a new array, then one loop nest for each
//! array of the list that copies its elements to their places. The list is never built; each
//! array is borrowed where it is written.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role};

impl Builder<'_> {
    /// The call `node`, `Array.concatenate(list)` or, when `stack`, `Array.stack(list)`, into
    /// `place`. `arguments` are `list`, the arrays written out, and then the constant axis
    /// argument, if one is given; the axis is 0 when none is.
    ///
    /// `concatenate` allocates an array whose length along the axis is the sum of the arrays'
    /// and copies each array after the one before along it. `stack` allocates an array with a
    /// new axis there, as long as the number of arrays, and copies each array to its place
    /// along it. Every other length of every array is checked, through a
    /// [`mir::Check::SameLength`], against the first array's, which panics where `NumPy`
    /// raises `ValueError`. Cost: one allocation and one pass over every element.
    pub(crate) fn array_joined(
        &mut self,
        place: Place,
        stack: bool,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let (ty, int) = (self.ty(node), self.int_type());
        let Some(&list) = arguments.first() else {
            return self.unsupported(node, "joining no list");
        };
        let axis = match arguments.get(1) {
            Some(&axis) => match self.axis_position(axis, self.rank(ty)) {
                Some(axis) => axis as usize,
                None => return,
            },
            None => 0,
        };
        let items: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        let sources: Vec<Place> = items.iter().map(|&item| self.borrow(item)).collect();
        let lengths: Vec<Vec<Local>> = items
            .iter()
            .zip(&sources)
            .map(|(&item, source)| {
                let item_type = self.ty(item);
                (0..self.rank(item_type))
                    .map(|dimension| {
                        let length = self.length(source, item_type, dimension, node);
                        self.held(int, length, node)
                    })
                    .collect()
            })
            .collect();
        let Some(first) = lengths.first().cloned() else {
            return self.unsupported(node, "joining no arrays");
        };
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let number = |value: i128| Operand::Constant(Constant::integer(int, value));
        for others in &lengths[1..] {
            for (dimension, (&expected, &found)) in (0_u32..).zip(first.iter().zip(others)) {
                if stack || dimension as usize != axis {
                    self.same_length(dimension, copy(expected), copy(found), node);
                }
            }
        }
        let mut shape: Vec<Operand<'_>> = first.iter().map(|&length| copy(length)).collect();
        if stack {
            let count = i128::try_from(items.len()).unwrap_or(i128::MAX);
            shape.insert(axis, number(count));
        } else {
            let total = self.held(int, number(0), node);
            for each in &lengths {
                let sum = Rvalue::Binary(BinaryOperator::Add, copy(total), copy(each[axis]));
                self.assign(Place::from(total), sum, node);
            }
            shape[axis] = copy(total);
        }
        let result = self.temporary(ty, node);
        self.assign(Place::from(result), Rvalue::NewArray(ty, shape), node);
        // Where along the axis the next array goes: its position for `stack`, the sum of the
        // lengths before it for `concatenate`.
        let start = self.held(int, number(0), node);
        let to = self.temporary(int, node);
        for (source, each) in sources.iter().zip(&lengths) {
            let bounds: Vec<Operand<'_>> = each.iter().map(|&length| copy(length)).collect();
            self.loop_nest(&bounds, &mut Vec::new(), node, &mut |builder, at| {
                let from = source.clone().project(Projection::Index(at.to_vec()));
                let mut index = at.to_vec();
                if stack {
                    index.insert(axis, start);
                } else {
                    let sum = Rvalue::Binary(BinaryOperator::Add, copy(start), copy(at[axis]));
                    builder.assign(Place::from(to), sum, node);
                    index[axis] = to;
                }
                let into = Place::from(result).project(Projection::Index(index));
                builder.assign(into, Rvalue::Use(Operand::Copy(from)), node);
            });
            let step = if stack { number(1) } else { copy(each[axis]) };
            let sum = Rvalue::Binary(BinaryOperator::Add, copy(start), step);
            self.assign(Place::from(start), sum, node);
        }
        let moved = self.take(Place::from(result), ty);
        self.assign(place, Rvalue::Use(moved), node);
    }
}

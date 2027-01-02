//! `Array.concatenate([a, b, …], axis=k)` and `Array.stack([a, b, …], axis=k)`, of rank-1
//! arrays (roadmap 1.14.9) and of any rank (1.14.15): a new array, then one loop nest for each
//! array of the list that copies its elements to their places. The list is never built; each
//! array is borrowed where it is written.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// The call `node` of `Array.concatenate`, `Array.stack`, `Array.vstack`, `Array.hstack` or
    /// `Array.column_stack`, or of `Array` itself on arrays written out, which is `stack`: the
    /// function `function`, into `place`. `arguments` are the list or tuple of the arrays
    /// written out, and then the constant axis argument, if one is given; the axis is 0 when none
    /// is. `vstack` stacks rank-1 arrays as the rows of a matrix and joins others along axis 0,
    /// and `hstack` joins rank-1 arrays along axis 0 and others along axis 1 (roadmap 1.14.30).
    /// `column_stack` stacks rank-1 arrays as the columns of a matrix and joins others along
    /// axis 1 (roadmap 1.14.32). Where rank-1 arrays and matrices stand together, each rank-1
    /// array is joined as a matrix of one row or one column (1.14.75).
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
        function: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let Some(&list) = arguments.first() else {
            return self.unsupported(node, "joining no list");
        };
        let items: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        let axis = match arguments.get(1) {
            Some(&axis) => match self.axis_position(axis, self.rank(ty)) {
                Some(axis) => Some(axis as usize),
                None => return,
            },
            None => None,
        };
        let sources: Vec<(Place, Type<'db>)> = items
            .iter()
            .map(|&item| (self.borrow(item), self.ty(item)))
            .collect();
        self.arrays_joined(place, (function, axis), &sources, (ty, node));
    }

    /// The arrays in `sources`, each with its type, joined as the function `function` joins them
    /// along `axis`, or along the function's own, into `place` as the array type `ty`.
    fn arrays_joined(
        &mut self,
        place: Place,
        (function, axis): (&str, Option<usize>),
        sources: &[(Place, Type<'db>)],
        (ty, node): (Type<'db>, NodeId),
    ) {
        let int = self.int_type();
        let rows: Vec<bool> = sources.iter().map(|&(_, ty)| self.rank(ty) == 1).collect();
        let row = rows.first() == Some(&true);
        let mixed = rows.contains(&!row);
        let stack =
            function == "stack" || (matches!(function, "vstack" | "column_stack") && row && !mixed);
        let axis = axis.unwrap_or_else(|| {
            usize::from(function == "column_stack" || (function == "hstack" && !row))
        });
        let mut lengths: Vec<Vec<Local>> = sources
            .iter()
            .map(|&(ref source, item_type)| {
                (0..self.rank(item_type))
                    .map(|dimension| {
                        let length = self.length(source, item_type, dimension, node);
                        self.held(int, length, node)
                    })
                    .collect()
            })
            .collect();
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let number = |value: i128| Operand::Constant(Constant::integer(int, value));
        if mixed {
            let one = self.held(int, number(1), node);
            for (each, _) in lengths.iter_mut().zip(&rows).filter(|(_, row)| **row) {
                each.insert(axis, one);
            }
        }
        let Some(first) = lengths.first().cloned() else {
            return self.unsupported(node, "joining no arrays");
        };
        for others in &lengths[1..] {
            for (dimension, (&expected, &found)) in (0_u32..).zip(first.iter().zip(others)) {
                if stack || dimension as usize != axis {
                    self.same_length(dimension, copy(expected), copy(found), node);
                }
            }
        }
        let mut shape: Vec<Operand<'_>> = first.iter().map(|&length| copy(length)).collect();
        if stack {
            let count = i128::try_from(sources.len()).unwrap_or(i128::MAX);
            shape.insert(axis, number(count));
        } else {
            shape[axis] = copy(self.total_length(&lengths, axis, node));
        }
        let result = self.temporary(ty, node);
        self.assign(Place::from(result), Rvalue::NewArray(ty, shape), node);
        // Where along the axis the next array goes: its position for `stack`, the sum of the
        // lengths before it for `concatenate`.
        let start = self.held(int, number(0), node);
        let to = self.temporary(int, node);
        for (((source, _), each), &row) in sources.iter().zip(&lengths).zip(&rows) {
            let bounds: Vec<Operand<'_>> = each.iter().map(|&length| copy(length)).collect();
            self.loop_nest(&bounds, &mut Vec::new(), node, &mut |builder, at| {
                let mut read = at.to_vec();
                if mixed && row {
                    read.remove(axis);
                }
                let from = source.clone().project(Projection::Index(read));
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

    /// The call `node` of `Array.block` with the rows of arrays written out in `list`, into
    /// `place` (roadmap 1.14.83). One row alone is `hstack`. Of several, the blocks of a row must
    /// have one height and the rows one width, and a rank-1 array is a block of height 1.
    ///
    /// Cost: one allocation and one pass over every element.
    pub(crate) fn array_block(&mut self, place: Place, list: NodeId, node: NodeId) {
        if self.displays_arrays(list) {
            return self.array_joined(place, "hstack", &[list], node);
        }
        let (ty, int) = (self.ty(node), self.int_type());
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let number = |value: i128| Operand::Constant(Constant::integer(int, value));
        let one = self.held(int, number(1), node);
        let rows: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        let mut blocks: Vec<Vec<(Place, Vec<Local>)>> = Vec::new();
        for row in rows {
            let items: Vec<NodeId> = self.tree.children_with(row, Role::Item).collect();
            let mut line = Vec::new();
            for item in items {
                let (source, item_type) = (self.borrow(item), self.ty(item));
                let mut lengths = Vec::new();
                for dimension in 0..self.rank(item_type) {
                    let length = self.length(&source, item_type, dimension, node);
                    lengths.push(self.held(int, length, node));
                }
                line.push((source, lengths));
            }
            blocks.push(line);
        }
        // The height and the width of each row of blocks.
        let mut sizes: Vec<Vec<Local>> = Vec::new();
        for line in &blocks {
            let lengths: Vec<Vec<Local>> = line
                .iter()
                .map(|(_, lengths)| match lengths.as_slice() {
                    &[width] => vec![one, width],
                    _ => lengths.clone(),
                })
                .collect();
            let Some(height) = lengths.first().map(|first| first[0]) else {
                return self.unsupported(node, "joining no arrays");
            };
            for others in &lengths[1..] {
                self.same_length(0, copy(height), copy(others[0]), node);
            }
            let width = self.total_length(&lengths, 1, node);
            if let Some(first) = sizes.first() {
                self.same_length(1, copy(first[1]), copy(width), node);
            }
            sizes.push(vec![height, width]);
        }
        let Some(width) = sizes.first().map(|first| first[1]) else {
            return self.unsupported(node, "joining no arrays");
        };
        let height = self.total_length(&sizes, 0, node);
        let result = self.temporary(ty, node);
        let shape = vec![copy(height), copy(width)];
        self.assign(Place::from(result), Rvalue::NewArray(ty, shape), node);
        let top = self.held(int, number(0), node);
        for (line, size) in blocks.iter().zip(&sizes) {
            let left = self.held(int, number(0), node);
            for (source, lengths) in line {
                self.block_copied((source, lengths), result, [top, left], node);
                let width = lengths.last().map_or(number(0), |&width| copy(width));
                let sum = Rvalue::Binary(BinaryOperator::Add, copy(left), width);
                self.assign(Place::from(left), sum, node);
            }
            let sum = Rvalue::Binary(BinaryOperator::Add, copy(top), copy(size[0]));
            self.assign(Place::from(top), sum, node);
        }
        let moved = self.take(Place::from(result), ty);
        self.assign(place, Rvalue::Use(moved), node);
    }

    /// Copies the block `source`, an array of these `lengths`, into the matrix `result` with its
    /// first element at `corner`, a row and a column.
    fn block_copied(
        &mut self,
        (source, lengths): (&Place, &[Local]),
        result: Local,
        corner: [Local; 2],
        node: NodeId,
    ) {
        let int = self.int_type();
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let bounds: Vec<Operand<'_>> = lengths.iter().map(|&length| copy(length)).collect();
        let places = corner.map(|_| self.temporary(int, node));
        self.loop_nest(&bounds, &mut Vec::new(), node, &mut |builder, at| {
            let from = source.clone().project(Projection::Index(at.to_vec()));
            // A rank-1 array has no row to add: it stands in the corner's.
            let mut index = corner.to_vec();
            for axis in 2 - at.len()..2 {
                let step = copy(at[axis + at.len() - 2]);
                let sum = Rvalue::Binary(BinaryOperator::Add, copy(corner[axis]), step);
                builder.assign(Place::from(places[axis]), sum, node);
                index[axis] = places[axis];
            }
            let into = Place::from(result).project(Projection::Index(index));
            builder.assign(into, Rvalue::Use(Operand::Copy(from)), node);
        });
    }

    /// The sum of the arrays' `lengths` along `axis`, or `int`'s minimum when it does not fit in
    /// an `int`, which a new array refuses.
    fn total_length(&mut self, lengths: &[Vec<Local>], axis: usize, node: NodeId) -> Local {
        let int = self.int_type();
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let number = |value: i128| Operand::Constant(Constant::integer(int, value));
        let total = self.held(int, number(0), node);
        let overflowed = self.held(int, number(0), node);
        let boolean = self.boolean_type();
        let pair = self.temporary(
            Type::new(self.db, TypeKind::Tuple(vec![int, boolean])),
            node,
        );
        let flag = self.temporary(int, node);
        for each in lengths {
            let sum = Rvalue::CheckedBinary(BinaryOperator::Add, copy(total), copy(each[axis]));
            self.assign(Place::from(pair), sum, node);
            let at = |field| Operand::Copy(Place::from(pair).project(Projection::Field(field)));
            self.assign(Place::from(total), Rvalue::Use(at(0)), node);
            self.assign(Place::from(flag), Rvalue::Convert(at(1), int), node);
            let either = Rvalue::Binary(BinaryOperator::BitOr, copy(overflowed), copy(flag));
            self.assign(Place::from(overflowed), either, node);
        }
        // A sum past an `int` becomes `int`'s minimum, which the new array refuses as a
        // negative length in a release build too, where it wrapped to a length that might
        // pass (roadmap 1.9.122): total * (1 - overflowed) + overflowed * minimum.
        let kept = Rvalue::Binary(BinaryOperator::Subtract, number(1), copy(overflowed));
        self.assign(Place::from(flag), kept, node);
        let product = Rvalue::Binary(BinaryOperator::Multiply, copy(total), copy(flag));
        self.assign(Place::from(total), product, node);
        let minimum = Rvalue::Binary(
            BinaryOperator::Multiply,
            copy(overflowed),
            number(i128::from(i64::MIN)),
        );
        self.assign(Place::from(flag), minimum, node);
        let sum = Rvalue::Binary(BinaryOperator::Add, copy(total), copy(flag));
        self.assign(Place::from(total), sum, node);
        total
    }
}

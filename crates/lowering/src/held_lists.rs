//! `Array(rows)` with `rows` a list of lists that is not written out to the last level, such as
//! a variable `rows: list[list[f64]]` or the display `[row, [3.0, 4.0]]` (roadmap 1.14.14).
//!
//! The rank is the depth of the list type, so it is known when compiling; the lengths are not.
//! The shape is read from the first list at each depth, then every list is checked against
//! it, and a ragged one panics as two arrays of different lengths do, where `NumPy` raises
//! `ValueError`. An empty list gives an array whose every length is 0, at the rank its type
//! says, where `NumPy`, which sees no type, gives a rank-1 array of length 0.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// `Array(rows)` into `place`, for a list of lists `rows` read at run time: the lengths of
    /// the first list at each depth, a check of every list against them, then a loop nest that
    /// copies each element. The lists are borrowed, so a variable stays usable.
    ///
    /// Cost: one allocation, one pass over the lists to check their lengths, and one pass over
    /// the elements.
    pub(crate) fn array_from_held_lists(&mut self, place: &Place, rows: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let &TypeKind::Array { element, rank } = ty.kind(self.db) else {
            return self.unsupported(node, "this array");
        };
        let source = self.borrow(rows);
        let mut levels = vec![self.ty(rows)];
        for _ in 1..rank {
            let Some(&TypeKind::List(inner)) = levels.last().map(|level| level.kind(self.db))
            else {
                return self.unsupported(node, "this array");
            };
            levels.push(inner);
        }
        let lengths = self.first_lengths(&source, &levels, node);
        let operands: Vec<Operand<'db>> = lengths
            .iter()
            .map(|&length| Operand::Copy(Place::from(length)))
            .collect();
        for depth in 1..lengths.len() {
            let expected = operands[depth].clone();
            let level = levels[depth];
            let dimension = u32::try_from(depth).unwrap_or(u32::MAX);
            self.loop_nest(
                &operands[..depth],
                &mut Vec::new(),
                node,
                &mut |builder, indices| {
                    let list = element_of(&source, indices);
                    let found = builder.length(&list, level, 0, node);
                    builder.same_length(dimension, expected.clone(), found, node);
                },
            );
        }
        self.assign(place.clone(), Rvalue::NewArray(ty, operands.clone()), node);
        let leaf = levels
            .last()
            .and_then(|level| match level.kind(self.db) {
                TypeKind::List(inner) => Some(*inner),
                _ => None,
            })
            .unwrap_or(element);
        self.loop_nest(&operands, &mut Vec::new(), node, &mut |builder, indices| {
            let from = Operand::Copy(element_of(&source, indices));
            let value = if leaf == element {
                Rvalue::Use(from)
            } else {
                Rvalue::Convert(from, element)
            };
            let to = place.clone().project(Projection::Index(indices.to_vec()));
            builder.assign(to, value, node);
        });
    }

    /// The length of the first list at each depth of `source`, one for each of `levels`, its
    /// list types from the outside in: the outer list's length, then the length of its first item, and so on,
    /// each 0 once a list above it is empty.
    fn first_lengths(&mut self, source: &Place, levels: &[Type<'db>], node: NodeId) -> Vec<Local> {
        let int = self.int_type();
        let zero = self.temporary(int, node);
        self.assign(
            Place::from(zero),
            Rvalue::Use(Operand::Constant(Constant::integer(int, 0))),
            node,
        );
        let mut lengths = Vec::new();
        let mut first = source.clone();
        for depth in 0..levels.len() {
            let length = self.temporary(int, node);
            if depth == 0 {
                self.assign(Place::from(length), Rvalue::Length(first.clone(), 0), node);
            } else {
                self.assign(
                    Place::from(length),
                    Rvalue::Use(Operand::Copy(Place::from(zero))),
                    node,
                );
                let above = Operand::Copy(Place::from(lengths[depth - 1]));
                let any = self.temporary(self.boolean_type(), node);
                let test = Rvalue::Binary(
                    BinaryOperator::Greater,
                    above,
                    Operand::Copy(Place::from(zero)),
                );
                self.assign(Place::from(any), test, node);
                let (read, join) = (self.new_block(), self.new_block());
                self.branch(Operand::Copy(Place::from(any)), (read, join), node);
                self.start(read);
                self.assign(Place::from(length), Rvalue::Length(first.clone(), 0), node);
                self.terminate(TerminatorKind::Goto(join), node);
                self.start(join);
            }
            lengths.push(length);
            first = first.project(Projection::Index(vec![zero]));
        }
        lengths
    }
}

/// The item of the nested list at `source` that `indices` name, one index for each depth.
fn element_of(source: &Place, indices: &[Local]) -> Place {
    indices.iter().fold(source.clone(), |place, &index| {
        place.project(Projection::Index(vec![index]))
    })
}

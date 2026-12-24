//! Subscripts with fewer indices than the array has dimensions (language reference, "Arrays",
//! "Indexing", roadmap 1.14.39): `m[0]` is `m[0, :]`, the first row of a matrix, and `c[0]` the
//! first image of a stack, each a view as a slice is.
//!
//! `m[i][j]` names one element, so it is lowered as `m[i, j]`: both give the same IR, the same
//! checks in the same order, and so the same machine code. Taken as an element of a view, it
//! would hide from the backend that the iterations of a loop over `j` touch different elements.

use crate::builder::Builder;
use mir::{Constant, Operand, Place, Rvalue, SliceIndex};
use syntax::{Flags, NodeId, Role, SyntaxKind};
use types::Type;

impl<'db> Builder<'db> {
    /// The parts of the subscript `[index]` in order: the items of `i, j`, or `index` itself.
    pub(crate) fn index_parts(&self, index: NodeId) -> Vec<NodeId> {
        if self.tree.kind(index) == SyntaxKind::Tuple
            && !self.tree.node(index).flags().contains(Flags::PARENTHESIZED)
        {
            self.tree.children_with(index, Role::Item).collect()
        } else {
            vec![index]
        }
    }

    /// The array and the indices that `value[indices]` reads, with the integers of the partial
    /// subscripts beneath it in front: `m` and `i, j` for `m[i][j]`. A subscript beneath that
    /// holds a slice or a `None`, skips its checks, or was computed early stays as it is.
    pub(crate) fn joined_indices(
        &self,
        mut value: NodeId,
        mut indices: Vec<NodeId>,
    ) -> (NodeId, Vec<NodeId>) {
        while self.tree.kind(value) == SyntaxKind::Subscript
            && !self.is_selection(value)
            && self.evaluated_place(value).is_none()
            && let Some(array) = self.tree.child(value, Role::Value)
            && let Some(index) = self.tree.child(value, Role::Index)
            && self.is_array(self.ty(array))
            && self.unchecked_base(array).is_none()
        {
            let mut parts = self.index_parts(index);
            let element = |&part: &NodeId| {
                self.tree.kind(part) != SyntaxKind::None && !self.takes_range(part)
            };
            // All of `forces[i]` in `forces[i][0]` names an element, itself a `Fixed` array.
            let partial = parts.len() < self.rank(self.ty(array)) as usize;
            if !partial || !parts.iter().all(element) {
                break;
            }
            parts.append(&mut indices);
            (value, indices) = (array, parts);
        }
        (value, indices)
    }

    /// The whole of dimension `dimension` of the array at `array` of type `ty`, as `:` takes it.
    pub(crate) fn whole_dimension(
        &mut self,
        array: &Place,
        ty: Type<'db>,
        dimension: u32,
        node: NodeId,
    ) -> SliceIndex {
        let int = self.int_type();
        let length = self.length(array, ty, dimension, node);
        let [start, length, step] = [
            Operand::Constant(Constant::integer(int, 0)),
            length,
            Operand::Constant(Constant::integer(int, 1)),
        ]
        .map(|value| {
            let local = self.temporary(int, node);
            self.assign(Place::from(local), Rvalue::Use(value), node);
            local
        });
        SliceIndex::Range {
            start,
            length,
            step,
        }
    }
}

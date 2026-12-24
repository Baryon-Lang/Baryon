//! `Array([[1.0, 2.0], [3.0, 4.0]])`: an array of rank 2 or more from nested list displays
//! (roadmap 1.14.10).
//!
//! The checker has made sure every level is a list display and every list at one depth has
//! the same length, so the shape is the lengths of the first list at each depth. The lists
//! themselves are never built: the array is allocated at its shape, then each element is
//! written to its place, `a[i, j] = value`, converted to the element type as the checker
//! typed it.

use crate::builder::Builder;
use mir::{Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use std::collections::HashMap;
use syntax::{NodeId, Role, SyntaxKind};
use types::TypeKind;

impl Builder<'_> {
    /// `Array(values)` with `values` nested list displays, into `place`: a new array of the
    /// call's type and the literal's shape, then one assignment for each element.
    ///
    /// Cost: one allocation, and one store for each element written in the literal.
    pub(crate) fn array_from_nested_lists(&mut self, place: &Place, values: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let &TypeKind::Array { element, rank } = ty.kind(self.db) else {
            return self.unsupported(node, "this array");
        };
        let mut shape = Vec::new();
        let mut level = Some(values);
        for _ in 0..rank {
            let length = level.map_or(0, |list| self.tree.children_with(list, Role::Item).count());
            shape.push(length);
            level = level.and_then(|list| self.tree.children_with(list, Role::Item).next());
        }
        let mut indices = HashMap::new();
        let lengths = shape
            .iter()
            .map(|&length| Operand::Copy(Place::from(self.index_local(length, &mut indices, node))))
            .collect();
        self.assign(place.clone(), Rvalue::NewArray(ty, lengths), node);
        let mut leaves = Vec::new();
        self.nested_leaves(values, rank, &mut Vec::new(), &mut leaves);
        for (position, leaf) in leaves {
            let index = position
                .into_iter()
                .map(|at| self.index_local(at, &mut indices, node))
                .collect();
            let value = self.operand_as(leaf, element);
            let to = place.clone().project(Projection::Index(index));
            self.assign(to, Rvalue::Use(value), leaf);
        }
    }

    /// Whether `node` is a list display, or a tuple display that the checker typed as a list, as
    /// it does in `Array((1, 2))` (roadmap 1.14.32).
    fn displays_list(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::List => true,
            SyntaxKind::Tuple => matches!(self.ty(node).kind(self.db), TypeKind::List(_)),
            _ => false,
        }
    }

    /// Whether `node` is a list or a tuple of arrays written out, `[a, b]` or `(a, b)`, which
    /// `Array(...)` stacks and never builds as a list (roadmap 1.14.32). `Fixed` arrays are not
    /// among them: `Array([F22.zeros()])` holds them as its elements.
    pub(crate) fn displays_arrays(&self, node: NodeId) -> bool {
        matches!(self.tree.kind(node), SyntaxKind::List | SyntaxKind::Tuple)
            && self
                .tree
                .children_with(node, Role::Item)
                .next()
                .is_some_and(|item| matches!(self.ty(item).kind(self.db), TypeKind::Array { .. }))
    }

    /// Whether `list` is a list display whose items are list displays, `rank` levels deep, so
    /// its shape can be read from the program's text.
    pub(crate) fn written_out(&self, list: NodeId, rank: u32) -> bool {
        if !self.displays_list(list) {
            return false;
        }
        rank <= 1
            || self
                .tree
                .children_with(list, Role::Item)
                .all(|item| self.written_out(item, rank - 1))
    }

    /// Collects each element of the nested list display `list`, `depth` levels deep, with its
    /// position under `prefix`, in the order the program writes them.
    fn nested_leaves(
        &self,
        list: NodeId,
        depth: u32,
        prefix: &mut Vec<usize>,
        leaves: &mut Vec<(Vec<usize>, NodeId)>,
    ) {
        let items: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        for (at, item) in items.into_iter().enumerate() {
            prefix.push(at);
            if depth <= 1 {
                leaves.push((prefix.clone(), item));
            } else if self.displays_list(item) {
                self.nested_leaves(item, depth - 1, prefix, leaves);
            }
            prefix.pop();
        }
    }

    /// A local of type `int` holding `value`, made once for each value the array uses as a
    /// length or an index and kept in `made`.
    fn index_local(
        &mut self,
        value: usize,
        made: &mut HashMap<usize, Local>,
        node: NodeId,
    ) -> Local {
        if let Some(&local) = made.get(&value) {
            return local;
        }
        let int = self.int_type();
        let local = self.temporary(int, node);
        let constant = Operand::Constant(Constant {
            ty: int,
            value: ConstantValue::Integer(i128::try_from(value).unwrap_or(i128::MAX)),
        });
        self.assign(Place::from(local), Rvalue::Use(constant), node);
        made.insert(value, local);
        local
    }
}

//! Choosing elements of an `Array` of rank 2 or more with arrays beside other indices (roadmap
//! 1.14.80), as `NumPy` does: `a[rows, 0]`, `a[:, order]`, `a[rows, 1:3]` and `a[i, j]`.
//!
//! Each index is an integer, a slice, a rank-1 array of `i64` positions or of `bool`s, or a list
//! of either. The arrays go together and make one dimension of the result, however many they are;
//! every slice, and every dimension left out at the end, keeps its own. Where the one dimension
//! stands does not change the type: lowering decides it, by `NumPy`'s rule.

use super::Body;
use syntax::{Flags, NodeId, Role, SyntaxKind};
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `base[indices]` when an array or a list of positions or `bool`s stands beside
    /// other indices, and `None` for any other subscript, which the `selection` module types or
    /// reports. The indices have been typed.
    pub(super) fn chosen_beside(&self, base: Type<'db>, indices: &[NodeId]) -> Option<Type<'db>> {
        let &TypeKind::Array { element, rank } = base.kind(self.db) else {
            return None;
        };
        let numbers = matches!(element.kind(self.db), TypeKind::Primitive(_));
        if !numbers || indices.len() < 2 || indices.len() > rank as usize {
            return None;
        }
        let (mut kept, mut chosen) = (rank - u32::try_from(indices.len()).ok()?, false);
        for &index in indices {
            if self.takes_range(index) {
                kept += 1;
            } else if self.is_list_of_positions(index) {
                chosen = true;
            } else if !matches!(
                self.recorded(index)?.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(_))
            ) {
                return None;
            }
        }
        let rank = kept + 1;
        chosen.then(|| Type::new(self.db, TypeKind::Array { element, rank }))
    }

    /// Whether the subscript `node` is one that [`chosen_beside`](Self::chosen_beside) types, and
    /// so a new array and no view, though a slice may stand in it.
    pub(super) fn chooses_beside(&self, node: NodeId) -> bool {
        let (Some(value), Some(index)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Index),
        ) else {
            return false;
        };
        if self.tree.kind(node) != SyntaxKind::Subscript
            || self.tree.kind(index) != SyntaxKind::Tuple
            || self.tree.node(index).flags().contains(Flags::PARENTHESIZED)
        {
            return false;
        }
        let indices: Vec<NodeId> = self.tree.children_with(index, Role::Item).collect();
        self.recorded(value)
            .is_some_and(|base| self.chosen_beside(base, &indices).is_some())
    }

    /// Whether `index` is a rank-1 array or a list of `i64` positions or of `bool`s.
    fn is_list_of_positions(&self, index: NodeId) -> bool {
        let Some(&(TypeKind::Array { element, rank: 1 } | TypeKind::List(element))) =
            self.recorded(index).map(|ty| ty.kind(self.db))
        else {
            return false;
        };
        matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Bool | Primitive::Integer(Integer::I64))
        )
    }
}

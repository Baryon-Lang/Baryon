//! How a value becomes the array a call needs, where a program brought over from `NumPy` gives
//! something `SciPy` would have converted (roadmap 1.14.81): a tuple of numbers, a mask for an array
//! of whole numbers, or a tuple whose items need converting one by one.

use super::Body;
use syntax::{NodeId, SyntaxKind};
use types::{Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The note for the value `node`, of type `found`, where `wanted` is needed; `None` when this
    /// module knows no way.
    ///
    /// Cost: a few comparisons, and only when a program has an error already.
    pub(super) fn made_array_note(
        &self,
        node: NodeId,
        wanted: Type<'db>,
        found: Type<'db>,
    ) -> Option<String> {
        match (wanted.kind(self.db), found.kind(self.db)) {
            // `y0=(0.0, 1.0)`.
            (TypeKind::Array { element, rank: 1 }, TypeKind::Tuple(items))
                if self.tree.kind(node) == SyntaxKind::Tuple =>
            {
                let item = *items.first()?;
                let text = self.quoted(node);
                let text = text
                    .strip_prefix('(')?
                    .strip_suffix(')')?
                    .trim_end_matches(',');
                items
                    .iter()
                    .all(|&other| other == item)
                    .then(|| self.list_note(&format!("[{text}]"), *element, item))?
            }
            // `label(a > 1.0)`: a mask counts as 0 and 1 in NumPy.
            (
                TypeKind::Array { element, rank },
                TypeKind::Array {
                    element: item,
                    rank: given,
                },
            ) if rank == given
                && *item.kind(self.db) == TypeKind::Primitive(Primitive::Bool)
                && self.is_arithmetic_number(*element) =>
            {
                let value = self.quoted(node);
                let value = match self.tree.kind(node) {
                    SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Call => value,
                    _ => format!("({value})"),
                };
                Some(format!(
                    "a mask as 0 and 1: `{value}.astype({})`",
                    self.show(*element)
                ))
            }
            // `permutation_test((x, y), ...)` with two arrays of whole numbers.
            (TypeKind::Tuple(wanted), TypeKind::Tuple(found))
                if wanted.len() == found.len() && self.tree.kind(node) == SyntaxKind::Tuple =>
            {
                let items: Vec<NodeId> = self.tree.children(node).collect();
                items
                    .iter()
                    .zip(wanted.iter().zip(found))
                    .filter(|(_, (wanted, found))| wanted != found)
                    .find_map(|(&item, (&wanted, &found))| {
                        self.conversion_note(item, wanted, found)
                    })
            }
            _ => None,
        }
    }
}

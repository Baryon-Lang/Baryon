//! Which values `y, x = value` only reads: a list or a rank-1 array whose elements are copies.
//! Any other value moves into the names, as a tuple does.

use super::Body;
use syntax::{NodeId, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether `y, x = value`, with the targets `targets`, only reads `value`, a list or an
    /// array of type `ty` whose elements are copies, so a borrowed one, or a slice, may be
    /// unpacked and it stays usable. A list whose elements own memory gives them to the names,
    /// and moves.
    pub(super) fn unpacks_copies(&self, targets: &[NodeId], ty: Type<'db>) -> bool {
        matches!(targets, [target] if self.tree.kind(*target) == SyntaxKind::Tuple)
            && match ty.kind(self.db) {
                TypeKind::List(element) => !self.moves(*element),
                // One of a higher rank is an error of its own, not a move too.
                TypeKind::Array { .. } => true,
                _ => false,
            }
    }

    /// The element type of a rank-1 `Array` that unpacks into names, `x, y = centroid`: numbers
    /// and other copies. An array of text or one with missing values does not unpack.
    pub(super) fn unpacked_array(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            &TypeKind::Array { element, rank: 1 } if !self.moves(element) => Some(element),
            _ => None,
        }
    }

    /// What to write in place of unpacking a value of type `ty`, when there is more to say than
    /// that it does not unpack.
    pub(super) fn unpacking_hint(&self, ty: Type<'db>) -> Option<&'static str> {
        match ty.kind(self.db) {
            // NumPy gives each name a row; a name cannot hold a view here.
            TypeKind::Array { rank, .. } if *rank > 1 => Some(
                "NumPy gives each name a row; take each row by its number: \
                 `first = grid[0, :].copy()`",
            ),
            _ if self.show(ty) == "Figure" => Some(
                "a figure owns its axes: for one set write `ax = plt.axes()`, and for a grid \
                 `fig = plt.subplots(2, 2)`, then `fig.axes[0].plot(x, y)`; \
                 `plt.subplots(1, 1, figsize=(8.0, 6.0))` sets a size",
            ),
            _ => None,
        }
    }
}

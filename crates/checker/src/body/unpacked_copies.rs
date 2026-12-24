//! Which values `y, x = value` only reads: a list or a rank-1 array whose elements are copies.
//! Any other value moves into the names, as a tuple does.

use super::Body;
use syntax::{NodeId, SyntaxKind};
use types::{Parameter, Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether `y, x = value`, with the targets `targets`, only reads `value`, a list or an
    /// array of type `ty` whose elements are copies, so a borrowed one, or a slice, may be
    /// unpacked and it stays usable. A list whose elements own memory gives them to the names,
    /// and moves.
    pub(super) fn unpacks_copies(&self, targets: &[NodeId], ty: Type<'db>) -> bool {
        matches!(targets, [target] if self.tree.kind(*target) == SyntaxKind::Tuple)
            && match ty.kind(self.db) {
                TypeKind::List(element) => !self.moves(*element),
                // One of a higher rank gives each name a copy of its row.
                TypeKind::Array { .. } => true,
                _ => false,
            }
    }

    /// The type of each part of an `Array` that unpacks into names: the numbers and other copies
    /// of one of rank 1, `x, y = centroid`, and the rows of one of a higher rank, each copied for
    /// its name (roadmap 1.14.49). Only an assignment of the array `alone` gives rows, since a
    /// loop would borrow them. An array of text or one with missing values does not unpack.
    pub(super) fn unpacked_array(&self, ty: Type<'db>, alone: bool) -> Option<Type<'db>> {
        match *ty.kind(self.db) {
            TypeKind::Array { element, rank: 1 } if !self.moves(element) => Some(element),
            TypeKind::Array { element, rank } if alone && rank > 1 => {
                let rank = rank - 1;
                Some(Type::new(self.db, TypeKind::Array { element, rank }))
            }
            _ => None,
        }
    }

    /// What to write in place of unpacking a value of type `ty`, when there is more to say than
    /// that it does not unpack.
    pub(super) fn unpacking_hint(&self, ty: Type<'db>) -> Option<&'static str> {
        match ty.kind(self.db) {
            // Only an assignment of the array alone gives each name a row.
            TypeKind::Array { rank, .. } if *rank > 1 => {
                Some("an array unpacks into its rows on a line of its own: `first, second = grid`")
            }
            _ if self.show(ty) == "Figure" => Some(
                "a figure owns its axes: for one set write `ax = plt.axes()`, and for a grid \
                 `fig = plt.subplots(2, 2)`, then `fig.axes[0].plot(x, y)`; \
                 `plt.subplots(1, 1, figsize=(8.0, 6.0))` sets a size",
            ),
            _ => None,
        }
    }

    /// What to write in place of a call of `callee` that lacks an argument, when its name is one
    /// Python programmers call without: matplotlib's `top = ax.twiny()`, whose `Axes` is attached
    /// once drawn (decision 0046).
    pub(super) fn missing_hint(
        &self,
        callee: &str,
        parameters: &[Parameter<'db>],
    ) -> Option<&'static str> {
        let attached = parameters.last()?.ty;
        match callee {
            "twiny" if self.show(attached) == "Axes" => Some(
                "draw the second axes, then attach them: `top = plt.axes()`, `top.plot(x, y)`, \
                 then `ax.twiny(top)`",
            ),
            "twinx" if self.show(attached) == "Axes" => Some(
                "draw the second axes, then attach them: `right = plt.axes()`, \
                 `right.plot(x, y)`, then `ax.twinx(right)`",
            ),
            _ => None,
        }
    }
}

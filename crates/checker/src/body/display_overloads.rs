//! The overload chooser's side of tuples and lists written out in a call (roadmap 1.9.2160).
//!
//! A number literal takes the nearest type its overloads offer (decision 0067 point 4), and one
//! inside a tuple or a list written in the call is a literal too: a plain call takes `(30, 40)`
//! where `tuple[f64, f64]` is expected. So a display that holds a number literal is ranked item by
//! item, each literal on its own, and an overload must take every one of them at the nearest type
//! to win:
//!
//! ```text
//! aperture = CircularAperture((30, 40), 3.0)    # the overload that takes tuple[f64, f64]
//! ```

use super::Body;
use super::overloads::{Given, Literal};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl Given<'_> {
    /// Whether the argument is a number literal or a display that holds one.
    pub(super) fn holds_number(&self) -> bool {
        self.literal != Literal::No || !self.parts.is_empty()
    }

    /// The ranks the argument takes: one for each innermost item of its display, or one.
    pub(super) fn leaves(&self) -> usize {
        self.parts.iter().map(Self::leaves).sum::<usize>().max(1)
    }
}

impl<'db> Body<'db> {
    /// The items of the tuple or list display `node`, of type `ty`, each as an argument of its
    /// own, when it holds a number literal at any depth; otherwise none, and the display is
    /// ranked whole, as any other expression is.
    pub(super) fn display_parts(&self, node: NodeId, ty: Type<'db>) -> Vec<Given<'db>> {
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let types = match (self.tree.kind(node), ty.kind(self.db)) {
            (SyntaxKind::Tuple, TypeKind::Tuple(types)) if types.len() == items.len() => {
                types.clone()
            }
            (SyntaxKind::List, TypeKind::List(item)) => vec![*item; items.len()],
            _ => return Vec::new(),
        };
        let parts: Vec<Given<'db>> = items
            .into_iter()
            .zip(types)
            .map(|(item, ty)| self.given_as(item, ty))
            .collect();
        if parts.iter().any(Given::holds_number) {
            parts
        } else {
            Vec::new()
        }
    }

    /// The ranks at which `argument` fits a parameter of type `parameter`, as many as
    /// [`Given::leaves`] counts, so that the ranks of two overloads line up: one for an argument
    /// that is no display, and for a display one for each item, or its whole rank for every item
    /// when the parameter is no tuple or list. `None` when it does not fit.
    ///
    /// An item's rank is its place on the ladder of number types alone. `Literal[...]` types
    /// never stand inside a tuple, so an item needs no room left for them.
    pub(super) fn display_ranks(
        &self,
        parameter: Type<'db>,
        argument: &Given<'db>,
    ) -> Option<Vec<u8>> {
        let Some(places) = self.display_places(parameter, argument) else {
            return Some(vec![
                self.rank(parameter, None, argument)?;
                argument.leaves()
            ]);
        };
        let mut ranks = Vec::new();
        for (part, place) in argument.parts.iter().zip(places) {
            let part_ranks = self.display_ranks(place, part)?;
            if part.parts.is_empty() {
                ranks.extend(part_ranks.into_iter().map(|rank| rank / 2));
            } else {
                ranks.extend(part_ranks);
            }
        }
        Some(ranks)
    }

    /// The type `parameter` gives each item of the display `argument`, looking inside an optional
    /// as a plain call does, or `None` when `argument` is no display that holds a number literal or
    /// `parameter` is not a type of its shape.
    pub(super) fn display_places(
        &self,
        parameter: Type<'db>,
        argument: &Given<'db>,
    ) -> Option<Vec<Type<'db>>> {
        let count = argument.parts.len();
        if count == 0 {
            return None;
        }
        let parameter = match parameter.kind(self.db) {
            TypeKind::Optional(inner) => *inner,
            _ => parameter,
        };
        match (parameter.kind(self.db), argument.ty.kind(self.db)) {
            (TypeKind::Tuple(places), TypeKind::Tuple(_)) if places.len() == count => {
                Some(places.clone())
            }
            (TypeKind::List(place), TypeKind::List(_)) => Some(vec![*place; count]),
            _ => None,
        }
    }
}

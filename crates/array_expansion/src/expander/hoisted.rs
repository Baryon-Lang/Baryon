//! Scalars an in-place statement reads from the array it writes, such as `a[0]` in
//! `a /= a[0]` (roadmap 1.9.177). The language reference computes the value in full before
//! the target changes, but the loop nest writes each element as it goes, so a scalar read from
//! the same array inside the loop sees the elements already written: `a /= a[0]` divided the
//! later elements by 1. Each such scalar is read once, into a temporary, before the loop.

use super::{Expander, shares};
use crate::leaves::ArrayLeaf;
use mir::{Elementwise, Operand, Place, Projection, Rvalue};

impl<'db> Expander<'_, '_, 'db> {
    /// `tree` with each scalar leaf that reads an element of `destination`'s variable replaced
    /// by a copy made here, before the loop nest; `None` when it has no such leaf, which is
    /// almost always, so the tree is not copied. `leaves` are its array leaves.
    pub(super) fn hoisted(
        &mut self,
        tree: &Elementwise<'db>,
        leaves: &[ArrayLeaf<'db>],
        destination: &Place,
    ) -> Option<Elementwise<'db>> {
        let lent = self.body.lent.clone();
        let reads = |place: &Place| {
            shares(&lent, place, destination)
                && !leaves.iter().any(|leaf| leaf.place == *place)
                && place
                    .projections
                    .iter()
                    .any(|projection| matches!(projection, Projection::Index(_)))
        };
        if !any_leaf(tree, &reads) {
            return None;
        }
        let mut tree = tree.clone();
        self.replace(&mut tree, &reads);
        Some(tree)
    }

    /// Replaces each leaf of `tree` whose place `reads` picks with a temporary holding a copy
    /// of it.
    fn replace(&mut self, tree: &mut Elementwise<'db>, reads: &impl Fn(&Place) -> bool) {
        match tree {
            Elementwise::Leaf(Operand::Copy(place) | Operand::Move(place)) if reads(place) => {
                let Some(ty) = self.place_type(place) else {
                    return;
                };
                let copy = self.local(ty);
                self.assign(Place::from(copy), Rvalue::Use(Operand::Copy(place.clone())));
                *tree = Elementwise::Leaf(Operand::Copy(Place::from(copy)));
            }
            Elementwise::Leaf(_) => {}
            Elementwise::Unary(_, operand) | Elementwise::Fused(operand, _) => {
                self.replace(operand, reads);
            }
            Elementwise::Binary(_, left, right) => {
                self.replace(left, reads);
                self.replace(right, reads);
            }
            Elementwise::Call(call) => {
                for argument in &mut call.arguments {
                    self.replace(argument, reads);
                }
            }
        }
    }
}

/// Whether `reads` picks the place of any leaf of `tree`.
fn any_leaf(tree: &Elementwise<'_>, reads: &impl Fn(&Place) -> bool) -> bool {
    match tree {
        Elementwise::Leaf(Operand::Copy(place) | Operand::Move(place)) => reads(place),
        Elementwise::Leaf(Operand::Constant(_)) => false,
        Elementwise::Unary(_, operand) | Elementwise::Fused(operand, _) => any_leaf(operand, reads),
        Elementwise::Binary(_, left, right) => any_leaf(left, reads) || any_leaf(right, reads),
        Elementwise::Call(call) => call
            .arguments
            .iter()
            .any(|argument| any_leaf(argument, reads)),
    }
}

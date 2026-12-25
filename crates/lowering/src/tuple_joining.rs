//! `(1, "a") + (2,)` and `(0,) * 3` (language reference, "Tuples", roadmap 1.9.2253): a new tuple
//! with a copy of each item. Both sides are read, as in a join of lists, and stay as they are.

use crate::builder::Builder;
use mir::{Place, Projection, Rvalue};
use syntax::NodeId;
use types::TypeKind;

impl Builder<'_> {
    /// `left + right` on two tuples, or `left * right` on a tuple and a number written out, into
    /// `place`. The type of `node` says how many items there are.
    ///
    /// Cost: a copy of each item of the result.
    pub(crate) fn tuples_joined(
        &mut self,
        place: Place,
        (left, right): (NodeId, NodeId),
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let TypeKind::Tuple(items) = ty.kind(self.db) else {
            return self.unsupported(node, "this tuple");
        };
        let mut sources = Vec::new();
        for side in [left, right] {
            if let TypeKind::Tuple(held) = self.ty(side).kind(self.db) {
                let source = self.borrow(side);
                for field in (0u32..).take(held.len()) {
                    sources.push(source.clone().project(Projection::Field(field)));
                }
            }
        }
        // `* n` goes over its one tuple `n` times, `+` over its two once.
        let operands = sources
            .iter()
            .cycle()
            .zip(items)
            .map(|(source, &item)| {
                let copy = self.entry_copy(source.clone(), item, node);
                self.take(copy, item)
            })
            .collect();
        // Held first, so `t = t + ()` reads every item of `t` before it writes one.
        let made = Place::from(self.temporary(ty, node));
        self.assign(made.clone(), Rvalue::Aggregate(ty, operands), node);
        let made = self.take(made, ty);
        self.assign(place, Rvalue::Use(made), node);
    }
}

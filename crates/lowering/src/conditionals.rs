//! The conditional expression, `value if condition else other`, computed into a place: from its
//! condition, or from a condition computed earlier, as an `Owned` argument's is (roadmap
//! 1.9.403).

use crate::builder::Builder;
use mir::{Operand, Place, TerminatorKind};
use syntax::{NodeId, Role};
use types::Type;

impl<'db> Builder<'db> {
    /// `value if condition else other`, into `place` of type `to`.
    pub(crate) fn conditional(&mut self, place: Place, to: Type<'db>, node: NodeId) {
        let (Some(value), Some(condition), Some(other)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Condition),
            self.tree.child(node, Role::Else),
        ) else {
            return;
        };
        let condition = self.operand(condition);
        self.decided(place, to, condition, (value, other), node);
    }

    /// Writes into `place`, of type `to`, the branch `value` when `condition` holds and the
    /// branch `other` otherwise, `condition` computed already.
    pub(crate) fn decided(
        &mut self,
        place: Place,
        to: Type<'db>,
        condition: Operand<'db>,
        (value, other): (NodeId, NodeId),
        node: NodeId,
    ) {
        let (then, otherwise) = (self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Branch {
                condition,
                then,
                otherwise,
            },
            node,
        );
        let mut join = None;
        self.start(then);
        self.write(place.clone(), to, value);
        self.jump(&mut join, node);
        self.start(otherwise);
        self.write(place, to, other);
        self.jump(&mut join, node);
        self.join(join);
    }
}

//! The conditional expression, `value if condition else other`: computed into a place, from its
//! condition or from a condition computed earlier, as an `Owned` argument's is (roadmap 1.9.403),
//! or lent.
//!
//! A conditional is lent when something only reads it, `print(a if test else b)`, and a branch
//! names a value somebody else owns. The checker decides which are
//! ([`TypedBody::lends_in_place`](types::TypedBody::lends_in_place)), since it sees every use.
//! Its value is then a second handle on the branch's, held in a local listed in
//! [`Body::lent`](mir::Body::lent), which nothing drops, moves or takes for an array of its own.
//! A branch that builds a new value holds it in a temporary, which drop elaboration drops at the
//! end of the statement only when that branch ran.

use crate::builder::Builder;
use mir::{Local, Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Role};
use types::Type;

impl<'db> Builder<'db> {
    /// `value if condition else other`, into `place` of type `to`. One that lends the branch
    /// that runs has no value to give away: whoever asks for it here would free it, and so would
    /// its owner, so it is an error.
    pub(crate) fn conditional(&mut self, place: &Place, to: Type<'db>, node: NodeId) {
        if self.typed.lends_in_place(node) {
            return self.unsupported(node, "lending a conditional expression here");
        }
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

    /// Computes `node` into the temporary `local`, of type `ty`, for the statement to read: a
    /// conditional the checker found only lent lends the branch that runs, and any other value
    /// is built there and dropped when the statement ends.
    pub(crate) fn lend_temporary(&mut self, local: Local, ty: Type<'db>, node: NodeId) {
        if self.typed.lends_in_place(node) {
            self.lend_conditional(local, ty, node);
        } else {
            self.build_temporary(local, ty, node);
        }
    }

    /// Lends `value if condition else other` through `lent`, a temporary of type `ty`: the branch
    /// that runs is borrowed as an argument is, from the variable or element it names or from a
    /// temporary of its own that the statement drops, and copied bit for bit into `lent`, which is
    /// never dropped. So whoever owns the value frees it, once (roadmap 1.7.53).
    ///
    /// Cost: a copy of the value's header, or of a struct's fields, never of its elements.
    fn lend_conditional(&mut self, lent: Local, ty: Type<'db>, node: NodeId) {
        let (Some(value), Some(condition), Some(other)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Condition),
            self.tree.child(node, Role::Else),
        ) else {
            return;
        };
        self.body.lent.insert(lent);
        let condition = self.operand(condition);
        self.choose(condition, node, |builder, first| {
            let branch = if first { value } else { other };
            let mut held = builder.borrow_as(branch, ty);
            if held.is_view() {
                // A part of an array, `a[1:n]`, has no header to copy, so it becomes an array the
                // statement drops, as a slice on a branch always does.
                let copy = builder.copy_view(held, ty, branch);
                builder.drop_later(copy);
                held = Place::from(copy);
            }
            let value = Rvalue::Use(Operand::Copy(held));
            builder.assign(Place::from(lent), value, branch);
        });
    }

    /// Writes into `place`, of type `to`, the branch `value` when `condition` holds and the
    /// branch `other` otherwise, `condition` computed already.
    pub(crate) fn decided(
        &mut self,
        place: &Place,
        to: Type<'db>,
        condition: Operand<'db>,
        (value, other): (NodeId, NodeId),
        node: NodeId,
    ) {
        self.choose(condition, node, |builder, first| {
            builder.write(place.clone(), to, if first { value } else { other });
        });
    }

    /// Branches on `condition`: `run` lowers what runs when it holds, given `true`, and what runs
    /// otherwise, given `false`, and control meets again after both.
    pub(crate) fn choose(
        &mut self,
        condition: Operand<'db>,
        node: NodeId,
        mut run: impl FnMut(&mut Self, bool),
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
        run(self, true);
        self.jump(&mut join, node);
        self.start(otherwise);
        run(self, false);
        self.jump(&mut join, node);
        self.join(join);
    }
}

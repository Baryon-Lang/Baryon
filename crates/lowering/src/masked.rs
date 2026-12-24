//! The loops that copy the elements of an array where a mask is true, `a[mask]`: one counts
//! them, so the result is allocated once, and one copies them. The `selection` module checks
//! the lengths and chooses which selection to build.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue};
use mir::{StatementKind, TerminatorKind};
use syntax::NodeId;

impl<'db> Builder<'db> {
    /// The elements of `source` where `mask` is `True`, into `result`, a rank-1 array: one loop
    /// nest counts them, the array is allocated with that length, and a second copies them in
    /// row-major order. `lengths` are the lengths of both, which the caller has checked to be
    /// equal. An array of rank 1 is copied without a branch
    /// ([`copied_until`](Self::copied_until)).
    pub(crate) fn masked(
        &mut self,
        result: Local,
        source: &Place,
        mask: &Place,
        lengths: &[Operand<'db>],
        node: NodeId,
    ) {
        let int = self.int_type();
        let ty = self.local_type(result);
        let zero = || Rvalue::Use(Operand::Constant(Constant::integer(int, 0)));
        let count = self.temporary(int, node);
        self.assign(Place::from(count), zero(), node);
        self.loop_nest(lengths, &mut Vec::new(), node, &mut |builder, indices| {
            builder.where_set(mask, indices, node, &mut |builder| {
                builder.increment(count, node);
            });
        });
        self.assign(
            Place::from(result),
            Rvalue::NewArray(ty, vec![Operand::Copy(Place::from(count))]),
            node,
        );
        let next = self.temporary(int, node);
        self.assign(Place::from(next), zero(), node);
        if lengths.len() == 1 {
            return self.copied_until(result, (source, mask), (next, count), node);
        }
        self.loop_nest(lengths, &mut Vec::new(), node, &mut |builder, indices| {
            builder.where_set(mask, indices, node, &mut |builder| {
                let from = source.clone().project(Projection::Index(indices.to_vec()));
                let to = Place::from(result).project(Projection::Index(vec![next]));
                builder.assign(to, Rvalue::Use(Operand::Copy(from)), node);
                builder.increment(next, node);
            });
        });
    }

    /// The second loop of [`masked`](Self::masked) for an array of rank 1: copies the elements
    /// of `source` where `mask` is `True` into `result` from the place `next`, 0 at first, up
    /// to `count`, the number of them.
    ///
    /// Every element is stored at the next free place, and the place moves on by 1 only when
    /// the mask is `True`, so an element not chosen is stored over by the one after it. A
    /// branch on the mask instead costs a processor that guesses it wrongly about 8 ns, many
    /// times the rest of the loop when the mask has no pattern; this loop costs the same for
    /// any mask (roadmap 3.13.30). It ends at the last element chosen, so no store is past the
    /// end of `result`.
    fn copied_until(
        &mut self,
        result: Local,
        (source, mask): (&Place, &Place),
        (next, count): (Local, Local),
        node: NodeId,
    ) {
        let int = self.int_type();
        let at = self.temporary(int, node);
        self.assign(
            Place::from(at),
            Rvalue::Use(Operand::Constant(Constant::integer(int, 0))),
            node,
        );
        let header = self.new_block();
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(header);
        let more = self.temporary(self.boolean_type(), node);
        self.assign(
            Place::from(more),
            Rvalue::Binary(
                BinaryOperator::Less,
                Operand::Copy(Place::from(next)),
                Operand::Copy(Place::from(count)),
            ),
            node,
        );
        let (body, end) = (self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Branch {
                condition: Operand::Copy(Place::from(more)),
                then: body,
                otherwise: end,
            },
            node,
        );
        self.start(body);
        let element =
            |array: &Place| Operand::Copy(array.clone().project(Projection::Index(vec![at])));
        let to = Place::from(result).project(Projection::Index(vec![next]));
        self.assign(to, Rvalue::Use(element(source)), node);
        let chosen = self.temporary(int, node);
        self.assign(
            Place::from(chosen),
            Rvalue::Convert(element(mask), int),
            node,
        );
        self.push(
            StatementKind::Assign(
                Place::from(next),
                Rvalue::Binary(
                    BinaryOperator::Add,
                    Operand::Copy(Place::from(next)),
                    Operand::Copy(Place::from(chosen)),
                ),
            ),
            node,
        );
        self.increment(at, node);
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(end);
    }

    /// Runs `then` when the `bool` at `mask[indices]` is `True`, and carries on after it either
    /// way.
    pub(crate) fn where_set(
        &mut self,
        mask: &Place,
        indices: &[Local],
        node: NodeId,
        then: &mut dyn FnMut(&mut Self),
    ) {
        let (set, after) = (self.new_block(), self.new_block());
        let flag = mask.clone().project(Projection::Index(indices.to_vec()));
        self.terminate(
            TerminatorKind::Branch {
                condition: Operand::Copy(flag),
                then: set,
                otherwise: after,
            },
            node,
        );
        self.start(set);
        then(self);
        self.terminate(TerminatorKind::Goto(after), node);
        self.start(after);
    }

    /// Adds 1 to the `i64` counter `local`. It counts elements of an array that exists, so it
    /// cannot overflow.
    pub(crate) fn increment(&mut self, local: Local, node: NodeId) {
        let one = Operand::Constant(Constant::integer(self.int_type(), 1));
        self.push(
            StatementKind::Assign(
                Place::from(local),
                Rvalue::Binary(BinaryOperator::Add, Operand::Copy(Place::from(local)), one),
            ),
            node,
        );
    }
}

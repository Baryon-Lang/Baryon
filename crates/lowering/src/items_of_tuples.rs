//! Parts of a tuple read as new values (language reference, "Tuples", roadmap 1.9.2257): the item
//! `t[i]` at a position known only when the program runs, and the slice `t[i:j:k]`, whose numbers
//! are constants. The checker lets through only items that copy without being asked.

use crate::builder::Builder;
use mir::{Constant, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `node` is a slice of a tuple, or an item of one at a position that is no constant:
    /// both are new values, where `t[0]` names a place in `t`. Asks for the checker's type: a text
    /// array and a frame are stored as tuples too.
    pub(crate) fn is_copied_from_tuple(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Subscript
            && self
                .tree
                .child(node, Role::Value)
                .and_then(|value| self.typed.expression(value))
                .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Tuple(_)))
            && self
                .tree
                .child(node, Role::Index)
                .is_some_and(|index| self.constant_integer(index).is_none())
    }

    /// The part of a tuple that `node` names, of type `ty`, into `place`
    /// ([`is_copied_from_tuple`](Self::is_copied_from_tuple)).
    ///
    /// Cost: a copy of each item read. An item at a position known only when the program runs also
    /// takes the check of the position and one jump.
    pub(crate) fn copy_from_tuple(&mut self, place: Place, ty: Type<'db>, node: NodeId) {
        let (Some(value), Some(index)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Index),
        ) else {
            return;
        };
        let TypeKind::Tuple(items) = self.ty(value).kind(self.db) else {
            return self.unsupported(node, "this tuple");
        };
        let source = self.borrow(value);
        if self.tree.kind(index) == SyntaxKind::Slice {
            self.tuple_slice(place, (&source, items.len()), index, node);
        } else {
            // The items are fields, which no address reaches by number: a switch takes one.
            let count = items.len();
            let length = i128::try_from(count).unwrap_or(i128::MAX);
            let length = Operand::Constant(Constant::integer(self.int_type(), length));
            let position = self.index_within(Some(length), 0, index, false);
            self.tuple_item(node, (&source, count), position, &mut |builder, item| {
                let copy = builder.entry_copy(item, ty, node);
                let value = builder.take(copy, ty);
                builder.assign(place.clone(), Rvalue::Use(value), node);
            });
        }
    }

    /// The slice `slice` of the tuple at `source` of `count` items into `place`. The type of
    /// `node` says how many items the range takes, so only its start and step are worked out.
    fn tuple_slice(
        &mut self,
        place: Place,
        (source, count): (&Place, usize),
        slice: NodeId,
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let number = |role| {
            let written = self.tree.child(slice, role)?;
            self.constant_integer(written)
        };
        let step = number(Role::Step).unwrap_or(1);
        let length = i128::try_from(count).unwrap_or(i128::MAX);
        let last = length - 1;
        let start = match number(Role::Lower) {
            Some(start) if start < 0 => length + start,
            // Backwards, a start at the length is the last item, as in Python.
            Some(start) if step < 0 => start.min(last),
            Some(start) => start,
            None if step < 0 => last,
            None => 0,
        };
        let TypeKind::Tuple(taken) = ty.kind(self.db) else {
            return self.unsupported(node, "this tuple");
        };
        let mut operands = Vec::with_capacity(taken.len());
        for (turn, &item) in (0..).zip(taken) {
            let Ok(field) = u32::try_from(start + step * turn) else {
                return self.unsupported(slice, "this range");
            };
            let part = source.clone().project(Projection::Field(field));
            let copy = self.entry_copy(part, item, node);
            operands.push(self.take(copy, item));
        }
        // Held first, so `t = t[1:]` reads every item of `t` before it writes one.
        let made = Place::from(self.temporary(ty, node));
        self.assign(made.clone(), Rvalue::Aggregate(ty, operands), node);
        let made = self.take(made, ty);
        self.assign(place, Rvalue::Use(made), node);
    }
}

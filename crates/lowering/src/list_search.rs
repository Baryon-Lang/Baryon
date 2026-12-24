//! The list methods that look for a value (language reference, "Lists", roadmap 1.7.58):
//! `xs.index(value)`, which gives its position, and `xs.remove(value)`, which takes it out.
//!
//! Both compare as `value in xs` does and stop at the first element that is equal. A value that
//! is not there ends the program with a panic that names it, as a `dict` key that is missing
//! does; its text is built only on that path.

use crate::builder::Builder;
use crate::item_comparisons::Compared;
use mir::{
    Argument, BinaryOperator, Builtin, Check, Constant, Local, Operand, Piece, Place, Projection,
    Rvalue, TerminatorKind,
};
use syntax::NodeId;
use types::{FormatSpec, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `xs.index(value)` into the `i64` at `place`: the position of the first element equal to
    /// `value`. `bounds` holds what follows the value: the position to start at and the one to
    /// stop before, each counted and kept inside the list as the bounds of a Python slice are.
    ///
    /// Cost: one pass over the elements before the one found.
    pub(crate) fn list_index(
        &mut self,
        place: Place,
        list: NodeId,
        (value, bounds): (NodeId, &[NodeId]),
        node: NodeId,
    ) {
        let held = Compared {
            ty: self.ty(list),
            place: self.borrow(list),
        };
        if let Some(position) = self.position_of(&held, value, bounds, node) {
            let found = Rvalue::Use(Operand::Copy(Place::from(position)));
            self.assign(place, found, node);
        }
    }

    /// `xs.remove(value)`, its `None` result written into `place`: the first element equal to
    /// `value` dropped, and those after it moved down. The list is not touched before the
    /// element is found, so `value` may be one of its own, `xs.remove(xs[0])`.
    ///
    /// Cost: one pass over the elements.
    pub(crate) fn list_remove(&mut self, place: &Place, list: NodeId, value: NodeId, node: NodeId) {
        let ty = self.ty(list);
        let Some(element) = self.list_element(ty, node) else {
            return;
        };
        let Some(list) = self.changed_place(list) else {
            return;
        };
        let held = Compared {
            place: list.clone(),
            ty,
        };
        let Some(position) = self.position_of(&held, value, &[], node) else {
            return;
        };
        let removed = self.temporary(element, node);
        self.take_out(Place::from(removed), list, (ty, element), position, node);
        self.drop_later(removed);
        self.gives_none(place, node);
    }

    /// The position of the first element of the list `held` that equals `value`, in a new local;
    /// the program stops when there is none. `None` after a report.
    fn position_of(
        &mut self,
        held: &Compared<'db>,
        value: NodeId,
        bounds: &[NodeId],
        node: NodeId,
    ) -> Option<Local> {
        let element = self.list_element(held.ty, node)?;
        let sought = Compared {
            ty: self.ty(value),
            place: self.borrow(value),
        };
        let typical = held.part(Projection::Index(Vec::new()), element);
        if !self.items_compare(&sought, &typical, "==", node) {
            return None;
        }
        let int = self.int_type();
        let number = |value| Operand::Constant(Constant::integer(int, value));
        let asked: Vec<Local> = bounds
            .iter()
            .map(|&bound| {
                let operand = self.operand_as(bound, int);
                self.held(int, operand, node)
            })
            .collect();
        let length = self.length(&held.place, held.ty, 0, node);
        for &bound in &asked {
            self.keep_within(bound, &length, node);
        }
        let start = asked
            .first()
            .map_or_else(|| number(0), |&start| Operand::Copy(Place::from(start)));
        let stop = asked
            .get(1)
            .map_or(length, |&stop| Operand::Copy(Place::from(stop)));

        let position = self.held(int, start, node);
        let found = Place::from(self.temporary(self.boolean_type(), node));
        self.decide(&found, false, node);
        let (header, body, next) = (self.new_block(), self.new_block(), self.new_block());
        let end = self.new_block();
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(header);
        let here = Operand::Copy(Place::from(position));
        let more = Place::from(self.temporary(self.boolean_type(), node));
        let test = Rvalue::Binary(BinaryOperator::Less, here.clone(), stop);
        self.assign(more.clone(), test, node);
        self.branch(Operand::Copy(more), (body, end), node);
        self.start(body);
        let item = held.part(Projection::Index(vec![position]), element);
        self.items_equal(&found, &item, &sought, node);
        self.branch(Operand::Copy(found.clone()), (end, next), node);
        self.start(next);
        let after = Rvalue::Binary(BinaryOperator::Add, here, number(1));
        self.assign(Place::from(position), after, node);
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(end);
        self.must_be_there(&found, &sought, value, node);
        Some(position)
    }

    /// Stops the program unless `found` holds, naming the value `sought`, which `value` wrote,
    /// as Python's `repr` writes it.
    fn must_be_there(
        &mut self,
        found: &Place,
        sought: &Compared<'db>,
        value: NodeId,
        node: NodeId,
    ) {
        let (there, missing) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(found.clone()), (there, missing), node);
        self.start(missing);
        let text = match sought.ty.kind(self.db) {
            // `print` writes text that may be missing without quotes, so what is there is
            // written on its own.
            &TypeKind::Optional(inner) if matches!(inner.kind(self.db), TypeKind::Str) => {
                let result = self.temporary(inner, node);
                let present = Place::from(self.temporary(self.boolean_type(), node));
                let given = Rvalue::IsPresent(sought.place.clone());
                self.assign(present.clone(), given, node);
                let (given, absent, join) = (self.new_block(), self.new_block(), self.new_block());
                self.branch(Operand::Copy(present), (given, absent), node);
                self.start(given);
                let inside = sought.part(Projection::Value, inner);
                let text = self.key_text(&inside.place, inner, node);
                self.assign(Place::from(result), Rvalue::Use(text), node);
                self.terminate(TerminatorKind::Goto(join), node);
                self.start(absent);
                let nothing = Rvalue::Format(vec![Piece::Text("None".to_owned())]);
                self.assign(Place::from(result), nothing, node);
                self.terminate(TerminatorKind::Goto(join), node);
                self.start(join);
                Operand::Move(Place::from(result))
            }
            TypeKind::Str | TypeKind::Tuple(_) | TypeKind::Enum(_) => {
                self.key_text(&sought.place, sought.ty, node)
            }
            _ => {
                let shown = self.shown_place(value, sought.place.clone(), sought.ty, false);
                let text = self.temporary(Type::new(self.db, TypeKind::Str), node);
                let pieces = vec![Piece::Value(shown, FormatSpec::default())];
                self.assign(Place::from(text), Rvalue::Format(pieces), node);
                Operand::Move(Place::from(text))
            }
        };
        self.terminate(
            TerminatorKind::Assert {
                condition: Operand::Copy(found.clone()),
                check: Check::ItemPresent { value: text },
                target: there,
            },
            node,
        );
        self.start(there);
    }

    /// Moves the element at `position` of the list at `list`, whose type and element type are
    /// `types`, into `place`, and those after it down.
    ///
    /// Cost: one pass over the elements after the position.
    pub(crate) fn take_out(
        &mut self,
        place: Place,
        list: Place,
        (ty, element): (Type<'db>, Type<'db>),
        position: Local,
        node: NodeId,
    ) {
        let length = self.length(&list, ty, 0, node);
        let one = Operand::Constant(Constant::integer(self.int_type(), 1));
        let end = self.computed(BinaryOperator::Subtract, length, one, node);
        self.carry(&list, element, (position, end), BinaryOperator::Add, node);
        self.builtin_call(Builtin::Pop, vec![Argument::InOut(list)], place, node);
    }
}

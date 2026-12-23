//! The methods of a list (language reference, "Lists"), and those that put it in another order
//! or count in it (roadmap 1.7.48): `xs.sort()`, `xs.reverse()` and `xs.count(value)`.

use crate::builder::Builder;
use crate::item_comparisons::Compared;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Constant, ConstantValue, Operand, Place, Projection,
    Rvalue, TerminatorKind,
};
use syntax::NodeId;
use types::{Type, TypeKind};

impl Builder<'_> {
    /// `list.method(arguments)` into `place`, the arguments in the order written.
    pub(crate) fn list_method(
        &mut self,
        place: Place,
        method: &str,
        (list, arguments): (NodeId, &[NodeId]),
        node: NodeId,
    ) {
        match (method, arguments) {
            ("append", &[value]) => self.list_append(place, list, value, node),
            ("insert", &[index, value]) => self.list_insert(&place, list, (index, value), node),
            ("extend", &[values]) => self.list_extend(&place, list, values, node),
            ("pop", []) => self.list_pop(place, list, node),
            ("pop", &[index]) => self.list_pop_at(place, list, index, node),
            ("clear", []) => self.list_clear(&place, list, node),
            ("copy", []) => self.list_copy(&place, list, node),
            ("sort", [] | [_]) => self.list_sort(place, list, arguments.first().copied(), node),
            ("reverse", []) => self.list_reverse(&place, list, node),
            ("count", &[value]) => self.list_count(&place, list, value, node),
            _ => self.unsupported(node, "this method of a list"),
        }
    }

    /// `xs.sort()` or `xs.sort(reverse=flag)`, its `None` result written into `place`: the list
    /// sorted where it is, in the order `sorted` gives.
    ///
    /// Cost: O(n log n) comparisons, and no copy of the list.
    fn list_sort(&mut self, place: Place, list: NodeId, reverse: Option<NodeId>, node: NodeId) {
        if let Some(list) = self.changed_place(list) {
            self.sort_in_place(place, list, reverse, node);
        }
    }

    /// Sorts the list at `list` with [`Builtin::Sort`], which is stable and puts every float NaN
    /// last, writing `None` into `place`. `reverse` is a `bool`, `False` when left out.
    pub(crate) fn sort_in_place(
        &mut self,
        place: Place,
        list: Place,
        reverse: Option<NodeId>,
        node: NodeId,
    ) {
        let boolean = self.boolean_type();
        let flag = match reverse {
            Some(reverse) => self.operand_as(reverse, boolean),
            None => Operand::Constant(Constant {
                ty: boolean,
                value: ConstantValue::Bool(false),
            }),
        };
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Sort),
            arguments: vec![Argument::InOut(list), Argument::Owned(flag)],
            destination: place,
            target: next,
            error: None,
        });
    }

    /// `xs.reverse()`, its `None` result written into `place`: every element moved from the end
    /// of the list to that of a new one, which then takes the list's place. It works for elements
    /// of any type, since none is ever copied or left behind.
    ///
    /// Cost: one pass over the elements, with the appends that grow the new list.
    fn list_reverse(&mut self, place: &Place, list: NodeId, node: NodeId) {
        let ty = self.ty(list);
        let TypeKind::List(element) = *ty.kind(self.db) else {
            return self.unsupported(node, "`reverse` of anything but a list");
        };
        let Some(source) = self.changed_place(list) else {
            return;
        };
        let nothing = Type::new(self.db, TypeKind::None);
        let length = self.length(&source, ty, 0, node);
        let turned = Place::from(self.temporary(ty, node));
        self.assign(turned.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, _| {
            let taken = Place::from(builder.temporary(element, node));
            builder.then(node, |next| TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::Pop),
                arguments: vec![Argument::InOut(source.clone())],
                destination: taken.clone(),
                target: next,
                error: None,
            });
            let value = if builder.is_copy(element) {
                Operand::Copy(taken)
            } else {
                Operand::Move(taken)
            };
            let done = Place::from(builder.temporary(nothing, node));
            builder.then(node, |next| TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::Append),
                arguments: vec![Argument::InOut(turned.clone()), Argument::Owned(value)],
                destination: done,
                target: next,
                error: None,
            });
        });
        self.replace(source, Operand::Move(turned), node);
        let result = Constant {
            ty: nothing,
            value: ConstantValue::None,
        };
        self.assign(place.clone(), Rvalue::Use(Operand::Constant(result)), node);
    }

    /// `xs.count(value)` into the `i64` at `place`: how many elements equal `value`, compared as
    /// `value in xs` compares them.
    ///
    /// Cost: one pass over the elements.
    fn list_count(&mut self, place: &Place, list: NodeId, value: NodeId, node: NodeId) {
        let ty = self.ty(list);
        let TypeKind::List(element) = *ty.kind(self.db) else {
            return self.unsupported(node, "`count` of anything but a list");
        };
        let held = Compared {
            place: self.borrow(list),
            ty,
        };
        let sought = Compared {
            ty: self.ty(value),
            place: self.borrow(value),
        };
        let typical = held.part(Projection::Index(Vec::new()), element);
        if !self.items_compare(&sought, &typical, "==", node) {
            return;
        }
        let int = self.int_type();
        let number = |value| Operand::Constant(Constant::integer(int, value));
        let count = Place::from(self.held(int, number(0), node));
        let equal = Place::from(self.temporary(self.boolean_type(), node));
        let length = self.length(&held.place, ty, 0, node);
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, indices| {
            let item = held.part(Projection::Index(indices.to_vec()), element);
            builder.items_equal(&equal, &sought, &item, node);
            let (add, next) = (builder.new_block(), builder.new_block());
            builder.branch(Operand::Copy(equal.clone()), (add, next), node);
            builder.start(add);
            let more = Rvalue::Binary(BinaryOperator::Add, Operand::Copy(count.clone()), number(1));
            builder.assign(count.clone(), more, node);
            builder.terminate(TerminatorKind::Goto(next), node);
            builder.start(next);
        });
        self.assign(place.clone(), Rvalue::Use(Operand::Copy(count)), node);
    }
}

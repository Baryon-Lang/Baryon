//! The methods of a list (language reference, "Lists"), and those that put it in another order
//! or count in it (roadmap 1.7.48): `xs.sort()`, `xs.reverse()` and `xs.count(value)`.

use crate::builder::Builder;
use crate::item_comparisons::Compared;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Constant, ConstantValue, Operand, PathMethod, Place,
    Projection, Rvalue, TerminatorKind,
};
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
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
            ("extend", &[other]) => self.list_extend(place, list, other, node),
            ("pop", []) => self.list_pop(place, list, node),
            ("pop", &[index]) => self.list_pop_at(place, list, index, node),
            ("clear", []) => self.list_clear(&place, list, node),
            ("copy", []) => self.built_copy(place, list, node),
            ("sort", _) => self.list_sort(place, list, node),
            ("reverse", []) => self.list_reverse(&place, list, node),
            ("index", &[value, ref bounds @ ..]) => {
                self.list_index(place, list, (value, bounds), node);
            }
            ("remove", &[value]) => self.list_remove(&place, list, value, node),
            ("count", &[value]) => self.list_count(&place, list, value, node),
            _ => self.unsupported(node, "this method of a list"),
        }
    }

    /// `xs.sort()`, its `None` result written into `place`: the list sorted where it is, in the
    /// order `sorted` gives, with `reverse=` from the largest and with `key=` by what a function
    /// gives (the `sort_keys` module).
    ///
    /// Cost: O(n log n) comparisons, and no copy of the list.
    fn list_sort(&mut self, place: Place, list: NodeId, node: NodeId) {
        let Some(list_place) = self.changed_place(list) else {
            return;
        };
        let ty = self.ty(list);
        let key = self.keyword_of(node, "key");
        let tuples = matches!(ty.kind(self.db), TypeKind::List(element)
            if matches!(element.kind(self.db), TypeKind::Tuple(_)));
        if key.is_some() || tuples {
            self.sort_by_key(&place, (&list_place, ty), key, node);
        } else {
            let Some(element) = self.list_element(ty, node) else {
                return;
            };
            self.sort_in_place(place, (list_place, element), node);
        }
    }

    /// Sorts the list at `list`, of `element`s, with [`Builtin::Sort`], which is stable and puts
    /// every float NaN last, or, of `Path`s, part by part with [`PathMethod::Sort`]; writes `None`
    /// into `place`. The call `node` may give `reverse=`.
    pub(crate) fn sort_in_place(
        &mut self,
        place: Place,
        (list, element): (Place, Type<'db>),
        node: NodeId,
    ) {
        let flag = self.reversed_flag(node);
        let sort = if self.is_path(element) {
            Builtin::Path(PathMethod::Sort)
        } else {
            Builtin::Sort
        };
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Builtin(sort),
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
        let turned = Place::from(self.temporary(ty, node));
        self.assign(turned.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        self.move_elements(&source, &turned, element, node);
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
            builder.items_equal(&equal, &item, &sought, node);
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

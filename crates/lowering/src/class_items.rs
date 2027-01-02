//! Indexing and length on a struct of the program's own, each of which the checker recorded as a
//! call of the struct's method (decision 0101): `x[i]` as `x.__getitem__(i)`, `x[i] = v` as
//! `x.__setitem__(i, v)`, `del x[i]` as `x.__delitem__(i)` and `len(x)` as `x.__len__()`.
//!
//! A read is built as a struct's operator is (the `struct_operators` module), and so is
//! `v in x`. An assignment and a `del` are built as a library's store is
//! ([`Builder::library_store`]): the value is computed first, then `x`, then the index, as in
//! Python. What needs a form of its own is here: `x[i] += v`, which computes `x` and `i` once for
//! two calls, and the check that a length is not negative.

use crate::builder::Builder;
use crate::evaluation_order::Evaluated;
use mir::{BinaryOperator, Check, Constant, Local, Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `node` is a subscript the checker recorded as a call of a struct's method: a
    /// read, or the target of an assignment or a `del`.
    pub(crate) fn is_class_item(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Subscript && self.is_operator_call(node)
    }

    /// Whether `node` is `len(x)` on a struct, which calls its `__len__`. Calling the method by
    /// name, `x.__len__()`, is an ordinary call.
    pub(crate) fn is_class_length(&self, node: NodeId) -> bool {
        self.operator_method(node) == Some("__len__") && self.calls_by_name(node)
    }

    /// Whether `node` is `float(x)`, `int(x)` or `bool(x)` on a struct, which calls its
    /// `__float__`, `__int__` or `__bool__`.
    pub(crate) fn is_class_conversion(&self, node: NodeId) -> bool {
        matches!(
            self.operator_method(node),
            Some("__float__" | "__int__" | "__bool__")
        ) && self.calls_by_name(node)
    }

    /// Whether the call `node` is of a function by its plain name, not of a method.
    fn calls_by_name(&self, node: NodeId) -> bool {
        self.tree
            .child(node, Role::Function)
            .is_some_and(|function| self.tree.kind(function) == SyntaxKind::Name)
    }

    /// `len(x)` on a struct into `place`: what `__len__` gives, after a check that it is not
    /// negative, where Python raises `ValueError`.
    pub(crate) fn class_length(&mut self, place: Place, node: NodeId) {
        let int = self.int_type();
        let length = self.temporary(int, node);
        self.call(Place::from(length), node);
        self.non_negative(length, Check::NonNegativeLength, node);
        self.assign(place, Rvalue::Use(Operand::Copy(Place::from(length))), node);
    }

    /// Makes `check` at `node`: that the `int` in `value`, such as the length a struct's
    /// `__len__` gave, is not negative.
    pub(crate) fn non_negative(&mut self, value: Local, check: Check<'db>, node: NodeId) {
        let int = self.int_type();
        let value = Operand::Copy(Place::from(value));
        let valid = self.temporary(self.boolean_type(), node);
        let zero = Operand::Constant(Constant::integer(int, 0));
        let test = Rvalue::Binary(BinaryOperator::GreaterEqual, value, zero);
        self.assign(Place::from(valid), test, node);
        self.then(node, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(valid)),
            check,
            target,
        });
    }

    /// `target op= value` where `target` is `x[i]` on a struct. In order: `x` and `i`, the read
    /// of the item, `value`, the operator, and the call of `__setitem__` with the new item, for
    /// which `target` stands. `x` and `i` are read from where they were computed both times.
    pub(crate) fn class_item_augmented(&mut self, statement: NodeId, target: NodeId) {
        let (Some(receiver), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let holder = self.borrow(receiver);
        self.evaluated.insert(receiver, Evaluated::Place(holder));
        if !self.is_literal(index) {
            self.evaluate_index(index);
        }
        let item = self.updated_item(statement, target);
        self.evaluated.insert(target, Evaluated::Value(item));
        self.item_store(statement);
        self.forget_evaluated(&[receiver, index, target]);
    }

    /// The new item of `target op= value`, the statement `statement`, in a temporary.
    ///
    /// The operator works in place on a temporary that holds the item read. An element that
    /// owns memory and is handed out by `Borrow` cannot be moved there: an operator method that
    /// gives a new value reads it where it is, and for any other operator, `__iadd__` included,
    /// the temporary holds a copy of it (the checker's `item_updates` module).
    fn updated_item(&mut self, statement: NodeId, target: NodeId) -> Local {
        let ty = self.ty(target);
        let lent = self.is_class_element(target) && !self.is_copy(ty);
        if lent && self.is_operator_call(statement) && !self.changes_in_place(statement) {
            let element = self.borrow(target);
            self.evaluated.insert(target, Evaluated::Place(element));
            let result = self.temporary(ty, statement);
            self.call(Place::from(result), statement);
            self.drop_later(result);
            return result;
        }
        let item = if lent {
            let element = self.borrow(target);
            let copy = if self.is_array(ty) {
                self.copy_view(element, ty, target)
            } else {
                self.built_copy_of(element, ty, target).local
            };
            self.drop_later(copy);
            copy
        } else {
            let item = self.temporary(ty, target);
            self.build_temporary(item, ty, target);
            item
        };
        self.evaluated.insert(target, Evaluated::Value(item));
        self.augmented(statement);
        item
    }

    /// The write that ends the in-place operator `statement` on an item of a class, its call of
    /// `__setitem__`, once the parts of the target and the new item are computed.
    fn item_store(&mut self, statement: NodeId) {
        let Some(store) = self.typed.item_store(statement) else {
            return self.unsupported(statement, "this target of an in-place operator");
        };
        let Callee::Method(item) = store.call.callee else {
            return self.unsupported(statement, "this target of an in-place operator");
        };
        let given: Vec<Option<NodeId>> = (store.call.arguments.iter())
            .map(|argument| argument.map(|key| key.0))
            .collect();
        let nothing = Type::new(self.db, TypeKind::None);
        let result = Place::from(self.temporary(nothing, statement));
        let arguments = (store.call.type_arguments.clone(), &given[..]);
        self.function_call(result, item, arguments, &store.errors, statement);
    }

    /// Stores the part at `source`, of type `from`, in the item `target`, `x[i]` on a struct: the
    /// call of `__setitem__` the checker recorded there, for which `target` stands for the value
    /// (the checker's `item_parts` module).
    ///
    /// The part moves into a temporary first. It is dropped after the call unless `__setitem__`
    /// takes it, and with the rest when `x`, `i` or the call raises.
    pub(crate) fn class_part_store(&mut self, target: NodeId, source: Place, from: Type<'db>) {
        self.enter();
        let part = self.temporary(from, target);
        let value = self.take(source, from);
        self.assign(Place::from(part), Rvalue::Use(value), target);
        self.drop_later(part);
        self.evaluated.insert(target, Evaluated::Value(part));
        self.library_store(target);
        self.forget_evaluated(&[target]);
        self.leave(target);
    }

    /// Computes `index` once, for the two calls of an in-place operator: a copy type into a
    /// temporary, so the operator's value cannot change it in between, and anything else where
    /// it is, or into a temporary the statement drops.
    fn evaluate_index(&mut self, index: NodeId) {
        let ty = self.ty(index);
        let found = if self.is_copy(ty) {
            let local = self.temporary(ty, index);
            self.write(Place::from(local), ty, index);
            Evaluated::Value(local)
        } else {
            let place = self.borrow(index);
            // A slice or a character has a temporary of its own, which a key that is taken
            // moves out; a place such as `names[i]` is read where it is.
            if self.is_text_subscript(index) || self.is_list_slice(index) {
                Evaluated::Value(place.local)
            } else {
                Evaluated::Place(place)
            }
        };
        self.evaluated.insert(index, found);
    }
}

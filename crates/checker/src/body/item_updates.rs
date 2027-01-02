//! `x[i] += v` and the other in-place operators on an item of a struct of the program's own
//! (decision 0101, point 1; roadmap 3.34.6): the item is read with `__getitem__`, the operator
//! works on it, and `__setitem__` stores the result, with `x` and `i` computed once.
//!
//! The operator follows the rules of any in-place operator. On a struct it is a call of the
//! item's `__iadd__`, `__add__` or the value's `__radd__` (the `struct_operators` module),
//! recorded at the statement. The write is a second call of the same statement, so it has a map
//! of its own, [`item_stores`](types::TypedBody::item_stores).
//!
//! An element handed out by `Borrow` stays where it is, and `__setitem__` takes a value, so the
//! operator cannot work on the element itself. An operator method that gives a new value only
//! reads the element. Before any other operator the element is copied, which costs what
//! `x[i] = x[i] + v` does: a `str`, a list, a set, a dict or an array of numbers, and a struct
//! whose `__iadd__` changes it. In Python `__iadd__` changes the element itself and `__setitem__`
//! then stores it where it was, which leaves the class holding the same item.

use super::Body;
use super::operator_methods::Operand;
use super::relations;
use crate::copies::no_copy;
use syntax::{NodeId, Role};
use types::{Callee, Declaration, ItemStore, Key, Mode, TypeKind};

impl<'db> Body<'db> {
    /// Checks `target op= value`, the statement `statement`, where `target`, an item of type
    /// `current`, is checked already as a call of `__getitem__`: the operator, then the write
    /// with `__setitem__`, whose call has `target` standing for the new item.
    pub(super) fn class_item_augmented(
        &mut self,
        statement: NodeId,
        (target, current): Operand<'db>,
        value: NodeId,
    ) {
        let (Some(receiver), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let (Some(base), Some(found)) = (
            self.typed.expressions.get(&Key(receiver)).copied(),
            self.typed.expressions.get(&Key(index)).copied(),
        ) else {
            return;
        };
        let before = self.lowerer.diagnostics.len();
        self.augmented_value(statement, (target, current), value);
        if self.lowerer.diagnostics.len() > before {
            return;
        }
        if self.is_class_element(target) && self.moves(current) {
            self.element_updated(statement, (target, current));
            if self.lowerer.diagnostics.len() > before {
                return;
            }
        }
        let Some(method) = self.store_method(target, base, (index, target)) else {
            return;
        };
        let takes = method.1.parameters[2].ty;
        if !relations::compatible(self.db, takes, current) {
            let message = format!(
                "`__setitem__` takes `{}`, but `__getitem__` gives `{}`",
                self.show(takes),
                self.show(current)
            );
            let hint = "an in-place operator writes back the type it reads";
            self.lowerer
                .error(target, &message, "read and written here", Some(hint));
            return;
        }
        self.written_through(target);
        let arguments = [(index, found), (target, current)];
        let returns = method.1.returns;
        let receiver = (receiver, base);
        let Some(call) = self.changing_call(statement, "__setitem__", method, receiver, &arguments)
        else {
            return;
        };
        let errors = match returns.kind(self.db) {
            TypeKind::Fallible { errors, .. } => errors.clone(),
            _ => Vec::new(),
        };
        if !errors.is_empty() {
            self.propagate(statement, "`__setitem__` can fail with", &errors);
        }
        let store = ItemStore { call, errors };
        self.typed.item_stores.insert(Key(statement), store);
    }

    /// Reports the statement `statement`, whose operator is checked, when it would have to change
    /// the element `target`, of type `ty`, that a `Borrow` hands out, and no copy of it is made.
    fn element_updated(&mut self, statement: NodeId, (target, ty): Operand<'db>) {
        let text = self.tree.text(target, self.text);
        if let Some(call) = self.typed.calls.get(&Key(statement)) {
            // An in-place method, `__iadd__`, changes its first argument, and any other reads it.
            let in_place = match call.callee {
                Callee::Method(item) => matches!(
                    &self.db.declaration(item).declaration,
                    Declaration::Function(signature) if signature.parameters.first()
                        .is_some_and(|parameter| parameter.mode == Mode::InOut)
                ),
                _ => false,
            };
            let Some(why) = no_copy(self.db, self.lowerer.package, ty).filter(|_| in_place) else {
                return;
            };
            let symbol = self.tree.node(statement).operator().symbol();
            let message = format!(
                "`{symbol}=` changes a copy of `{text}`, and `{}` has no copy",
                self.show(ty)
            );
            let reason = why.note(self.db);
            self.lowerer
                .error(statement, &message, "copied here", Some(&reason));
            return;
        }
        let copied = match ty.kind(self.db) {
            TypeKind::Str | TypeKind::List(_) | TypeKind::Dict { .. } => true,
            TypeKind::Array { element, .. } => {
                matches!(element.kind(self.db), TypeKind::Primitive(_))
            }
            _ => ty.set_item(self.db).is_some(),
        };
        if copied && self.copy_built(ty) {
            return;
        }
        let message = format!(
            "an in-place operator on a `{}` handed out by `Borrow` is not built yet",
            self.show(ty)
        );
        let hint = format!("write it as an assignment: `{text} = {text} + v`");
        self.lowerer
            .error(statement, &message, "not built yet", Some(&hint));
    }
}

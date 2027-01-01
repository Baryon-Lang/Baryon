//! `__getitem__` that hands out an element of its struct, `-> Borrow[T]` (decision 0101, point
//! 8): what its `return`s may name.
//!
//! The compiled method gives back where the element is, never a reference to it: the indices in
//! `return self.children[i]`. The caller knows the fields and goes there as it goes to a list's
//! element, so every `return` must name the same part of `self`, by the same fields and any
//! indices. A part is reached through fields, elements of a list, an array or a `dict`, items of a
//! tuple at a constant index, elements that the class of a field hands out in turn,
//! `return self.rows[i]`, and the value of an optional field that a `match` found present:
//!
//! ```text
//! error: `Borrow[T]` returns a part of `self`
//! ```

use super::{Body, relations};
use crate::embed::{self, Lookup, Own};
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Declaration, Key, Type, TypeKind, Value};

impl<'db> Body<'db> {
    /// Checks `return value` in a `__getitem__` that returns `Borrow[expected]`. The value stays
    /// where it is: it is neither moved nor copied.
    pub(super) fn return_borrowed(&mut self, value: NodeId, expected: Type<'db>) {
        let found = self.expression(value, Some(expected));
        if matches!(found.kind(self.db), TypeKind::Unknown) {
            return;
        }
        if found != expected {
            // No conversion can be made in place.
            if relations::compatible(self.db, expected, found) {
                let message = format!(
                    "`Borrow[{}]` cannot hand out a `{}`",
                    self.show(expected),
                    self.show(found)
                );
                self.lowerer.error(
                    value,
                    &message,
                    "would be converted",
                    Some("the element is handed out where it is, so its type is the one returned"),
                );
            } else {
                self.expect(value, expected, found, "the function returns");
            }
            return;
        }
        let Some(path) = self.borrowed_path(value) else {
            return self.not_a_part(value);
        };
        match &self.borrowed {
            None => self.borrowed = Some((value, path)),
            Some((first, earlier)) if *earlier != path => {
                let message = format!(
                    "every `return` of a `Borrow[T]` names the same part of `self`, here `{}`",
                    self.tree.text(*first, self.text)
                );
                self.lowerer.error(
                    value,
                    &message,
                    "another part",
                    Some(
                        "only the indices may differ; naming different fields is not built yet \
                         (decision 0101)",
                    ),
                );
            }
            Some(_) => {}
        }
    }

    /// Reports `value`, returned as a `Borrow[T]`, as no part of `self` that can be handed out.
    fn not_a_part(&mut self, value: NodeId) {
        self.lowerer.error(
            value,
            "`Borrow[T]` returns a part of `self`",
            "not a part of `self`",
            Some(
                "return a field of `self` or an element of one, `self.children[i]`; for a new \
                 value, or a loop variable, return `T` without `Borrow` (decision 0101)",
            ),
        );
    }

    /// Reports the call `node` of `callee`, a `__getitem__` that returns `Borrow[T]`, by its name:
    /// a call gives a value of its own, and this one has none to give.
    pub(super) fn borrowed_by_name(&mut self, node: NodeId, callee: &str) -> Type<'db> {
        let message = format!("a `{callee}` that returns `Borrow[T]` is not called by name");
        self.lowerer.error(
            node,
            &message,
            "called here",
            Some("write `x[i]`, which names the element where it is (decision 0101)"),
        )
    }

    /// Whether `node` is `x[i]` on a struct whose `__getitem__` returns `Borrow[T]`: the element
    /// itself, a place in `x` as a list's element is.
    pub(super) fn is_class_element(&self, node: NodeId) -> bool {
        self.item_call(node) == Some(true)
    }

    /// Whether `node` is `x[i]` on a struct whose `__getitem__` gives a new value.
    pub(super) fn is_class_item(&self, node: NodeId) -> bool {
        self.item_call(node) == Some(false)
    }

    /// For `x[i]` on a struct, whether its `__getitem__` returns `Borrow[T]`; `None` for any
    /// other node.
    fn item_call(&self, node: NodeId) -> Option<bool> {
        if self.tree.kind(node) != SyntaxKind::Subscript {
            return None;
        }
        let Callee::Method(item) = self.typed.calls.get(&Key(node))?.callee else {
            return None;
        };
        match &self.db.declaration(item).declaration {
            Declaration::Function(signature) => Some(signature.borrows),
            _ => None,
        }
    }

    /// The `Name` node of the `__getitem__` that `x[i]` on a struct calls; `None` for any other
    /// node.
    pub(super) fn item_method(&self, node: NodeId) -> Option<NodeId> {
        self.item_call(node)?;
        match self.typed.calls.get(&Key(node))?.callee {
            Callee::Method(item) => Some(item.name(self.db)),
            _ => None,
        }
    }

    /// The type of the element `x[i]` names, where `x` has type `base`, whatever the index: the
    /// one every `__getitem__` of its class hands out. `None` when one gives a new value, or
    /// they differ.
    pub(super) fn handed_out(&self, base: Type<'db>) -> Option<Type<'db>> {
        let mut found = None;
        for (_, signature) in self.operator_methods(base, "__getitem__") {
            let ty = self.operator_value(&signature);
            if !signature.borrows || found.is_some_and(|earlier| earlier != ty) {
                return None;
            }
            found = Some(ty);
        }
        found
    }

    /// The steps from `self` to the value inside an optional field, for the capture `name` of
    /// `match self.table:`, `case None:`, `case name:`. `None` for any other name, and for a
    /// `match` on an element: its index would not be among those the method gives back.
    fn captured_path(&mut self, name: NodeId) -> Option<Vec<String>> {
        let Some(&Definition::Local(binding)) = self.lowerer.definition(name) else {
            return None;
        };
        self.captures.get(&binding)?;
        let subject = self.tree.captured_whole(name, |other| {
            matches!(self.lowerer.definition(other), Some(&Definition::Local(found)) if found == binding)
        })?;
        let held = self.typed.expressions.get(&Key(name)).copied()?;
        let whole = self.typed.expressions.get(&Key(subject)).copied()?;
        if !matches!(whole.kind(self.db), TypeKind::Optional(inside) if *inside == held) {
            return None;
        }
        let mut path = self.borrowed_path(subject)?;
        if path.iter().any(|step| step.starts_with("[]")) {
            return None;
        }
        path.push("value".to_owned());
        Some(path)
    }

    /// The steps from `self` to the part `node` names, a field's name, `[]` for an element, with
    /// the method that hands it out for an element of a class, or `[k]` for a tuple's item,
    /// outermost first; `None` when `node` names no part of `self`, or
    /// `self` whole.
    fn borrowed_path(&mut self, node: NodeId) -> Option<Vec<String>> {
        let base = self.tree.child(node, Role::Value)?;
        let mut path = if self.tree.kind(base) == SyntaxKind::Name {
            if self.tree.text(base, self.text) == "self" {
                Vec::new()
            } else {
                self.captured_path(base)?
            }
        } else {
            self.borrowed_path(base)?
        };
        let held = self.typed.expressions.get(&Key(base)).copied()?;
        let read = self.typed.expressions.get(&Key(node)).copied()?;
        let (step, declared) = match self.tree.kind(node) {
            SyntaxKind::Attribute => {
                let TypeKind::Struct(nominal) = held.kind(self.db) else {
                    return None;
                };
                let name = self.tree.child(node, Role::Attribute)?;
                let name = self.tree.text(name, self.text);
                let Lookup::Found {
                    member: Own::Field(ty),
                    ..
                } = embed::lookup(self.db, self.lowerer.package, nominal, name)
                else {
                    return None;
                };
                (name.to_owned(), ty)
            }
            SyntaxKind::Subscript if !self.is_view(node) && !self.is_selection(node) => {
                let element = "[]".to_owned();
                match held.kind(self.db) {
                    TypeKind::List(item)
                    | TypeKind::Array { element: item, .. }
                    | TypeKind::Fixed { element: item, .. } => (element, *item),
                    TypeKind::Dict { value, .. } => (element, *value),
                    // Each method of the class may hand out another part of it.
                    TypeKind::Struct(_) if self.is_class_element(node) => {
                        let method = self.item_method(node)?;
                        let methods = self.operator_methods(held, "__getitem__");
                        let (_, signature) = methods
                            .into_iter()
                            .find(|(item, _)| item.name(self.db) == method)?;
                        let step = format!("{element} by {method:?}");
                        (step, self.operator_value(&signature))
                    }
                    TypeKind::Tuple(items) => {
                        let index = self.tree.child(node, Role::Index)?;
                        let Some(Value::Integer(position)) = self.lowerer.evaluate_quietly(index)
                        else {
                            return None;
                        };
                        let count = i64::try_from(items.len()).ok()?;
                        let position = position + if position < 0 { count } else { 0 };
                        let item = items.get(usize::try_from(position).ok()?)?;
                        (format!("[{position}]"), *item)
                    }
                    _ => return None,
                }
            }
            _ => return None,
        };
        // A part read as another type than it is declared with, such as a `T | None` narrowed to
        // `T`, is not the part itself.
        if declared != read {
            return None;
        }
        path.push(step);
        Some(path)
    }
}

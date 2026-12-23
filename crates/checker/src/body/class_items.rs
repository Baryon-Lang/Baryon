//! Indexing, membership and length on a struct of the program's own (decision 0101, roadmap
//! 3.34.3), each a call of the method Python names for it, found before the program runs:
//!
//! - `x[i]` calls `x.__getitem__(i)`, which gives a new value, or the element itself where it
//!   returns `Borrow[T]` (the `borrowed_items` module).
//! - `x[i] = v` calls `x.__setitem__(i, v)` and `del x[i]` calls `x.__delitem__(i)`. Both change
//!   `x`, through `self: InOut[Self]`.
//! - `x[i] += v` reads with `__getitem__`, adds, and writes with `__setitem__`, computing `x` and
//!   `i` once.
//! - `v in x` calls `x.__contains__(v)`, and `len(x)` calls `x.__len__()`.
//!
//! The index arrives as written: `x[-1]` passes -1, and `x[i, j]` one tuple. A class may define
//! `__getitem__`, `__setitem__`, `__delitem__` and `__contains__` once for each type of index
//! (decision 0086). Each call is recorded at the node that asks for it, the subscript, the
//! comparison's link, the `len` call or, for the write of `x[i] += v`, the statement, and
//! lowering builds it as it builds any call.
//!
//! The exclusivity checks take `x[i]` for a place in `x`, as they take a list's element, though
//! it is a new value: `push(x, x[0])` is an error where `push` changes `x`. An assignment is no
//! such call, so `x[0] = x[1]` is allowed: the value is computed before `x` changes.

use super::calls::Arguments;
use super::exclusive::Passed;
use super::operator_methods::{Method, Operand};
use super::{Body, relations};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Call, Callee, Key, Mode, Primitive, Type, TypeKind};

/// How `__getitem__` and `__contains__` take the value they are called on and their argument:
/// both read.
const READS: [Mode; 2] = [Mode::Borrow, Mode::Borrow];

impl<'db> Body<'db> {
    /// The type of `value[index]` at `node`, where `value` has type `base`, after recording the
    /// call of the class's `__getitem__`; `None` when `base` is not a struct that defines one.
    pub(super) fn class_item(
        &mut self,
        node: NodeId,
        value: NodeId,
        base: Type<'db>,
    ) -> Option<Type<'db>> {
        let methods = self.class_methods(base, "__getitem__");
        let first = methods.first()?;
        let index = self.tree.child(node, Role::Index)?;
        if first.1.borrows && self.trait_of(base).is_some() {
            // Where the element is depends on the type that implements the trait.
            self.expression(index, None);
            let message = "an element handed out by `Borrow` through a trait is not built yet";
            let hint = "let the trait's `__getitem__` return a new value, or take the class itself";
            return Some(
                self.lowerer
                    .error(node, message, "not built yet", Some(hint)),
            );
        }
        if let Some(error) = self.unbuilt_index(index) {
            return Some(error);
        }
        let expected = match (methods.len(), first.1.parameters.as_slice()) {
            (1, [_, parameter]) => Some(parameter.ty),
            _ => None,
        };
        let found = self.expression(index, expected);
        if matches!(found.kind(self.db), TypeKind::Unknown) {
            return Some(found);
        }
        let Some(method) = self.operator_method(base, "__getitem__", (index, found)) else {
            return Some(self.no_item_method(index, "__getitem__", base, found));
        };
        let operands = [(value, base), (index, found)];
        Some(self.operator_call(node, "__getitem__", method, &operands, &READS))
    }

    /// The type of `len(argument)` at the call `node`, where `argument` has type `ty`, after
    /// recording the call of the class's `__len__`; `None` when `ty` is not a struct that
    /// defines one.
    pub(super) fn class_length(
        &mut self,
        node: NodeId,
        argument: NodeId,
        ty: Type<'db>,
    ) -> Option<Type<'db>> {
        let method = self.class_methods(ty, "__len__").into_iter().next()?;
        if self.operator_value(&method.1) != self.int_type() {
            return Some(self.wrong_result(node, "__len__", "int", &method));
        }
        Some(self.operator_call(node, "__len__", method, &[(argument, ty)], &[Mode::Borrow]))
    }

    /// Checks `left in right` or `left not in right`, the link `link` of the comparison `chain`,
    /// where `right` is a struct, recording the call of its `__contains__`. Returns `false`,
    /// doing nothing, for any other comparison and for a class without the method.
    pub(super) fn class_contains(
        &mut self,
        (chain, link): (NodeId, NodeId),
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> bool {
        if !matches!(operator, Operator::In | Operator::NotIn)
            || self.class_methods(right.1, "__contains__").is_empty()
        {
            return false;
        }
        if self.tree.children_with(chain, Role::Item).count() > 1 {
            let message = "a chain of comparisons with a struct in it is not built yet";
            let hint = "compare one pair at a time and join them with `and`";
            self.lowerer
                .error(chain, message, "not built yet", Some(hint));
            return true;
        }
        if matches!(left.1.kind(self.db), TypeKind::Unknown) {
            return true;
        }
        let Some(method) = self.operator_method(right.1, "__contains__", left) else {
            self.no_item_method(left.0, "__contains__", right.1, left.1);
            return true;
        };
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        if self.operator_value(&method.1) == boolean {
            self.operator_call(link, "__contains__", method, &[right, left], &READS);
        } else {
            self.wrong_result(link, "__contains__", "bool", &method);
        }
        true
    }

    /// Checks `target = value` where `target` is `x[i]` and `x` is a struct of
    /// the program's own, or one with a `__getitem__`, recording the call of `__setitem__` at
    /// `target`.
    /// Returns `false`, doing nothing, for any other target.
    ///
    /// The value is checked first, then `x`, then the index, the order they are computed in.
    pub(super) fn class_store(&mut self, target: NodeId, value: NodeId) -> bool {
        if self.tree.kind(target) != SyntaxKind::Subscript {
            return false;
        }
        let (Some(receiver), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return false;
        };
        let Some(base) = self.place_type(receiver).filter(|&base| {
            !self.is_header(base)
                && (self.class_hint(base, "__setitem__").is_some()
                    || !self.class_methods(base, "__getitem__").is_empty())
        }) else {
            return false;
        };
        let before = self.lowerer.diagnostics.len();
        let unbuilt = self.unbuilt_index(index).is_some();
        let method = if unbuilt {
            None
        } else {
            self.store_method(target, base, (index, value))
        };
        let Some(method) = method else {
            // Every part is still checked, for the errors of its own.
            let reported = self.lowerer.diagnostics.len() > before;
            self.expression(value, None);
            self.expression(receiver, None);
            if !unbuilt {
                self.expression(index, None);
            }
            if !reported && self.lowerer.diagnostics.len() == before {
                self.lowerer.error(
                    target,
                    "the index and the value of this assignment cannot be checked together",
                    "use a variable for each",
                    None,
                );
            }
            return true;
        };
        let parameters = method.1.parameters.clone();
        let written = self.argument(value, &parameters[2], false);
        self.expression(receiver, None);
        let found = self.argument(index, &parameters[1], false);
        self.written_through(target);
        self.class_change(
            target,
            "__setitem__",
            method,
            (receiver, base),
            &[(index, found), (value, written)],
        );
        true
    }

    /// Checks `del receiver[index]`, whose subscript is `target`, where `receiver` has type
    /// `base`, recording the call of its `__delitem__` at `target`. Returns `false`, doing
    /// nothing, when `base` is not a struct that defines an item method.
    pub(super) fn class_delete(
        &mut self,
        target: NodeId,
        (receiver, base): Operand<'db>,
        index: NodeId,
    ) -> bool {
        let methods = self.class_methods(base, "__delitem__");
        if methods.is_empty() && self.class_methods(base, "__getitem__").is_empty() {
            return false;
        }
        if self.unbuilt_index(index).is_some() {
            return true;
        }
        let found = self.expression(index, None);
        if matches!(found.kind(self.db), TypeKind::Unknown) {
            return true;
        }
        let Some(method) = self.operator_method(base, "__delitem__", (index, found)) else {
            self.no_item_method(index, "__delitem__", base, found);
            return true;
        };
        self.written_through(target);
        let argument = [(index, found)];
        self.class_change(target, "__delitem__", method, (receiver, base), &argument);
        true
    }

    /// Checks `target op= value`, the statement `statement`, where `target`, an item of type
    /// `current`, is checked already as a call of `__getitem__`: the arithmetic, then the write
    /// with `__setitem__`, whose call is recorded at the statement with `target` standing for the
    /// new value.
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
        if self.defines_operators(current) {
            self.expression(value, None);
            return self.unbuilt_struct_augmented(statement);
        }
        if self.is_class_element(target) && self.moves(current) {
            // The operator would work on a copy, which only some types can be given.
            self.expression(value, None);
            let message = "an in-place operator on an element handed out by `Borrow` is built for \
                           copy types only";
            let hint = "write it as an assignment: `x[i] = x[i] + v`";
            self.lowerer
                .error(statement, message, "not built yet", Some(hint));
            return;
        }
        let before = self.lowerer.diagnostics.len();
        self.augmented_value(statement, (target, current), value);
        if self.lowerer.diagnostics.len() > before {
            return;
        }
        if self.typed.calls.contains_key(&Key(statement)) {
            // The value is a struct whose reflected method computes the result.
            return self.unbuilt_struct_augmented(statement);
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
        self.class_change(
            statement,
            "__setitem__",
            method,
            (receiver, base),
            &arguments,
        );
    }

    /// Reports the statement `statement`, an in-place operator with a struct in it on an item of
    /// a class, as not built yet: the operator and the write would each be a call of the one
    /// statement.
    fn unbuilt_struct_augmented(&mut self, statement: NodeId) {
        let message = "an in-place operator with a struct on an item of a class is not built yet";
        let hint = "write it as an assignment: `x[i] = x[i] + v`";
        self.lowerer
            .error(statement, message, "not built yet", Some(hint));
    }

    /// Reports the place `node` when it is, or is part of, an item `__getitem__` computed, as
    /// `x[0].name = "a"`, and returns whether it did: the change would be made to a new value
    /// and lost.
    pub(super) fn class_item_changed(&mut self, node: NodeId) -> bool {
        let mut item = node;
        while !self.is_class_item(item) {
            let inside = match self.tree.kind(item) {
                SyntaxKind::Attribute | SyntaxKind::Subscript => self.tree.child(item, Role::Value),
                _ => None,
            };
            let Some(inside) = inside else {
                return false;
            };
            item = inside;
        }
        let text = self.tree.text(item, self.text);
        let message = format!("`{text}` is a new value, so changing it would change nothing else");
        let hint = format!(
            "a `__getitem__` that returns `Borrow[T]` hands out the element itself; or change a \
             variable and store it back: `item = {text}`, then `{text} = item`"
        );
        self.lowerer.error(
            node,
            &message,
            "computed by `__getitem__` on every read",
            Some(&hint),
        );
        true
    }

    /// The methods `name` of the class of `ty`, one for each type of index, or of the trait of
    /// the type parameter `ty`; empty for a type that has none.
    fn class_methods(&self, ty: Type<'db>, name: &str) -> Vec<Method<'db>> {
        if self.is_path(ty) {
            Vec::new()
        } else {
            self.operator_methods(ty, name)
        }
    }

    /// The `__setitem__` of `base` that takes `index` and `value`, or `None` after an error:
    /// none is defined, none takes them, or it does not take `self` and two arguments.
    fn store_method(
        &mut self,
        target: NodeId,
        base: Type<'db>,
        (index, value): (NodeId, NodeId),
    ) -> Option<Method<'db>> {
        let methods = self.class_methods(base, "__setitem__");
        let method = match methods.as_slice() {
            [] => {
                let message = format!("`{}` defines no `__setitem__`", self.show(base));
                self.lowerer.error(
                    target,
                    &message,
                    "assigned here",
                    Some(
                        "`x[i] = v` calls `def __setitem__(self: InOut[Self], index: ..., \
                         value: ...)` (decision 0101)",
                    ),
                );
                return None;
            }
            [only] => only.clone(),
            _ => {
                let arguments = Arguments {
                    positional: vec![index, value],
                    keywords: Vec::new(),
                };
                self.choose_method(target, "__setitem__", &methods, 1, &arguments)
                    .ok()?
            }
        };
        if method.1.parameters.len() == 3 {
            return Some(method);
        }
        self.lowerer.error(
            target,
            "`__setitem__` takes `self`, an index and a value",
            "wrong parameters",
            None,
        );
        None
    }

    /// Records the call at `node` of `method`, named `name`, which changes the struct
    /// `receiver`, with `arguments` already checked against their parameters, and applies what
    /// it does to them.
    ///
    /// An argument that is copied, or that is a new value, is computed before the call starts,
    /// so it may come from the struct the call changes: `x[0] = x[1]` and `x[x.count] = v`.
    fn class_change(
        &mut self,
        node: NodeId,
        name: &str,
        (item, signature): Method<'db>,
        (receiver, base): Operand<'db>,
        arguments: &[Operand<'db>],
    ) {
        let changes = signature
            .parameters
            .first()
            .is_some_and(|parameter| parameter.mode == Mode::InOut);
        if !changes || !signature.type_parameters.is_empty() {
            let message = format!("this form of `{name}` is not built yet");
            let hint = format!(
                "`{name}` takes `self: InOut[Self]`, since it changes the struct, and has no \
                 type parameters of its own"
            );
            self.lowerer
                .error(node, &message, "not built yet", Some(&hint));
            return;
        }
        self.typed.calls.insert(
            Key(node),
            Call {
                callee: Callee::Method(item),
                type_arguments: self.trait_instance(&[(receiver, base)]),
                arguments: std::iter::once(receiver)
                    .chain(arguments.iter().map(|&(argument, _)| argument))
                    .map(|argument| Some(Key(argument)))
                    .collect(),
            },
        );
        let mut passed = vec![Passed {
            node: receiver,
            mode: Mode::InOut,
            ty: base,
        }];
        for (&(argument, ty), parameter) in arguments.iter().zip(&signature.parameters[1..]) {
            let before = !self.moves(ty) || self.is_class_item(argument);
            if before && parameter.mode != Mode::InOut {
                continue;
            }
            passed.push(Passed {
                node: argument,
                mode: parameter.mode,
                ty,
            });
        }
        self.pass(&passed);
        self.fallible_at(node, signature.returns, &format!("`{name}` can fail with"));
    }

    /// Reports `index` when it is a form a class's index does not take yet, `None` or `...`,
    /// alone or in a tuple, and gives the unknown type; `None` for any other index.
    fn unbuilt_index(&mut self, index: NodeId) -> Option<Type<'db>> {
        let parts: Vec<NodeId> = match self.tree.kind(index) {
            SyntaxKind::Tuple => self.tree.children_with(index, Role::Item).collect(),
            _ => vec![index],
        };
        let (part, what) = parts.into_iter().find_map(|part| {
            let what = match self.tree.kind(part) {
                SyntaxKind::None => "`None`",
                SyntaxKind::Ellipsis => "`...`",
                _ => return None,
            };
            Some((part, what))
        })?;
        let message = format!("{what} in the index of a class is not built yet");
        Some(self.lowerer.error(
            part,
            &message,
            "not built yet",
            Some("an index is an `int`, a `str` or another value, or a tuple of them"),
        ))
    }

    /// Reports `operand`, of type `found`, as taken by no method `name` of `base`.
    fn no_item_method(
        &mut self,
        operand: NodeId,
        name: &str,
        base: Type<'db>,
        found: Type<'db>,
    ) -> Type<'db> {
        let (base_name, found) = (self.show(base), self.show(found));
        let shown: Vec<String> = self
            .class_methods(base, name)
            .iter()
            .map(|(item, _)| format!("`{}`", self.method_header(*item)))
            .collect();
        let (message, hint) = if shown.is_empty() {
            (format!("`{base_name}` defines no `{name}`"), None)
        } else {
            (
                format!("`{base_name}` defines no `{name}` that takes `{found}`"),
                Some(format!("it defines {}", shown.join(", "))),
            )
        };
        let hint = hint.or_else(|| self.class_hint(base, name).map(str::to_owned));
        let label = format!("type `{found}`");
        self.lowerer
            .error(operand, &message, &label, hint.as_deref())
    }

    /// Reports `method`, named `name` and called at `node`, as returning something other than
    /// `wanted`.
    fn wrong_result(
        &mut self,
        node: NodeId,
        name: &str,
        wanted: &str,
        method: &Method<'db>,
    ) -> Type<'db> {
        let message = format!(
            "`{name}` must return `{wanted}`, not `{}`",
            self.show(self.operator_value(&method.1))
        );
        self.lowerer.error(node, &message, "called here", None)
    }
}

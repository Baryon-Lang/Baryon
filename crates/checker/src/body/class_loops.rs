//! `for` over a struct with a length and an index (decision 0101, point 5): a class that defines
//! `__len__` and a `__getitem__` that takes an `int`, and neither `__iter__` nor `__next__`.
//!
//! `for v in x` calls `x.__len__()` once, then visits `x[0]` to `x[len(x) - 1]`. Python instead
//! counts up until `__getitem__` raises `IndexError`; here a declared `IndexError` is an error of
//! the `for` statement, as any other is. The struct is borrowed for the loop like a list, so the
//! body may read it but not change or move it, and the loop variable owns each value, or, where
//! `__getitem__` returns `Borrow[T]`, borrows each element, as it does a list's.
//!
//! A type parameter whose trait lists both methods is looped over too, and each instance calls its
//! own class's. A comprehension's clause loops the same way, and `enumerate`, `zip` and `reversed` walk such a
//! struct by its length and index, as they walk a list.

use super::Body;
use super::exclusive::Passed;
use super::operator_methods::{Method, Operand};
use syntax::{Role, SyntaxKind};
use types::{Call, Callee, Integer, Key, Mode, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type a loop over `iterator`, a struct, sees on each pass; `None`, reporting nothing,
    /// when its class does not define both methods. The loop is the `for` statement or the
    /// comprehension clause being checked, and `iterator` what it goes over or a sequence inside
    /// `enumerate`, `zip` or `reversed`.
    ///
    /// What the loop goes over itself has its call of `__getitem__` recorded at the loop. A
    /// sequence inside a built-in has no such place, and lowering finds the method from its type;
    /// its elements are borrowed for the pass, as those of a list there are.
    pub(super) fn class_iteration(&mut self, (iterator, ty): Operand<'db>) -> Option<Type<'db>> {
        if self.is_path(ty) {
            return None;
        }
        let length = self.operator_methods(ty, "__len__").into_iter().next()?;
        let item = self.integer_item(ty)?;
        if item.1.borrows && self.trait_of(ty).is_some() {
            // Where each element is depends on the type that implements the trait.
            return Some(self.lowerer.error(
                iterator,
                "a loop over elements handed out by `Borrow` through a trait is not built yet",
                "not built yet",
                Some("let the trait's `__getitem__` return a new value, or take the class itself"),
            ));
        }
        let int = self.int_type();
        if self.operator_value(&length.1) != int || length.1.parameters.len() != 1 {
            return Some(self.lowerer.error(
                iterator,
                "`__len__` must take `self` and return `int` for `for`",
                "looped over here",
                None,
            ));
        }
        let element = self.operator_value(&item.1);
        let Some(statement) = self.iterating else {
            // `list(reversed(x))` has no loop of its own to keep the errors at, and raises them
            // where it stands.
            for (name, (_, signature)) in [("__len__", &length), ("__getitem__", &item)] {
                if let TypeKind::Fallible { errors, .. } = signature.returns.kind(self.db) {
                    self.propagate(iterator, &format!("`{name}` can fail with"), errors);
                }
            }
            return Some(element);
        };
        // A call that makes a list of `iterator` stands for the loop by its arguments.
        if self.tree.child(statement, Role::Iterator) == Some(iterator)
            || self.tree.kind(statement) == SyntaxKind::Arguments
        {
            self.typed.calls.insert(
                Key(statement),
                Call {
                    callee: Callee::Method(item.0),
                    type_arguments: self.trait_instance(&[(iterator, ty)]),
                    arguments: vec![Some(Key(iterator))],
                },
            );
            // The loop variable borrows an element handed out in place, as it does a list's.
            if !item.1.borrows {
                self.user_loops.insert(statement);
            }
        }
        self.pass(&[Passed {
            node: iterator,
            mode: Mode::Borrow,
            ty,
        }]);
        for (name, (_, signature)) in [("__len__", &length), ("__getitem__", &item)] {
            let TypeKind::Fallible { errors, .. } = signature.returns.kind(self.db) else {
                continue;
            };
            self.propagate(iterator, &format!("`{name}` can fail with"), errors);
            let raised = self.typed.errors.entry(Key(statement)).or_default();
            // An outer loop checks this one again, for its later passes.
            for &error in errors {
                if !raised.contains(&error) {
                    raised.push(error);
                }
            }
            if name == "__getitem__" {
                self.fetch_errors
                    .entry(statement)
                    .or_default()
                    .extend(errors.iter().copied());
            }
        }
        Some(element)
    }

    /// The `__getitem__` of the struct `ty` that reads `self` and takes an `int`.
    fn integer_item(&self, ty: Type<'db>) -> Option<Method<'db>> {
        let int = self.int_type();
        self.operator_methods(ty, "__getitem__")
            .into_iter()
            .find(|(_, signature)| {
                signature.type_parameters.is_empty()
                    && matches!(signature.parameters.as_slice(), [receiver, index]
                        if receiver.mode == Mode::Borrow
                            && index.mode != Mode::InOut
                            && index.ty == int)
            })
    }

    /// The `int` type, an `i64`.
    pub(super) fn int_type(&self) -> Type<'db> {
        Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        )
    }
}

//! `for` over a struct with a length and an index (decision 0101, point 5): a class that defines
//! `__len__` and a `__getitem__` that takes an `int`, and neither `__iter__` nor `__next__`.
//!
//! `for v in x` calls `x.__len__()` once, then visits `x[0]` to `x[len(x) - 1]`. Python instead
//! counts up until `__getitem__` raises `IndexError`; here a declared `IndexError` is an error of
//! the `for` statement, as any other is. The struct is borrowed for the loop like a list, so the
//! body may read it but not change or move it, and the loop variable owns each value, or, where
//! `__getitem__` returns `Borrow[T]`, borrows each element, as it does a list's.

use super::Body;
use super::exclusive::Passed;
use super::operator_methods::{Method, Operand};
use syntax::NodeId;
use types::{Call, Callee, Integer, Key, Mode, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type a loop over `iterator`, a struct, binds on each pass inside the `for` statement
    /// `statement`, recording the call of `__getitem__` at the statement; `None`, reporting
    /// nothing, when its class does not define both methods. A comprehension, where `statement`
    /// is `None`, is reported.
    pub(super) fn class_iteration(
        &mut self,
        (iterator, ty): Operand<'db>,
        statement: Option<NodeId>,
    ) -> Option<Type<'db>> {
        if !self.defines_operators(ty) {
            return None;
        }
        let length = self.operator_methods(ty, "__len__").into_iter().next()?;
        let item = self.integer_item(ty)?;
        let int = self.int_type();
        if self.operator_value(&length.1) != int || length.1.parameters.len() != 1 {
            return Some(self.lowerer.error(
                iterator,
                "`__len__` must take `self` and return `int` for `for`",
                "looped over here",
                None,
            ));
        }
        let Some(statement) = statement else {
            return Some(self.lowerer.error(
                iterator,
                "a comprehension over a class, or `zip` of one, is not built yet",
                "not built yet",
                Some("write a `for` statement that appends to a list (decision 0101)"),
            ));
        };
        self.typed.calls.insert(
            Key(statement),
            Call {
                callee: Callee::Method(item.0),
                type_arguments: Vec::new(),
                arguments: vec![Some(Key(iterator))],
            },
        );
        self.pass(&[Passed {
            node: iterator,
            mode: Mode::Borrow,
            ty,
        }]);
        for (name, (_, signature)) in [("__len__", &length), ("__getitem__", &item)] {
            let TypeKind::Fallible { errors, .. } = signature.returns.kind(self.db) else {
                continue;
            };
            self.propagate(statement, &format!("`{name}` can fail with"), errors);
            if name == "__getitem__" {
                self.fetch_errors
                    .entry(statement)
                    .or_default()
                    .extend(errors.iter().copied());
            }
        }
        // The loop variable borrows an element handed out in place, as it does a list's.
        if !item.1.borrows {
            self.user_loops.insert(statement);
        }
        Some(self.operator_value(&item.1))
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

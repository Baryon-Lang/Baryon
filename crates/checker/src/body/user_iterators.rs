//! `for` over a value of the program's own class (decision 0053, part 3).
//!
//! - An *iterator* defines `__next__(self: InOut[Self]) -> Raises[T, StopIteration]`. The loop
//!   calls it on the value itself once a pass, binds the `T` to the loop variable, which owns
//!   it, and ends at `StopIteration`. The value is borrowed for the loop like a collection, so
//!   the body may read it but not change or move it.
//! - An *iterable* defines `__iter__` but not `__next__`. The loop calls `__iter__` once, in the
//!   mode it declares, and loops over the iterator it returns.
//!
//! Errors `__next__` lists besides `StopIteration`, and those of `__iter__`, are errors of the
//! `for` statement. A comprehension's `for` clause follows the same rules, and its errors are
//! errors of the statement the comprehension stands in.
//!
//! `next(it)` calls `it.__next__()` once, outside any loop, as Python's does.

use super::calls::Arguments;
use super::exclusive::Passed;
use super::{Body, relations};
use crate::embed::{self, Own};
use syntax::NodeId;
use types::{Callee, Declaration, Item, Key, Mode, Signature, StandardType, Type, TypeKind};

impl<'db> Body<'db> {
    /// The method `name` the class of `ty` defines itself, with the class's type arguments in
    /// its signature. `None` for any other type, or when the class does not define it.
    pub(super) fn dunder_method(
        &self,
        ty: Type<'db>,
        name: &str,
    ) -> Option<(Item<'db>, Signature<'db>)> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return None;
        };
        let Some(Own::Method {
            item,
            parameters,
            arguments,
        }) = embed::own(self.db, self.lowerer.package, nominal, name)
        else {
            return None;
        };
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        let signature = relations::substitute_signature(
            self.db,
            signature,
            nominal.file,
            &parameters,
            &arguments,
        );
        Some((item, signature))
    }

    /// The element type of a loop over `iterator`, of type `ty`, a value of the program's own
    /// class with `__next__` or `__iter__`, inside the `for` statement or the comprehension's
    /// `for` clause being checked. Returns `None`, reporting nothing, when the class defines
    /// neither method nor a length and an index (the `class_loops` module).
    pub(super) fn user_iteration(&mut self, iterator: NodeId, ty: Type<'db>) -> Option<Type<'db>> {
        let next = self.dunder_method(ty, "__next__");
        let iter = self.dunder_method(ty, "__iter__");
        if next.is_none() && iter.is_none() {
            return self.class_iteration((iterator, ty));
        }
        let statement = self.iterating?;
        let element = match (next, iter) {
            (Some((_, signature)), _) => {
                let element = self.next_element(iterator, ty, &signature, statement);
                self.pass(&[Passed {
                    node: iterator,
                    mode: Mode::InOut,
                    ty,
                }]);
                self.borrowed_while_changed(iterator);
                element
            }
            (None, Some((item, signature))) => {
                let mode = signature
                    .parameters
                    .first()
                    .map_or(Mode::Borrow, |parameter| parameter.mode);
                let receiver = Passed {
                    node: iterator,
                    mode,
                    ty,
                };
                let arguments = Arguments {
                    positional: Vec::new(),
                    keywords: Vec::new(),
                };
                let returned = self.check_call(
                    statement,
                    "__iter__",
                    &signature,
                    Some(receiver),
                    Callee::Method(item),
                    &arguments,
                );
                let iterated = match returned.kind(self.db) {
                    TypeKind::Fallible { value, errors } => {
                        let (value, errors) = (*value, errors.clone());
                        self.typed.errors.insert(Key(statement), errors.clone());
                        self.propagate(statement, "`__iter__` can fail with", &errors);
                        value
                    }
                    _ => returned,
                };
                if let Some((_, next)) = self.dunder_method(iterated, "__next__") {
                    self.next_element(iterator, iterated, &next, statement)
                } else {
                    let message = format!(
                        "`__iter__` returns `{}`, which has no `__next__`",
                        self.show(iterated)
                    );
                    self.lowerer.error(
                        iterator,
                        &message,
                        "not an iterator",
                        Some(
                            "`__iter__` returns an iterator: a class with \
                            `def __next__(self: InOut[Self]) -> Raises[T, StopIteration]` \
                            (decision 0053)",
                        ),
                    )
                }
            }
            (None, None) => return None,
        };
        self.user_loops.insert(statement);
        Some(element)
    }

    /// The type of `next(it)` at the call `node`: that of `it.__next__()`, which it is recorded
    /// as, so it raises `StopIteration` at the end of the iterator, as in Python. Python's
    /// second argument, the value to give at the end, is not built.
    pub(super) fn next_call(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let (&[iterator], []) = (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`next` takes one argument, an iterator",
                "one iterator",
                Some(
                    "for a value at the end of the iterator, catch the error: `try:` around \
                    `x = next(it)`, then `except StopIteration:`",
                ),
            );
        };
        let ty = self.expression(iterator, None);
        if matches!(ty.kind(self.db), TypeKind::Unknown) {
            return ty;
        }
        let Some((item, signature)) = self.dunder_method(ty, "__next__") else {
            let message = format!("`next` cannot take a value from `{}`", self.show(ty));
            let hint = if ty.kind(self.db) == &TypeKind::Standard(StandardType::File) {
                "read one line with `f.readline()`, which gives `\"\"` at the end of the file"
            } else {
                "an iterator is a class with `def __next__(self: InOut[Self]) -> \
                 Raises[T, StopIteration]`; take an element of a list or `str` by its position, \
                 `xs[0]`"
            };
            return self
                .lowerer
                .error(iterator, &message, "not an iterator", Some(hint));
        };
        let mode = signature
            .parameters
            .first()
            .map_or(Mode::Borrow, |parameter| parameter.mode);
        let receiver = Passed {
            node: iterator,
            mode,
            ty,
        };
        let nothing = Arguments {
            positional: Vec::new(),
            keywords: Vec::new(),
        };
        let method = Callee::Method(item);
        self.check_call(
            node,
            "__next__",
            &signature,
            Some(receiver),
            method,
            &nothing,
        )
    }

    /// The `T` a loop over `iterator`, an iterator of type `ty`, binds on each pass: the value
    /// `__next__`, whose signature is `signature`, returns. Reports a `__next__` with another
    /// shape, and checks the errors it lists besides `StopIteration`.
    fn next_element(
        &mut self,
        iterator: NodeId,
        ty: Type<'db>,
        signature: &Signature<'db>,
        statement: NodeId,
    ) -> Type<'db> {
        let stop = self.library_class("StopIteration");
        let returned = match signature.returns.kind(self.db) {
            TypeKind::Fallible { value, errors }
                if stop.is_some_and(|stop| errors.contains(&stop)) =>
            {
                Some((*value, errors.clone()))
            }
            _ => None,
        };
        let in_out = matches!(signature.parameters.as_slice(), [only] if only.mode == Mode::InOut);
        let Some((element, errors)) = returned.filter(|_| in_out) else {
            let message = format!(
                "`{}.__next__` must take `self: InOut[Self]` and return \
                 `Raises[T, StopIteration]` for `for`",
                self.show(ty)
            );
            return self.lowerer.error(
                iterator,
                &message,
                "looped over here",
                Some(
                    "`__next__` changes the iterator and raises `StopIteration` when it has no \
                    value left, which ends the loop (decision 0053)",
                ),
            );
        };
        let others: Vec<Type<'db>> = errors
            .into_iter()
            .filter(|&error| Some(error) != stop)
            .collect();
        self.propagate(statement, "`__next__` can fail with", &others);
        self.fetch_errors
            .entry(statement)
            .or_default()
            .extend(others.iter().copied());
        element
    }
}

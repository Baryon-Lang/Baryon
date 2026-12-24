//! `next(it)` and `next(it, default)`, one value of an iterator outside any loop.
//!
//! `next(it)` is `it.__next__()`, so it raises `StopIteration` at the end of the iterator, as in
//! Python. With a default it gives that there instead, and cannot raise `StopIteration`: a
//! default of the values' type `T` makes the call a `T`, and `None` makes it a `T | None`.
//!
//! With a default, `it` may also be a generator expression, `next((s.copy() for s in stars if
//! s.hot), None)`, which is how Python programs find the first value that passes a test. Its loops
//! stop at that value, and no generator is made (roadmap 1.7.70). The value leaves the generator,
//! so an element of a list is copied, as in a list comprehension. Without a default a generator is
//! an error, since the caller could go on with one in Python, and here there is nothing to go on
//! with.

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use syntax::{NodeId, SyntaxKind};
use types::{Callee, Mode, Parameter, Signature, StandardType, Type, TypeKind, optional};

/// What to write when `next` is called with other arguments than it takes.
const FORMS: &str = "write `next(it)`, which raises `StopIteration` at the end, or \
                     `next(it, default)`, which gives `default` there";

impl<'db> Body<'db> {
    /// The type of the call `node` of `next` with `arguments`.
    pub(super) fn next_call(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let (iterator, default) = match (&arguments.positional[..], &arguments.keywords[..]) {
            (&[iterator], []) => (iterator, None),
            (&[iterator, default], []) => (iterator, Some(default)),
            _ => {
                self.untyped(arguments);
                let message = "`next` takes an iterator and an optional default";
                return self
                    .lowerer
                    .error(node, message, "wrong arguments", Some(FORMS));
            }
        };
        if self.tree.kind(iterator) == SyntaxKind::Generator {
            return self.next_of_generator(node, iterator, default);
        }
        let ty = self.expression(iterator, None);
        if matches!(ty.kind(self.db), TypeKind::Unknown) {
            if let Some(default) = default {
                self.expression(default, None);
            }
            return ty;
        }
        let Some((item, signature)) = self.dunder_method(ty, "__next__") else {
            return self.no_iterator(iterator, ty);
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
        let Some(default) = default else {
            let nothing = Arguments {
                positional: Vec::new(),
                keywords: Vec::new(),
            };
            let method = Callee::Method(item);
            return self.check_call(
                node,
                "__next__",
                &signature,
                Some(receiver),
                method,
                &nothing,
            );
        };
        let stop = self.library_class("StopIteration");
        let (value, errors) = match signature.returns.kind(self.db) {
            TypeKind::Fallible { value, errors } => (*value, errors.clone()),
            _ => (signature.returns, Vec::new()),
        };
        let others = errors
            .into_iter()
            .filter(|&error| Some(error) != stop)
            .collect();
        self.next_or_default(node, receiver, (value, others), default)
    }

    /// The type of `next(generator, default)` at the call `node`: the generator's first value,
    /// or `default` when it has none.
    fn next_of_generator(
        &mut self,
        node: NodeId,
        generator: NodeId,
        default: Option<NodeId>,
    ) -> Type<'db> {
        self.taken_generators.insert(generator);
        let values = self.expression(generator, None);
        let Some(default) = default else {
            return self.lowerer.error(
                node,
                "`next` of a generator expression needs a default",
                "no value to give when nothing passes",
                Some("write `next((...), None)`, which gives `None` when nothing passes"),
            );
        };
        let &TypeKind::List(value) = values.kind(self.db) else {
            self.expression(default, None);
            return self.lowerer.unknown();
        };
        let source = Passed {
            node: generator,
            mode: Mode::Borrow,
            ty: values,
        };
        self.next_or_default(node, source, (value, Vec::new()), default)
    }

    /// The type of the call `node` of `next` on `source`, whose values are of type `value` and
    /// which can fail with `errors`, with the default `default`, and records the call: `value`,
    /// or `value | None` when the default is written `None`.
    fn next_or_default(
        &mut self,
        node: NodeId,
        source: Passed<'db>,
        (value, errors): (Type<'db>, Vec<Type<'db>>),
        default: NodeId,
    ) -> Type<'db> {
        let given = if self.tree.kind(default) == SyntaxKind::None {
            optional(self.db, value)
        } else {
            value
        };
        let returns = if errors.is_empty() {
            given
        } else {
            let value = given;
            Type::new(self.db, TypeKind::Fallible { value, errors })
        };
        let parameter = |name: &str, ty, mode| Parameter {
            name: name.to_owned(),
            ty,
            mode,
            default: false,
        };
        let signature = Signature {
            type_parameters: Vec::new(),
            parameters: vec![
                parameter("iterator", source.ty, source.mode),
                parameter("default", given, Mode::Owned),
            ],
            returns,
            borrows: false,
        };
        let arguments = Arguments {
            positional: vec![default],
            keywords: Vec::new(),
        };
        self.check_call(
            node,
            "next",
            &signature,
            Some(source),
            Callee::Builtin("next".to_owned()),
            &arguments,
        )
    }

    /// The error for `next` of `iterator`, of type `ty`, which is no iterator.
    fn no_iterator(&mut self, iterator: NodeId, ty: Type<'db>) -> Type<'db> {
        let message = format!("`next` cannot take a value from `{}`", self.show(ty));
        let hint = if ty.kind(self.db) == &TypeKind::Standard(StandardType::File) {
            "read one line with `f.readline()`, which gives `\"\"` at the end of the file"
        } else {
            "an iterator is a class with `def __next__(self: InOut[Self]) -> \
             Raises[T, StopIteration]`; take an element of a list or `str` by its position, \
             `xs[0]`"
        };
        self.lowerer
            .error(iterator, &message, "not an iterator", Some(hint))
    }
}

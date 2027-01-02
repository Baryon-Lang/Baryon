//! Diagnostics about function values: notes for type mismatches between function types that
//! print alike (issue #929), and errors for showing or comparing a function (issue #928). Each
//! module-level function's name is a type of its own, `TypeKind::Function`, which diagnostics
//! show as its signature, so `[sq, cube]` reported "found `Callable[[f64], f64]` and
//! `Callable[[f64], f64]`". The note names the functions and says why they differ: which
//! function a value holds must be known when compiling, and a function matches a `Callable`
//! only as a parameter's whole type (decision 0026). A `Callable` parameter, a type parameter
//! of its own, cannot be given another function.

use super::Body;
use crate::passing::one_way;
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports `found` where `expected` is needed, at `node`. `context` says where the expected
    /// type comes from, such as "the function returns". Two types that print alike because they
    /// hold two functions get a note that names them (roadmap 1.9.2076).
    pub(super) fn expect(
        &mut self,
        node: NodeId,
        expected: Type<'db>,
        found: Type<'db>,
        context: &str,
    ) {
        if self.unit_expected(node, expected, found) {
            return;
        }
        if super::relations::compatible(self.db, expected, found)
            || self.unchecked(node, expected, found)
        {
            return;
        }
        let message = format!(
            "expected `{}`, found `{}`",
            self.show(expected),
            self.show(found)
        );
        let label = format!("{context} `{}`", self.show(expected));
        let hint = self
            .function_note(expected, found)
            .or_else(|| self.conversion_note(node, expected, found));
        self.lowerer.error(node, &message, &label, hint.as_deref());
    }

    /// The two types a mismatch found, as its message words them: "`A` and `B`", or, when
    /// both are functions, "the functions `sq` and `cube`", since their types print alike
    /// (roadmap 1.9.360).
    pub(super) fn found_pair(&self, first: Type<'db>, second: Type<'db>) -> String {
        match (first.kind(self.db), second.kind(self.db)) {
            (TypeKind::Function { item: one, .. }, TypeKind::Function { item: other, .. }) => {
                format!(
                    "the functions `{}` and `{}`",
                    self.function_name(*one),
                    self.function_name(*other)
                )
            }
            _ => format!("`{}` and `{}`", self.show(first), self.show(second)),
        }
    }

    /// The note for a mismatch between `expected` and `found` that a function causes: one that can
    /// raise where the `Callable` cannot, or, when both print as the same type, the first function
    /// that makes them differ. `None` for any other mismatch.
    pub(super) fn function_note(&self, expected: Type<'db>, found: Type<'db>) -> Option<String> {
        if let Some(note) = self.raising_note(expected, found) {
            return Some(note);
        }
        if let Some(note) = self.array_returned_note(expected, found) {
            return Some(note);
        }
        if self.show(expected) != self.show(found) {
            return None;
        }
        self.differing_function(expected, found, true)
    }

    /// The note for `found`, a function that returns a tuple or a list of numbers where the
    /// `Callable` `expected` returns an array, as the right side of an equation given to
    /// `solve_ivp` may in `SciPy` (roadmap 1.14.81).
    fn array_returned_note(&self, expected: Type<'db>, found: Type<'db>) -> Option<String> {
        let wanted = self.call_result(expected)?;
        let TypeKind::Array { rank: 1, .. } = wanted.kind(self.db) else {
            return None;
        };
        matches!(
            self.call_result(found)?.kind(self.db),
            TypeKind::Tuple(_) | TypeKind::List(_)
        )
        .then(|| {
            format!(
                "return an array: `return Array([...])`, and `-> {}` in the function's first line",
                self.show(wanted)
            )
        })
    }

    /// What a call of `ty`, a function or a `Callable`, returns; `None` for any other type.
    fn call_result(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Callable { returns, .. } => Some(*returns),
            TypeKind::Function { callable, .. } => self.call_result(*callable),
            _ => None,
        }
    }

    /// The note for `found`, a function or a `lambda` that can raise, given where `expected` is a
    /// `Callable` that says nothing of errors: how to write one that fits (issue #3005).
    fn raising_note(&self, expected: Type<'db>, found: Type<'db>) -> Option<String> {
        let given = self.call_result(found)?;
        let TypeKind::Fallible { errors, .. } = given.kind(self.db) else {
            return None;
        };
        if let TypeKind::Fallible { .. } = self.call_result(expected)?.kind(self.db) {
            return None;
        }
        let errors: Vec<String> = errors.iter().map(|&error| self.show(error)).collect();
        let clause = match errors.as_slice() {
            [error] => error.clone(),
            _ => format!("({})", errors.join(", ")),
        };
        Some(format!(
            "it can raise `{}`, which this `Callable` cannot: pass a function that makes the call \
             under `try:` and returns a value under `except {clause}:`",
            errors.join("` or `")
        ))
    }

    /// Walks `expected` and `found` side by side for the first place a function differs from
    /// what is expected there. `whole` is true at the outermost type, where a function matches a
    /// `Callable` of its signature.
    fn differing_function(
        &self,
        expected: Type<'db>,
        found: Type<'db>,
        whole: bool,
    ) -> Option<String> {
        let pairs = |first: &[Type<'db>], second: &[Type<'db>]| {
            (first.len() == second.len())
                .then(|| {
                    first
                        .iter()
                        .zip(second)
                        .find_map(|(&a, &b)| self.differing_function(a, b, false))
                })
                .flatten()
        };
        match (expected.kind(self.db), found.kind(self.db)) {
            (TypeKind::Function { item: first, .. }, TypeKind::Function { item: second, .. })
                if first != second =>
            {
                Some(format!(
                    "`{}` and `{}` are different functions, and which function a value holds \
                     must be known when compiling (decision 0026)",
                    self.function_name(*first),
                    self.function_name(*second)
                ))
            }
            (TypeKind::Callable { parameters, .. }, TypeKind::Function { item, callable, .. })
                if whole =>
            {
                let TypeKind::Callable {
                    parameters: all, ..
                } = callable.kind(self.db)
                else {
                    return None;
                };
                let by_name = one_way(self.db, *item).count_by_name();
                (by_name > 0 && parameters.len() + by_name > all.len()).then(|| {
                    format!(
                        "`{}` takes {by_name} of its parameters by name only, which a call of a value \
                         cannot give",
                        self.function_name(*item)
                    )
                })
            }
            (TypeKind::Callable { .. }, TypeKind::Function { item, .. }) => Some(format!(
                "`{}` is a function, which matches a `Callable` only as a parameter's whole \
                     type, not inside another type (decision 0026)",
                self.function_name(*item)
            )),
            (TypeKind::Tuple(first), TypeKind::Tuple(second))
            | (TypeKind::Union(first), TypeKind::Union(second)) => pairs(first, second),
            (TypeKind::List(first), TypeKind::List(second))
            | (TypeKind::Optional(first), TypeKind::Optional(second)) => {
                self.differing_function(*first, *second, false)
            }
            (
                TypeKind::Dict {
                    key: first_key,
                    value: first,
                },
                TypeKind::Dict {
                    key: second_key,
                    value: second,
                },
            ) => self
                .differing_function(*first_key, *second_key, false)
                .or_else(|| self.differing_function(*first, *second, false)),
            _ => None,
        }
    }

    /// Reports `node`, a value of type `ty` that `print`, `str` or an f-string shows, when it holds
    /// something whose text is not built yet: a `Path` inside another value, a text array
    /// inside another value, or a function.
    pub(super) fn shown(&mut self, node: NodeId, ty: Type<'db>) {
        self.shows_no_path(node, ty);
        self.shows_no_text_array(node, ty);
        self.shows_no_device_array(node, ty);
        self.shows_no_function(node, ty);
    }

    /// `str(value)` or `repr(value)`, with `value` the node `node` of type `ty`: a `str`, after
    /// reporting what `print` and an f-string cannot show either (roadmap 1.7.68 and 1.7.121.4).
    pub(super) fn text_of(&mut self, node: NodeId, ty: Type<'db>) -> Type<'db> {
        self.shown(node, ty);
        Type::new(self.db, TypeKind::Str)
    }

    /// Reports `node`, a value of type `ty` that `print`, `str` or an f-string shows, when it is
    /// or holds a function (issue #928). A function's text is not built, and it printed
    /// `None`; Python prints `<function sq at 0x...>`.
    pub(super) fn shows_no_function(&mut self, node: NodeId, ty: Type<'db>) {
        if super::relations::holds_function(self.db, ty) {
            self.lowerer.error(
                node,
                "a function cannot be shown yet",
                "a function",
                Some(
                    "a function has no text yet (decision 0026); show what it computes, or its \
                     name as text",
                ),
            );
        }
    }

    /// Reports `node`, a comparison by `symbol` of `left` and `right`, when either is or holds
    /// a function, and returns whether it did (issue #928). Which function a name holds is known
    /// when compiling (decision 0026), so there is nothing to compare at run time, and the
    /// backend could not build it.
    pub(super) fn compares_no_function(
        &mut self,
        node: NodeId,
        symbol: &str,
        (left, right): (Type<'db>, Type<'db>),
    ) -> bool {
        let holds = |ty| super::relations::holds_function(self.db, ty);
        if !holds(left) && !holds(right) {
            return false;
        }
        let message = format!("`{symbol}` cannot compare functions yet");
        self.lowerer.error(
            node,
            &message,
            "a function",
            Some("which function a name holds is known when compiling (decision 0026)"),
        );
        true
    }

    /// The name of the module-level function `item`, as its `def` writes it.
    pub(super) fn function_name(&self, item: types::Item<'db>) -> String {
        let file = item.file(self.db);
        let text = file.source(self.db).text();
        self.db
            .parse(file)
            .tree()
            .text(item.name(self.db), text)
            .to_owned()
    }

    /// Reports, and says whether it did, a value given to `target`, which names `binding`, a
    /// `Callable` parameter whose type is `held`. Each such parameter is a type parameter of its own (decision
    /// 0026), which an instance replaces with the function passed, so no other function or
    /// `Callable` has its type: `f = g` changed which function the instance calls nowhere,
    /// and `f(3.0)` still called the first (roadmap 1.9.1134, Neon's issue #1552). Only a
    /// parameter is refused: a local holding a `Callable`, `h = g` then `h = f`, may be
    /// reassigned.
    pub(super) fn other_callable(
        &mut self,
        binding: NodeId,
        target: NodeId,
        held: Type<'db>,
        value: Option<NodeId>,
    ) -> bool {
        if !self.modes.contains_key(&binding)
            || !matches!(held.kind(self.db), TypeKind::Callable { .. })
        {
            return false;
        }
        let name = self.tree.text(target, self.text);
        let message = format!("`{name}` is a `Callable` parameter, so it cannot be reassigned");
        self.lowerer.error(
            value.unwrap_or(target),
            &message,
            "another function",
            Some(
                "a `Callable` parameter holds the function passed for it for the whole call, \
                 compiled into the code that calls it (decision 0026); give the new value \
                 another name",
            ),
        );
        true
    }
}

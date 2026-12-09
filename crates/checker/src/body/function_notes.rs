//! Notes for type mismatches between function types that print alike (issue #929). Each
//! module-level function's name is a type of its own, `TypeKind::Function`, which diagnostics
//! show as its signature, so `[sq, cube]` reported "found `Callable[[f64], f64]` and
//! `Callable[[f64], f64]`". The note names the functions and says why they differ: which
//! function a value holds must be known when compiling, and a function matches a `Callable`
//! only as a parameter's whole type (decision 0026).

use super::Body;
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// The note for a mismatch between `expected` and `found` when both print as the same
    /// type, naming the first function that makes them differ. `None` when they print
    /// differently, or when no function is the cause.
    pub(super) fn function_note(&self, expected: Type<'db>, found: Type<'db>) -> Option<String> {
        if self.show(expected) != self.show(found) {
            return None;
        }
        self.differing_function(expected, found, true)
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
            (TypeKind::Callable { .. }, TypeKind::Function { item, .. }) if !whole => {
                Some(format!(
                    "`{}` is a function, which matches a `Callable` only as a parameter's whole \
                     type, not inside another type (decision 0026)",
                    self.function_name(*item)
                ))
            }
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
}

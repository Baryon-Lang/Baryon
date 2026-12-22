//! The overload chooser's side of required keywords (decision 0067, amendment of 2026-12-05 for
//! card 86): generic overloads may share a name when, of any two, one has a required keyword
//! parameter, keyword-only with no default, that the other lacks.
//!
//! `SciPy`'s `newton` runs the secant method, Newton's method or Halley's method by whether
//! `fprime` and `fprime2` are given. A `Callable` parameter cannot be left out, so each method
//! is an overload of its own:
//!
//! ```text
//! def newton[*Ts](func, x0, args, ...) -> f64                       # secant
//! def newton[*Ts](func, x0, args, ..., *, fprime) -> f64            # Newton
//! def newton[*Ts](func, x0, args, ..., *, fprime, fprime2) -> f64   # Halley
//! ```
//!
//! A call that does not name a required keyword cannot fit its overload, and one that names a
//! keyword cannot fit an overload without it, so each call fits one of them.

use super::Body;
use crate::outline::outline;
use database::File;
use syntax::{NodeId, Role};
use types::{Item, Signature};

impl Body<'_> {
    /// The names of the required keyword parameters of the function whose name is `overload` in
    /// `file`: those written after `*` with no default.
    pub(super) fn required_keywords(&self, file: File, overload: NodeId) -> Vec<String> {
        self.keyword_only(file, overload, true)
    }

    /// How many parameters of the function whose name is `overload` in `file` can be passed by
    /// position: those written before `*`. A call with more positional arguments does not fit
    /// it, though the signature has parameters enough, as `minimize_scalar(f, [0.0, 1.0])` does
    /// not fit the overload `minimize_scalar(fun, *, bounds, ...)`.
    pub(super) fn positional_parameters(
        &self,
        file: File,
        overload: NodeId,
        signature: &Signature<'_>,
    ) -> usize {
        signature.parameters.len() - self.keyword_only(file, overload, false).len()
    }

    /// How many parameters of the method `item`, `self` among them, can be passed by position:
    /// those written before `*`, of the `count` it has, as [`Self::positional_parameters`]
    /// counts a function's. The outline finds the definition, which stands inside its class.
    pub(super) fn positional_method_parameters(&self, item: Item<'_>, count: usize) -> usize {
        let file = item.file(self.db);
        let tree = self.db.parse(file).tree();
        let named = outline(self.db, file)
            .get(item.name(self.db))
            .and_then(|entry| tree.child(entry.statement, Role::Parameters))
            .into_iter()
            .flat_map(|parameters| tree.children_with(parameters, Role::KeywordOnly))
            .count();
        count - named
    }

    /// The names of the keyword-only parameters of the function whose name is `overload` in
    /// `file`, those written after `*`: only those with no default when `required`.
    fn keyword_only(&self, file: File, overload: NodeId, required: bool) -> Vec<String> {
        let tree = self.db.parse(file).tree();
        let text = file.source(self.db).text();
        tree.children_with(tree.root(), Role::Body)
            .find(|&statement| tree.child(statement, Role::Name) == Some(overload))
            .and_then(|definition| tree.child(definition, Role::Parameters))
            .into_iter()
            .flat_map(|parameters| tree.children_with(parameters, Role::KeywordOnly))
            .filter(|&parameter| !required || tree.child(parameter, Role::Default).is_none())
            .filter_map(|parameter| {
                Some(
                    tree.text(tree.child(parameter, Role::Name)?, text)
                        .to_owned(),
                )
            })
            .collect()
    }

    /// Whether the generic function being checked, named `name`, and the earlier generic
    /// overload `earlier`, with signature `signature`, are told apart by required keywords: one
    /// of them has a required keyword parameter the other lacks.
    pub(super) fn separated_by_required_keywords(
        &self,
        name: NodeId,
        earlier: NodeId,
        signature: &Signature<'_>,
    ) -> bool {
        let file = self.lowerer.file;
        let theirs: Vec<&String> = signature
            .parameters
            .iter()
            .map(|parameter| &parameter.name)
            .collect();
        let mine: Vec<&String> = self
            .signature
            .parameters
            .iter()
            .map(|parameter| &parameter.name)
            .collect();
        self.required_keywords(file, name)
            .iter()
            .any(|keyword| !theirs.contains(&keyword))
            || self
                .required_keywords(file, earlier)
                .iter()
                .any(|keyword| !mine.contains(&keyword))
    }
}

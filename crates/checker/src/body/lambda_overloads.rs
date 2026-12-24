//! The overload a `lambda` chooses by what it gives (the decision 0026 amendment of 2026-12-24).
//!
//! A lambda takes its parameters' types from the overload it is given to, so it fits every
//! overload that wants a function of as many values. Where only that leaves two, as for
//! `point(Callable[[int], int])` and `point(Callable[[int], f64])`, the lambda is checked against
//! each, and the overload whose `Callable` returns exactly the type of the lambda's expression is
//! chosen: `lambda i: i * 20` gives an `int`, so it runs the first, where a plain call would also
//! turn that `int` into an `f64`. When none or more than one is exact the call stays ambiguous.

use super::calls::Arguments;
use super::{Body, relations};
use syntax::{NodeId, SyntaxKind};
use types::{Parameter, Type, TypeKind};

impl<'db> Body<'db> {
    /// The one overload of those with the parameters `candidates`, which fit a call's
    /// `arguments` equally well, whose every `Callable` given a lambda returns exactly what the
    /// lambda's expression gives, by its place in `candidates`; `None` when no argument is a
    /// lambda, or none or more than one is exact.
    pub(super) fn exact_for_lambdas(
        &mut self,
        candidates: &[&[Parameter<'db>]],
        arguments: &Arguments,
    ) -> Option<usize> {
        let lambdas = self.lambdas(arguments);
        if lambdas.is_empty() {
            return None;
        }
        let mut exact = Vec::new();
        for (index, parameters) in candidates.iter().enumerate() {
            let fits = lambdas.iter().all(|(place, keyword, lambda)| {
                parameter_at(parameters, *place, keyword.as_deref())
                    .is_some_and(|parameter| self.gives_exactly(*lambda, parameter.ty))
            });
            if fits {
                exact.push(index);
            }
        }
        match exact[..] {
            [index] => Some(index),
            _ => None,
        }
    }

    /// The lambdas among a call's `arguments`, each with its place among those without a keyword or
    /// with its keyword.
    fn lambdas(&self, arguments: &Arguments) -> Vec<(usize, Option<String>, NodeId)> {
        let positional = arguments
            .positional
            .iter()
            .enumerate()
            .map(|(place, &value)| (place, None, value));
        let keywords = arguments
            .keywords
            .iter()
            .map(|&(name, value)| (0, Some(self.tree.text(name, self.text).to_string()), value));
        positional
            .chain(keywords)
            .filter(|&(.., value)| self.tree.kind(value) == SyntaxKind::Lambda)
            .collect()
    }

    /// What to write for a call that stays ambiguous because a lambda in its `arguments` may take
    /// values of more than one type, as `curve_fit(lambda x, a: a * x, x, y, p0=first)`, where `a`
    /// may be a number or an array: a `def`, whose parameters have types. `None` when the overloads
    /// with the parameters `candidates` agree on what each lambda takes.
    pub(super) fn def_for_lambda(
        &self,
        candidates: &[&[Parameter<'db>]],
        arguments: &Arguments,
    ) -> Option<String> {
        self.lambdas(arguments)
            .into_iter()
            .find_map(|(place, keyword, _)| {
                let mut taken = Vec::new();
                for parameters in candidates {
                    let ty = parameter_at(parameters, place, keyword.as_deref())?.ty;
                    let TypeKind::Callable { parameters, .. } = ty.kind(self.db) else {
                        return None;
                    };
                    if taken.iter().all(|(other, _)| *other != parameters) {
                        taken.push((parameters, format!("`{}`", self.show(ty))));
                    }
                }
                let shown: Vec<String> = taken.into_iter().map(|(_, shown)| shown).collect();
                (shown.len() > 1).then(|| {
                    format!(
                        "the `lambda` may be a {}; write it as a `def`, whose parameters have types",
                        shown.join(" or a ")
                    )
                })
            })
    }

    /// Whether the expression of the lambda `lambda`, called with the values of the `Callable`
    /// type `parameter`, has exactly the type that one returns. The check is a trial, as the
    /// check of a call's arguments is while its overload is chosen: what it reports and changes
    /// is put back.
    fn gives_exactly(&mut self, lambda: NodeId, parameter: Type<'db>) -> bool {
        let TypeKind::Callable {
            parameters,
            modes,
            returns,
        } = parameter.kind(self.db)
        else {
            return false;
        };
        let before = self.lowerer.diagnostics.len();
        let state = self.state.clone();
        let units = self.typed.units.clone();
        let found = self.lambda_of(lambda, (parameters, modes), None);
        let failed = self.lowerer.diagnostics.len() > before;
        self.forget_errors(before);
        self.state = state;
        self.typed.units = units;
        let TypeKind::Function { callable, .. } = found.kind(self.db) else {
            return false;
        };
        let TypeKind::Callable { returns: given, .. } = callable.kind(self.db) else {
            return false;
        };
        !failed
            && !relations::is_unknown(self.db, found)
            && self.without_errors(*given) == self.without_errors(*returns)
    }

    /// `ty`, or the value a call that may raise gives.
    fn without_errors(&self, ty: Type<'db>) -> Type<'db> {
        match ty.kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => ty,
        }
    }
}

/// The parameter among `parameters` that an argument at `place`, or with the name `keyword`, is for.
fn parameter_at<'a, 'db>(
    parameters: &'a [Parameter<'db>],
    place: usize,
    keyword: Option<&str>,
) -> Option<&'a Parameter<'db>> {
    match keyword {
        Some(name) => parameters.iter().find(|parameter| parameter.name == name),
        None => parameters.get(place),
    }
}

//! pandas's exponentially weighted reductions of a column (roadmap 3.13.62):
//! `a.ewm(span=10).mean()` and `sum`, `var` and `std`, on an array of numbers of rank 1 with or
//! without missing values.
//!
//! As for a window, `ewm` and its reduction are checked together, as one expression, and the result
//! is an array of `f64` as long as the column, NaN where nothing is there.

use super::Body;
use super::calls::Arguments;
use super::column_walks::{Taken, Takes};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// The parameters of `ewm`, in pandas's order. A call gives one of the first four, which say how
/// fast the weights fall.
const WEIGHTS: &[Taken] = &[
    ("com", Takes::Real, false),
    ("span", Takes::Real, false),
    ("halflife", Takes::Real, false),
    ("alpha", Takes::Real, false),
    ("min_periods", Takes::Whole, false),
    ("adjust", Takes::Flag, false),
    ("ignore_na", Takes::Flag, false),
];

/// The hint for a reduction that `ewm` does not have.
const REDUCTIONS: &str = "it has `mean`, `sum`, `var` and `std`: `a.ewm(span=10).mean()`";

impl<'db> Body<'db> {
    /// The type of the call `node` of `function` with `arguments` when it reduces a column with
    /// weights that fall, `a.ewm(span=10).mean()`. `None` for any other call.
    pub(super) fn weighted_call(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let method = self.tree.child(function, Role::Attribute)?;
        let weights = self.tree.child(function, Role::Value)?;
        let written = (self.tree.kind(weights) == SyntaxKind::Call)
            .then(|| self.tree.child(weights, Role::Function))
            .flatten()
            .filter(|&written| self.tree.kind(written) == SyntaxKind::Attribute)?;
        let named = self.tree.child(written, Role::Attribute)?;
        if self.tree.text(named, self.text) != "ewm" {
            return None;
        }
        let given = self.arguments(weights);
        // Weights inside the groups of a frame are not built, and say so once.
        if let Some(reported) = self.group_unbuilt(written, &given) {
            self.untyped(arguments);
            return Some(reported);
        }
        let array = self.tree.child(written, Role::Value)?;
        let base = self.check_early(array, None);
        let (&TypeKind::Array { element, rank: 1 } | &TypeKind::OptionalArray(element)) =
            base.kind(self.db)
        else {
            return None;
        };
        if !self.holds_numbers(element) {
            return None;
        }
        let name = self.tree.text(method, self.text).to_owned();
        let taken: &[Taken] = match name.as_str() {
            "mean" | "sum" => &[],
            "std" | "var" => &[("bias", Takes::Flag, false)],
            _ => {
                self.untyped(&given);
                self.untyped(arguments);
                let message = format!("`ewm` has no method `{name}` yet");
                return Some(
                    self.lowerer
                        .error(node, &message, "not built yet", Some(REDUCTIONS)),
                );
            }
        };
        let whole = self.walk_arguments(weights, "ewm", WEIGHTS, element, &given);
        let reduced = self.walk_arguments(node, &name, taken, element, arguments);
        if !(whole && reduced && self.weights_fit(weights, &name, &given)) {
            return Some(self.lowerer.unknown());
        }
        self.walk_recorded(node, &format!("Array.weighted_{name}"), array);
        let float = self.wide_float();
        Some(self.line_of(float))
    }

    /// Whether `given`, the arguments of the call `weights` of `ewm`, say how fast the weights fall
    /// in one way, and `adjust=False` is not given for the reduction `sum`, which pandas does not
    /// have either; reports it when not.
    fn weights_fit(&mut self, weights: NodeId, reduction: &str, given: &Arguments) -> bool {
        let named = |body: &Self, keyword: NodeId| body.tree.text(keyword, body.text).to_owned();
        let speeds = given.positional.len().min(4)
            + given
                .keywords
                .iter()
                .filter(|&&(keyword, _)| {
                    WEIGHTS[..4]
                        .iter()
                        .any(|&(name, ..)| name == named(self, keyword))
                })
                .count();
        if speeds != 1 {
            self.lowerer.error(
                weights,
                "`ewm` takes one of `com`, `span`, `halflife` and `alpha`",
                if speeds == 0 {
                    "none is given"
                } else {
                    "more than one is given"
                },
                Some(
                    "`a.ewm(span=10)` weighs as a mean over about 10 rows; the others say the same \
                     in other numbers",
                ),
            );
            return false;
        }
        let unadjusted = given.keywords.iter().find(|&&(keyword, value)| {
            named(self, keyword) == "adjust" && self.tree.text(value, self.text) == "False"
        });
        if let (Some(&(keyword, _)), "sum") = (unadjusted, reduction) {
            self.lowerer.error(
                keyword,
                "`sum` of `ewm` is not defined with `adjust=False`",
                "not for a sum",
                Some("pandas raises for it too; `mean` takes it"),
            );
            return false;
        }
        true
    }
}

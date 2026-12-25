//! `df.price.std()` and `df.price.var()` must say which kind they are (decision 0042, point 6,
//! roadmap 3.13.42).
//!
//! `NumPy`'s `std` divides by the count and pandas's by one less, and a column of a frame is an
//! array here, so `df.price.std()` gave `NumPy`'s number where a reader of pandas expects the
//! other, with no warning. A call on a column therefore names `ddof=0` or `ddof=1`. A call on an
//! array that does not come from a frame keeps `NumPy`'s default.
//!
//! The rule reads the call as it is written: a column, or some of its elements, a copy of it or
//! its numbers without their unit. An array computed from a column, `(df.high - df.low).std()`,
//! or one kept under a name first, `price = df.price.copy()`, is an array like any other.

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// The methods of a column that give its own elements, some or all of them.
pub(super) const SAME_ELEMENTS: [&str; 4] = ["astype", "copy", "dropna", "fillna"];

impl<'db> Body<'db> {
    /// Reports the call `node` of the method `name` on `receiver`, of type `base`, when it is
    /// `std` or `var` of a frame's column and `arguments` do not name `ddof`, and gives the
    /// unknown type; `None` for every other call.
    pub(super) fn column_spread(
        &mut self,
        node: NodeId,
        (receiver, base): (NodeId, Type<'db>),
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let array = matches!(
            self.unit_view(base).0.kind(self.db),
            TypeKind::Array { .. } | TypeKind::OptionalArray(_)
        );
        let named = arguments
            .keywords
            .iter()
            .any(|&(keyword, _)| self.tree.text(keyword, self.text) == "ddof");
        if !matches!(name, "std" | "var") || named || !array || !self.reads_a_column(receiver) {
            return None;
        }
        self.untyped(arguments);
        Some(self.spread_unsaid(node, receiver, name))
    }

    /// Reports the call `node` of `name`, `std` or `var`, on `receiver`, a column's elements,
    /// which does not name `ddof`, and gives the unknown type.
    pub(super) fn spread_unsaid(
        &mut self,
        node: NodeId,
        receiver: NodeId,
        name: &str,
    ) -> Type<'db> {
        let message = format!("`{name}` of a table's column needs `ddof=0` or `ddof=1`");
        let column = self.tree.text(receiver, self.text);
        let hint = format!(
            "pandas divides by n - 1: `{column}.{name}(ddof=1)`; NumPy and AstroPy divide by n: \
             `{column}.{name}(ddof=0)`"
        );
        self.lowerer
            .error(node, &message, "divided by n, or by n - 1?", Some(&hint))
    }

    /// Whether `node` is written as a column of a frame, `df.price` or `df["price"]`, or as the
    /// column's own elements: chosen, `df.price[mask]`, copied or without the missing ones,
    /// `df.price.dropna()`, or without their unit, `df.price.value`.
    fn reads_a_column(&self, node: NodeId) -> bool {
        if self.is_column_read(node) {
            return true;
        }
        let beneath = match self.tree.kind(node) {
            SyntaxKind::Subscript => self.tree.child(node, Role::Value),
            SyntaxKind::Attribute if self.is_quantity_value(node) => {
                self.tree.child(node, Role::Value)
            }
            SyntaxKind::Call => self
                .tree
                .child(node, Role::Function)
                .filter(|&function| {
                    self.tree
                        .child(function, Role::Attribute)
                        .is_some_and(|name| {
                            SAME_ELEMENTS.contains(&self.tree.text(name, self.text))
                        })
                })
                .and_then(|function| self.tree.child(function, Role::Value)),
            _ => None,
        };
        beneath.is_some_and(|beneath| self.reads_a_column(beneath))
    }
}

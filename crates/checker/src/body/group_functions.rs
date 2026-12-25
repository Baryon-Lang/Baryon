//! `df.groupby("shop")["sold"].transform(lambda s: s - s.mean())` (roadmap 3.13.69): a function of
//! the program worked out for the values of each group, as in pandas.
//!
//! The function borrows one array, the group's values in the order of the rows, and gives an array
//! as long, whose elements go back to those rows, or one value, which every row of the group gets.
//! So a window inside each group is `transform(lambda s: s.rolling(3).mean())`.
//!
//! A `std` or `var` of the function's array names `ddof`, as one of a table's column does
//! ([`Body::column_spread`]): pandas and `NumPy` divide by different counts.

use super::calls::Arguments;
use super::column_spread::SAME_ELEMENTS;
use super::{Body, relations};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Key, Mode, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The function given to `transform` or `agg` with `arguments`: a lambda, or the name of a
    /// function. `None` for anything else, such as the name of a reduction, with nothing checked.
    pub(super) fn transforming(&mut self, arguments: &Arguments) -> Option<NodeId> {
        let value = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            (&[value], []) => value,
            ([], &[(name, value)]) if self.tree.text(name, self.text) == "func" => value,
            _ => return None,
        };
        let function = match self.tree.kind(value) {
            SyntaxKind::Lambda => true,
            SyntaxKind::Name => {
                let found = self.expression(value, None);
                matches!(
                    found.kind(self.db),
                    TypeKind::Function { .. } | TypeKind::Callable { .. }
                )
            }
            _ => false,
        };
        function.then_some(value)
    }

    /// The type of the elements that `transform` gives when `arguments` hold a function of the
    /// values of `column`, `loose` when a row can be in no group; the unknown type after a report.
    /// `None`, with nothing checked, when they hold no function.
    pub(super) fn transformed_by(
        &mut self,
        column: &Column<'db>,
        loose: bool,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let value = self.transforming(arguments)?;
        let returns = self.given_for_a_group((value, column), "transform")?;
        if relations::is_unknown(self.db, returns) {
            return Some(returns);
        }
        let element = match *returns.kind(self.db) {
            TypeKind::Array { element, rank: 1 } => element,
            _ => returns,
        };
        let float = matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Float(_))
        );
        if !self.holds_numbers(element)
            && !matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool))
        {
            let message = format!(
                "the function of `transform` gives an array of numbers or `bool`s, or one of them, \
                 found `{}`",
                self.show(returns)
            );
            let hint = "for example `lambda s: s - s.mean()` or `lambda s: s.max()`";
            let label = "gives something else";
            return Some(self.lowerer.error(value, &message, label, Some(hint)));
        }
        if loose && !float {
            let message = format!(
                "a key of these groups may be missing, and a row without one has no `{}`",
                self.show(element)
            );
            let hint = "give floats, which can be NaN, or drop the rows without a key first: \
                        `df.dropna(subset=[\"key\"])`";
            let label = "no value for a row of no group";
            return Some(self.lowerer.error(value, &message, label, Some(hint)));
        }
        Some(element)
    }

    /// The type of the one value that the function in `arguments` of `method`, `agg` or `apply`,
    /// gives for the values of `column` in each group: a number or a `bool`. The unknown type after
    /// a report, and `None`, with nothing checked, when they hold no function.
    pub(super) fn reduced_by(
        &mut self,
        column: &Column<'db>,
        method: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let value = self.transforming(arguments)?;
        let returns = self.given_for_a_group((value, column), method)?;
        if relations::is_unknown(self.db, returns)
            || self.holds_numbers(returns)
            || matches!(returns.kind(self.db), TypeKind::Primitive(Primitive::Bool))
        {
            return Some(returns);
        }
        let message = format!(
            "the function of `{method}` gives one number or one `bool` for a group, found `{}`",
            self.show(returns)
        );
        let hint = "for example `lambda s: s.max() - s.min()`; `transform` takes a function that \
                    gives a value for each row";
        let label = "gives something else";
        Some(self.lowerer.error(value, &message, label, Some(hint)))
    }

    /// What `value`, a function given to `method`, gives for the values of `column` in one group,
    /// after checking that it takes them; the unknown type after a report.
    fn given_for_a_group(
        &mut self,
        (value, column): (NodeId, &Column<'db>),
        method: &str,
    ) -> Option<Type<'db>> {
        // A column that may hold `None` is read as pandas's column with NaN.
        let element = match column.element.kind(self.db) {
            TypeKind::Optional(_) => self.wide_float(),
            _ => column.element,
        };
        let given = self.line_of(element);
        let found = if self.tree.kind(value) == SyntaxKind::Lambda {
            if self.unsaid_spread(value) {
                return Some(self.lowerer.unknown());
            }
            let found = self.lambda_of(value, (&[given], &[Mode::Borrow]), None);
            self.typed.expressions.insert(Key(value), found);
            found
        } else {
            self.typed.expressions.get(&Key(value)).copied()?
        };
        let callable = match found.kind(self.db) {
            TypeKind::Function { callable, .. } => *callable,
            _ => found,
        };
        let TypeKind::Callable { returns, .. } = callable.kind(self.db) else {
            return Some(self.lowerer.unknown());
        };
        let returns = *returns;
        let wanted = TypeKind::Callable {
            parameters: vec![given],
            modes: vec![Mode::Borrow],
            returns,
        };
        if !relations::compatible(self.db, Type::new(self.db, wanted), found) {
            let message = format!(
                "the function of `{method}` takes the values of a group, one `{}`, found `{}`",
                self.show(given),
                self.show(callable)
            );
            let label = "takes something else";
            return Some(self.lowerer.error(value, &message, label, None));
        }
        Some(returns)
    }

    /// Reports the first `std` or `var` in the body of `lambda` of its own array that does not name
    /// `ddof`, and says whether there was one.
    fn unsaid_spread(&mut self, lambda: NodeId) -> bool {
        let parameter = self
            .tree
            .child(lambda, Role::Parameters)
            .and_then(|parameters| self.tree.children(parameters).next())
            .and_then(|parameter| self.tree.child(parameter, Role::Name))
            .map(|name| self.tree.text(name, self.text));
        let (Some(parameter), Some(body)) = (parameter, self.tree.child(lambda, Role::Body)) else {
            return false;
        };
        let mut left = vec![body];
        while let Some(node) = left.pop() {
            left.extend(self.tree.children(node));
            let Some((receiver, name)) = self.unsaid_ddof(node) else {
                continue;
            };
            if self.reads_the_name(receiver, parameter) {
                let name = name.to_owned();
                self.spread_unsaid(node, receiver, &name);
                return true;
            }
        }
        false
    }

    /// The array and the method of the call `node` when it is `std` or `var` and names no `ddof`.
    fn unsaid_ddof(&self, node: NodeId) -> Option<(NodeId, &'db str)> {
        if self.tree.kind(node) != SyntaxKind::Call {
            return None;
        }
        let function = self.tree.child(node, Role::Function)?;
        let method = self.tree.child(function, Role::Attribute)?;
        let name = ["std", "var"]
            .into_iter()
            .find(|name| self.tree.text(method, self.text) == *name)?;
        let arguments = self.arguments(node);
        let named = |&(keyword, _): &(NodeId, NodeId)| self.tree.text(keyword, self.text) == "ddof";
        if arguments.keywords.iter().any(named) {
            return None;
        }
        Some((self.tree.child(function, Role::Value)?, name))
    }

    /// Whether `node` is written as the variable `name` or as elements of its own: `s`, `s[1:]`,
    /// `s.dropna()`.
    fn reads_the_name(&self, node: NodeId, name: &str) -> bool {
        let beneath = match self.tree.kind(node) {
            SyntaxKind::Name => return self.tree.text(node, self.text) == name,
            SyntaxKind::Subscript => self.tree.child(node, Role::Value),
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
        beneath.is_some_and(|beneath| self.reads_the_name(beneath, name))
    }
}

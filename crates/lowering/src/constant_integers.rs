//! Integers known when the program is built, `-1`, `NEG` or `-7 // 2`, as the checker evaluates
//! them: an index or a slice bound that is a negative constant counts from the end, so lowering
//! must fold exactly the forms the checker folds (the language reference's "Arrays", roadmap
//! 1.9.1014 and 1.9.473).

use crate::builder::Builder;
use crate::constants::integer;
use database::Definition;
use syntax::{NodeId, Operator, Role, SyntaxKind};

impl Builder<'_> {
    /// The value of `node` when it is an integer constant: a literal, a `Final` integer
    /// constant by its name or through its module, `consts.NEG`, or unary `+` and `-` and the
    /// operators `+ - * // % **` over them, with Python's rounding for `//` and `%`. `None` for
    /// anything else, and where the checker's evaluation fails: a division by zero, a negative
    /// exponent or an overflow.
    pub(crate) fn constant_integer(&self, node: NodeId) -> Option<i128> {
        match self.tree.kind(node) {
            SyntaxKind::Integer => {
                integer(&self.text_of(node).replace('_', "").to_ascii_lowercase())
            }
            SyntaxKind::UnaryOperation => {
                let value = self.constant_integer(self.tree.child(node, Role::Value)?)?;
                match self.tree.node(node).operator() {
                    Operator::Plus => Some(value),
                    // `-MIN` is past `i64`, as the checker finds: folded, it read as `2**63`
                    // while the code built wrapped it back to `MIN` (roadmap 1.9.1189, Neon's
                    // issue #1639).
                    Operator::Negate => value.checked_neg().filter(|&value| fits(value)),
                    _ => None,
                }
            }
            SyntaxKind::BinaryOperation => {
                let left = self.constant_integer(self.tree.child(node, Role::Left)?)?;
                let right = self.constant_integer(self.tree.child(node, Role::Right)?)?;
                fold(self.tree.node(node).operator(), left, right)
            }
            SyntaxKind::Name => self.final_integer(node),
            SyntaxKind::Attribute => self.final_integer(self.tree.child(node, Role::Attribute)?),
            _ => None,
        }
    }

    /// The value of the `Final` integer constant `name` names, the whole name or the last part
    /// of `module.NAME`.
    fn final_integer(&self, name: NodeId) -> Option<i128> {
        let &Definition::Item(file, item) = self.definition(name)? else {
            return None;
        };
        let item = types::Item::new(self.db, self.package, file, item);
        match &self.db.declaration(item).declaration {
            types::Declaration::Constant {
                value: Some(types::Value::Integer(value)),
                ..
            } => Some(i128::from(*value)),
            _ => None,
        }
    }
}

/// `left operator right` over integers as Python computes them: `//` rounds toward minus
/// infinity and `%` takes the sign of `right`. `None` for a division by zero, a negative
/// exponent, a result past `i64`, as the checker refuses each, or another operator.
fn fold(operator: Operator, left: i128, right: i128) -> Option<i128> {
    let value = match operator {
        Operator::Add => left.checked_add(right),
        Operator::Subtract => left.checked_sub(right),
        Operator::Multiply => left.checked_mul(right),
        Operator::FloorDivide if right != 0 => {
            let inexact = left % right != 0;
            Some(left / right - i128::from(inexact && (left < 0) != (right < 0)))
        }
        Operator::Modulo if right != 0 => {
            let remainder = left % right;
            let adjust = remainder != 0 && (remainder < 0) != (right < 0);
            Some(if adjust { remainder + right } else { remainder })
        }
        Operator::Power => left.checked_pow(u32::try_from(right).ok()?),
        _ => None,
    }?;
    fits(value).then_some(value)
}

/// Whether `value` fits in `i64`, the type of every integer constant the checker folds.
fn fits(value: i128) -> bool {
    i64::try_from(value).is_ok()
}

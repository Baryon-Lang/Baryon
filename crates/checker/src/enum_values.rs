//! Enum members that repeat a value (issue #2314, roadmap 1.9.2153).
//!
//! In Python a member whose value an earlier one has is a second name of that one: with `RED = 1`
//! and `CRIMSON = 1`, `Color.RED == Color.CRIMSON` is `True`. Baryon keeps a member's position and
//! not its value, so the two would compare unequal without a word. Until what `value` is has been
//! chosen, two members with one value are an error.
//!
//! Values compare as in Python: `1`, `1.0` and `True` are one value, and a text is its characters.
//! A number may be a [constant expression](crate::constant), or one of the bit operators on whole
//! numbers, which such an expression does not have: enums of flags are written `WRITE = 1 << 1`
//! and `BOTH = READ | WRITE`. A text with a prefix, a quote or an escape inside, `"\n"`, is equal
//! only to one written the same way. A tuple compares item by item. The name of an earlier member is that
//! member's value. Any other value, such as a call or a tuple holding one, is not looked into, and
//! passes.

use crate::constant::{combine, negate};
use crate::lower::Lowerer;
use diagnostics::Diagnostic;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::Value;

/// The value an enum member is given, in one form for all values that Python finds equal.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Given {
    /// A whole number: an integer, a float such as `1.0`, or `True` or `False` as 1 or 0.
    Whole(i128),
    /// The bits of any other float.
    Float(u64),
    /// A text's characters.
    Text(String),
    /// A text literal as written, for one with a prefix, a quote or an escape inside.
    Written(String),
    /// A tuple's items.
    Tuple(Vec<Given>),
    /// `None`.
    Nothing,
}

impl Given {
    /// The number `value`.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "only a whole number below 2^64 is converted, which an `i128` holds"
    )]
    fn number(value: Value) -> Self {
        match value {
            Value::Integer(value) => Self::Whole(value.into()),
            Value::Float(bits) => {
                let float = f64::from_bits(bits);
                if float.fract() == 0.0 && float.abs() < 2.0_f64.powi(64) {
                    Self::Whole(float as i128)
                } else {
                    Self::Float(bits)
                }
            }
        }
    }
}

/// A member read so far: its name, where it stands, and its value.
struct Member<'t> {
    /// Its name.
    name: &'t str,
    /// The name's node.
    node: NodeId,
    /// The value it is given, or `None` when the check does not read it.
    given: Option<Given>,
    /// That value as a number to compute with, or `None` for any other.
    number: Option<Value>,
}

impl Lowerer<'_> {
    /// Reports each member of the enum `class` whose value an earlier member has. A name defined
    /// twice is reported by the `classes` module and not here.
    ///
    /// Cost: one comparison per pair of members.
    pub(crate) fn repeated_values(&mut self, class: NodeId) {
        let (tree, text) = (self.tree, self.text);
        let mut members: Vec<Member<'_>> = Vec::new();
        for statement in tree.children_with(class, Role::Body) {
            if tree.kind(statement) != SyntaxKind::Assign {
                continue;
            }
            let Some(value) = tree.child(statement, Role::Value) else {
                continue;
            };
            let names = tree
                .children_with(statement, Role::Target)
                .filter(|&target| tree.kind(target) == SyntaxKind::Name);
            for node in names {
                let name = tree.text(node, text);
                // `CRIMSON = RED` is a second name whatever `RED` is given.
                let original = members.iter().find(|member| {
                    tree.kind(value) == SyntaxKind::Name && member.name == tree.text(value, text)
                });
                let number = self.number(value, &members);
                let given = match original {
                    Some(member) => member.given.clone(),
                    None => self.given(value, &members),
                };
                let earlier = original.or_else(|| {
                    members
                        .iter()
                        .find(|member| given.is_some() && member.given == given)
                });
                if let Some(earlier) = earlier.filter(|earlier| earlier.name != name) {
                    self.diagnostics.push(
                        Diagnostic::error("two members with the same value are not supported yet")
                            .with_primary(
                                tree.span(node),
                                format!("`{name}` has the value of `{}`", earlier.name),
                            )
                            .with_secondary(
                                tree.span(earlier.node),
                                format!("`{}` has it first", earlier.name),
                            )
                            .with_note(format!(
                                "in Python `{name}` is then a second name of `{}`; give each \
                                 member its own value, or keep one name",
                                earlier.name
                            )),
                    );
                }
                members.push(Member {
                    name,
                    node,
                    given,
                    number,
                });
            }
        }
    }

    /// The value written at `node` after `members`, or `None` when the check does not read it, or
    /// an item of it.
    fn given(&mut self, node: NodeId, members: &[Member<'_>]) -> Option<Given> {
        let tree = self.tree;
        match tree.kind(node) {
            SyntaxKind::None => Some(Given::Nothing),
            // Only lowering reads escapes. Two literals written alike are one text without that.
            SyntaxKind::StringLiteral => Some(
                crate::body::string_literal(tree, self.text, node).map_or_else(
                    || Given::Written(tree.text(node, self.text).to_owned()),
                    Given::Text,
                ),
            ),
            SyntaxKind::Tuple => tree
                .children_with(node, Role::Item)
                .map(|item| self.given(item, members))
                .collect::<Option<_>>()
                .map(Given::Tuple),
            SyntaxKind::Name => {
                let name = tree.text(node, self.text);
                match members.iter().find(|member| member.name == name) {
                    Some(member) => member.given.clone(),
                    None => self.number(node, members).map(Given::number),
                }
            }
            _ => self.number(node, members).map(Given::number),
        }
    }

    /// The number written at `node` after `members`, or `None` when the check does not read it.
    fn number(&mut self, node: NodeId, members: &[Member<'_>]) -> Option<Value> {
        let tree = self.tree;
        match tree.kind(node) {
            SyntaxKind::True => Some(Value::Integer(1)),
            SyntaxKind::False => Some(Value::Integer(0)),
            SyntaxKind::Name => {
                let name = tree.text(node, self.text);
                match members.iter().find(|member| member.name == name) {
                    Some(member) => member.number,
                    None => self.evaluate_quietly(node),
                }
            }
            SyntaxKind::UnaryOperation => {
                let operand = self.number(tree.child(node, Role::Value)?, members);
                match (tree.node(node).operator(), operand) {
                    (Operator::Plus, _) => operand,
                    (Operator::Invert, Some(Value::Integer(value))) => Some(Value::Integer(!value)),
                    (Operator::Negate, Some(value)) => negate(value),
                    // The smallest `i64`, whose digits alone do not fit.
                    _ => self.evaluate_quietly(node),
                }
            }
            SyntaxKind::BinaryOperation => {
                let left = self.number(tree.child(node, Role::Left)?, members)?;
                let right = self.number(tree.child(node, Role::Right)?, members)?;
                let operator = tree.node(node).operator();
                match (left, right) {
                    (Value::Integer(left), Value::Integer(right)) => {
                        bits(operator, left, right).map(Value::Integer)
                    }
                    _ => None,
                }
                .or_else(|| combine(operator, left, right).ok())
            }
            _ => self.evaluate_quietly(node),
        }
    }
}

/// `left operator right` for an operator on the bits of whole numbers, or `None` for another
/// operator, a negative shift, or a result past `i64`.
fn bits(operator: Operator, left: i64, right: i64) -> Option<i64> {
    match operator {
        Operator::BitAnd => Some(left & right),
        Operator::BitOr => Some(left | right),
        Operator::BitXor => Some(left ^ right),
        Operator::LeftShift => {
            let distance = u32::try_from(right).ok()?;
            if left == 0 {
                return Some(0);
            }
            // Up to 63 places an `i128` holds every result.
            (distance < 64)
                .then(|| i64::try_from(i128::from(left) << distance).ok())
                .flatten()
        }
        Operator::RightShift => Some(left >> u32::try_from(right).ok()?.min(63)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Given, bits};
    use syntax::Operator;
    use types::Value;

    /// Two numbers of different types are equal when their exact values are.
    #[test]
    fn numbers_compare_by_their_exact_values() {
        let integer = |value: i64| Given::number(Value::Integer(value));
        let float = |value: f64| Given::number(Value::Float(value.to_bits()));
        assert_eq!(integer(1), float(1.0));
        assert_eq!(integer(i64::MIN), float(-9_223_372_036_854_775_808.0));
        assert_eq!(float(0.0), float(-0.0));
        assert_eq!(float(f64::INFINITY), float(f64::INFINITY));
        assert_ne!(integer(1), float(1.5));
        // 2^53 + 1 and 2^63 - 1 round to the float beside them.
        assert_ne!(
            integer(9_007_199_254_740_993),
            float(9_007_199_254_740_992.0)
        );
        assert_ne!(integer(i64::MAX), float(9_223_372_036_854_775_808.0));
    }

    /// The bit operators give Python's results, or none where `i64` cannot hold one.
    #[test]
    fn bit_operators_follow_python() {
        assert_eq!(bits(Operator::BitOr, 1, 2), Some(3));
        assert_eq!(bits(Operator::BitAnd, -2, 7), Some(6));
        assert_eq!(bits(Operator::BitXor, 5, 1), Some(4));
        assert_eq!(bits(Operator::LeftShift, 1, 62), Some(1 << 62));
        assert_eq!(bits(Operator::LeftShift, -1, 63), Some(i64::MIN));
        assert_eq!(bits(Operator::LeftShift, 1, 63), None);
        assert_eq!(bits(Operator::LeftShift, 1, 200), None);
        assert_eq!(bits(Operator::LeftShift, 0, 200), Some(0));
        assert_eq!(bits(Operator::LeftShift, 1, -1), None);
        assert_eq!(bits(Operator::RightShift, -5, 1), Some(-3));
        assert_eq!(bits(Operator::RightShift, -5, 200), Some(-1));
        assert_eq!(bits(Operator::Add, 1, 2), None);
    }
}

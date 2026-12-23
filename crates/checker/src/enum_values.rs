//! The values of an enum's members, and members that repeat one (issue #2314, roadmap
//! 1.9.2153).
//!
//! In Python a member whose value an earlier one has is a second name of that one: with `RED = 1`
//! and `CRIMSON = 1`, `Color.RED == Color.CRIMSON` is `True`. A Baryon member is its position in
//! the class, so the two would compare unequal without a word: two members with one value are an
//! error.
//!
//! Values compare as in Python: `1`, `1.0` and `True` are one value, and a text is its characters.
//! A number may be a [constant expression](crate::constant), or one of the bit operators on whole
//! numbers, which such an expression does not have: enums of flags are written `WRITE = 1 << 1` and
//! `BOTH = READ | WRITE`. A text with a prefix, a backslash or three quotes, `"\n"`, is equal only
//! to one written the same way. A tuple compares item by item. The name of an earlier member is
//! that member's value, and `auto()` counts on from the members before it. Any other value, such
//! as a call or a tuple holding one, is not looked into, and passes.
//!
//! A member's `value` is a number, a `bool` or a text of one part read here; for a tuple, `None` or
//! any other text only the comparison is made, and reading `value` is an error.

use crate::constant::{combine, negate};
use crate::lower::Lowerer;
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{MemberValue, Value};

/// The value an enum member is given, in one form for all values that Python finds equal.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Given {
    /// A whole number: an integer, a float such as `1.0`, or `True` or `False` as 1 or 0.
    Whole(i128),
    /// The bits of any other float.
    Float(u64),
    /// A text's characters.
    Text(String),
    /// A text literal as written, for one with a prefix, an escape or several parts.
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
    /// That value as the program reads it with `value`, or `None` when it cannot.
    value: Option<MemberValue>,
}

impl Lowerer<'_> {
    /// The members of the enum `class`, in order: each one's name and its value, or `None` for a
    /// value the check does not read. Reports each member whose value an earlier one has. A name
    /// defined twice is reported by the `classes` module and not here.
    ///
    /// Cost: one comparison per pair of members.
    pub(crate) fn members(&mut self, class: NodeId) -> Vec<(String, Option<MemberValue>)> {
        let (tree, text) = (self.tree, self.text);
        let mut members: Vec<Member<'_>> = Vec::new();
        for statement in tree.children_with(class, Role::Body) {
            if tree.kind(statement) != SyntaxKind::Assign {
                continue;
            }
            let Some(value) = tree.child(statement, Role::Value) else {
                continue;
            };
            for node in tree.children_with(statement, Role::Target) {
                let name = tree.text(node, text);
                // `CRIMSON = RED` is a second name whatever `RED` is given.
                let original = members.iter().find(|member| {
                    tree.kind(value) == SyntaxKind::Name && member.name == tree.text(value, text)
                });
                let number;
                let given;
                let declared;
                if let Some(member) = original {
                    number = member.number;
                    given = member.given.clone();
                    declared = member.value.clone();
                } else if self.is_auto(value) {
                    number = self.next_value(value, &members);
                    given = number.map(Given::number);
                    declared = number.map(MemberValue::Number);
                } else {
                    number = self.number(value, &members);
                    given = self.given(value, &members);
                    declared = self.member_value(value, number, &members);
                }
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
                    value: declared,
                });
            }
        }
        let named = |member: Member<'_>| (member.name.to_owned(), member.value);
        members.into_iter().map(named).collect()
    }

    /// Whether `node` is the call `auto()` of Python's `enum.auto`.
    fn is_auto(&self, node: NodeId) -> bool {
        let named = |function: NodeId| match self.tree.kind(function) {
            SyntaxKind::Attribute => self.tree.child(function, Role::Attribute),
            _ => Some(function),
        };
        self.tree.kind(node) == SyntaxKind::Call
            && matches!(
                self.tree
                    .child(node, Role::Function)
                    .and_then(named)
                    .and_then(|name| self.definition(name)),
                Some(Definition::Standard { module: "enum", member: Some(member) })
                    if member == "auto"
            )
            && self
                .tree
                .child(node, Role::Arguments)
                .is_none_or(|arguments| self.tree.children(arguments).next().is_none())
    }

    /// The value `auto()`, written at `node`, gives after `members`: one more than the highest
    /// so far, or 1 for the first, as in Python 3.13. Reports members it cannot count on from.
    fn next_value(&mut self, node: NodeId, members: &[Member<'_>]) -> Option<Value> {
        let mut highest = 0;
        for (position, member) in members.iter().enumerate() {
            let Some(Value::Integer(whole)) = member.number else {
                let message = format!(
                    "`auto()` cannot count on from `{}`, whose value is not a whole number",
                    member.name
                );
                self.error(node, &message, "no next value", Some("write the value out"));
                return None;
            };
            highest = if position == 0 {
                whole
            } else {
                highest.max(whole)
            };
        }
        let Some(next) = highest.checked_add(1) else {
            self.error(
                node,
                "`auto()` is past the largest `int`",
                "does not fit in `i64`",
                None,
            );
            return None;
        };
        Some(Value::Integer(next))
    }

    /// The value written at `node` after `members` as the program reads it, where `number` is
    /// that value as a number. `None` when it cannot be read: a tuple, `None`, a text with an
    /// escape, a prefix or several parts, or a bit operator on two `bool`s, which is a `bool`.
    fn member_value(
        &self,
        node: NodeId,
        number: Option<Value>,
        members: &[Member<'_>],
    ) -> Option<MemberValue> {
        match self.tree.kind(node) {
            SyntaxKind::True => Some(MemberValue::Bool(true)),
            SyntaxKind::False => Some(MemberValue::Bool(false)),
            SyntaxKind::StringLiteral => {
                plain_text(self.tree.text(node, self.text)).map(MemberValue::Text)
            }
            _ if self.is_truth(node, members) => None,
            _ => number.map(MemberValue::Number),
        }
    }

    /// Whether the value at `node` after `members` is a `bool`: `True`, `False`, a member with
    /// such a value, or `&`, `|` or `^` of two of them.
    fn is_truth(&self, node: NodeId, members: &[Member<'_>]) -> bool {
        let tree = self.tree;
        let side = |role: Role| {
            tree.child(node, role)
                .is_some_and(|side| self.is_truth(side, members))
        };
        match tree.kind(node) {
            SyntaxKind::True | SyntaxKind::False => true,
            SyntaxKind::Name => members.iter().any(|member| {
                member.name == tree.text(node, self.text)
                    && matches!(member.value, Some(MemberValue::Bool(_)))
            }),
            SyntaxKind::BinaryOperation => {
                matches!(
                    tree.node(node).operator(),
                    Operator::BitAnd | Operator::BitOr | Operator::BitXor
                ) && side(Role::Left)
                    && side(Role::Right)
            }
            _ => false,
        }
    }

    /// The value written at `node` after `members`, or `None` when the check does not read it, or
    /// an item of it.
    fn given(&mut self, node: NodeId, members: &[Member<'_>]) -> Option<Given> {
        let tree = self.tree;
        match tree.kind(node) {
            SyntaxKind::None => Some(Given::Nothing),
            // Only lowering reads escapes. Two literals written alike are one text without that.
            SyntaxKind::StringLiteral => Some(plain_text(tree.text(node, self.text)).map_or_else(
                || Given::Written(tree.text(node, self.text).to_owned()),
                Given::Text,
            )),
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

/// The text of the string literal `written`, when it is one pair of quotes around characters that
/// stand for themselves: `it's` for `"it's"`. `None` for a literal with a prefix, a backslash,
/// three quotes or several parts.
fn plain_text(written: &str) -> Option<String> {
    ['"', '\'']
        .into_iter()
        .find_map(|quote| {
            let inside = written.strip_prefix(quote)?.strip_suffix(quote)?;
            (!inside.contains([quote, '\\'])).then_some(inside)
        })
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::{Given, bits, plain_text};
    use syntax::Operator;
    use types::Value;

    /// A text is read as written when nothing in it needs reading.
    #[test]
    fn a_plain_text_is_its_characters() {
        assert_eq!(plain_text("\"it's\"").as_deref(), Some("it's"));
        assert_eq!(plain_text("''").as_deref(), Some(""));
        for unread in ["\"a\" \"b\"", "\"\"\"a\"\"\"", "'\\t'", "r'a'", "'"] {
            assert_eq!(plain_text(unread), None, "{unread}");
        }
    }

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

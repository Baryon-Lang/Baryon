//! The values of an enum's members, and members that repeat one (issue #2314, roadmap
//! 1.9.2153).
//!
//! In Python a member whose value an earlier one has is a second name of that one: with `RED = 1`
//! and `CRIMSON = 1`, `Color.RED == Color.CRIMSON` is `True`. A Baryon member is its position in
//! the class, so the two would compare unequal without a word: two members with one value are an
//! error.
//!
//! Values compare as in Python: `1`, `1.0` and `True` are one value, and a text is its characters.
//! A number may be a [constant expression](crate::constant), the name of an earlier member is that
//! member's value, and `auto()` counts on from the members before it. Any other value, such as a
//! tuple, is not looked into, and passes.

use crate::lower::Lowerer;
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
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
}

impl Given {
    /// The form of `value`.
    fn of(value: &MemberValue) -> Self {
        match value {
            &MemberValue::Number(value) => Self::number(value),
            &MemberValue::Bool(value) => Self::Whole(value.into()),
            MemberValue::Text(text) => Self::Text(text.clone()),
        }
    }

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
                let value = match original {
                    Some(member) => member.value.clone(),
                    None if self.is_auto(value) => self.next_value(value, &members),
                    None => self.member_value(value),
                };
                let given = value.as_ref().map(Given::of);
                let earlier = original.or_else(|| {
                    members.iter().find(|member| {
                        given.is_some() && member.value.as_ref().map(Given::of) == given
                    })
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
                members.push(Member { name, node, value });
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
    fn next_value(&mut self, node: NodeId, members: &[Member<'_>]) -> Option<MemberValue> {
        let mut highest = 0;
        for (position, member) in members.iter().enumerate() {
            let Some(Given::Whole(whole)) = member
                .value
                .as_ref()
                .filter(|value| !matches!(value, MemberValue::Number(Value::Float(_))))
                .map(Given::of)
            else {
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
        let next = if members.is_empty() { 1 } else { highest + 1 };
        let Ok(next) = i64::try_from(next) else {
            self.error(
                node,
                "`auto()` is past the largest `int`",
                "does not fit in `i64`",
                None,
            );
            return None;
        };
        Some(MemberValue::Number(Value::Integer(next)))
    }

    /// The value written at `node`, or `None` when the check does not read it.
    fn member_value(&mut self, node: NodeId) -> Option<MemberValue> {
        match self.tree.kind(node) {
            SyntaxKind::True => Some(MemberValue::Bool(true)),
            SyntaxKind::False => Some(MemberValue::Bool(false)),
            SyntaxKind::StringLiteral => {
                plain_text(self.tree.text(node, self.text)).map(MemberValue::Text)
            }
            _ => self.evaluate_quietly(node).map(MemberValue::Number),
        }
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
    use super::{Given, plain_text};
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
}

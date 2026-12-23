//! The values of an enum's members, and members that repeat one (issue #2314, roadmap
//! 1.9.2153).
//!
//! In Python a member whose value an earlier one has is a second name of that one: with `RED = 1`
//! and `CRIMSON = 1`, `Color.RED == Color.CRIMSON` is `True`. Baryon keeps a member's position and
//! not its value, so the two would compare unequal without a word. Until what `value` is has been
//! chosen, two members with one value are an error.
//!
//! Values compare as in Python: `1`, `1.0` and `True` are one value, and a text is its characters.
//! A number may be a [constant expression](crate::constant), and the name of an earlier member is
//! that member's value. Any other value, such as a tuple, is not looked into, and passes.

use crate::lower::Lowerer;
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

    /// The value written at `node`, or `None` when the check does not read it.
    fn member_value(&mut self, node: NodeId) -> Option<MemberValue> {
        match self.tree.kind(node) {
            SyntaxKind::True => Some(MemberValue::Bool(true)),
            SyntaxKind::False => Some(MemberValue::Bool(false)),
            SyntaxKind::StringLiteral => {
                crate::body::string_literal(self.tree, self.text, node).map(MemberValue::Text)
            }
            _ => self.evaluate_quietly(node).map(MemberValue::Number),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Given;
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
}

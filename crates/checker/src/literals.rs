//! Literal parameter types (decision 0067, amendment of 2026-12-05): a standard-library
//! parameter typed `Literal["RK45"]` takes only an argument written as one of the listed
//! literals, and so picks the overload that lists it.
//!
//! Only the standard library's own files can name `Literal`; the resolver makes it undefined
//! anywhere else. A `Literal` type lowers to the plain type of its values, `str`, `int` or
//! `bool`, so the function's body sees an ordinary parameter. The values themselves stay in
//! the source, and the overload chooser reads them from the parameter's annotation with
//! [`listed`] and compares an argument with [`written`]:
//!
//! ```text
//! def solve_ivp(fun, t_span, y0, method: Literal["RK45"] = "RK45") -> OdeResult
//! def solve_ivp(fun, t_span, y0, method: Literal["DOP853"]) -> OdeResult
//! ```

use crate::lower::Lowerer;
use syntax::{NodeId, Operator, Role, SyntaxKind, SyntaxTree};
use types::{Integer, Primitive, Type, TypeKind};

/// One literal as a `Literal[...]` lists it or a call writes it: its kind and its value, so
/// `"RK45"` and `'RK45'` are the same literal and `1` and `"1"` are not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    /// A string literal's text without its quotes.
    Text(String),
    /// An integer literal, possibly negated.
    Integer(i128),
    /// `True` or `False`.
    Bool(bool),
}

impl Value {
    /// The literal as a program writes it: `"RK45"`, `-1` or `True`.
    pub(crate) fn shown(&self) -> String {
        match self {
            Self::Text(text) => format!("\"{text}\""),
            Self::Integer(value) => value.to_string(),
            Self::Bool(true) => "True".to_owned(),
            Self::Bool(false) => "False".to_owned(),
        }
    }
}

/// The text of the plain string literal `node`, without its quotes; `None` for any other node, and
/// for a literal with a prefix, a backslash or a quote inside.
pub(crate) fn text(tree: &SyntaxTree, text: &str, node: NodeId) -> Option<String> {
    crate::body::string_literal(tree, text, node)
}

/// The literal `node` is, when it is a plain string literal, an integer literal, possibly
/// negated, or `True` or `False`; `None` for any other expression.
pub(crate) fn written(tree: &SyntaxTree, text: &str, node: NodeId) -> Option<Value> {
    match tree.kind(node) {
        SyntaxKind::StringLiteral => crate::body::string_literal(tree, text, node).map(Value::Text),
        SyntaxKind::Integer => integer(tree.text(node, text)).map(Value::Integer),
        SyntaxKind::True => Some(Value::Bool(true)),
        SyntaxKind::False => Some(Value::Bool(false)),
        SyntaxKind::UnaryOperation if tree.node(node).operator() == Operator::Negate => {
            match written(tree, text, tree.child(node, Role::Value)?)? {
                Value::Integer(value) => Some(Value::Integer(-value)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The literals the annotation `annotation` lists when it is `Literal[...]`, in order; `None`
/// when it is any other type. The annotation is read as written, so this also serves a
/// parameter of another file's function.
pub(crate) fn listed(tree: &SyntaxTree, text: &str, annotation: NodeId) -> Option<Vec<Value>> {
    if tree.kind(annotation) != SyntaxKind::Subscript {
        return None;
    }
    let base = tree.child(annotation, Role::Value)?;
    if tree.kind(base) != SyntaxKind::Name || tree.text(base, text) != "Literal" {
        return None;
    }
    arguments(tree, annotation)
        .into_iter()
        .map(|value| written(tree, text, value))
        .collect()
}

/// The arguments of the subscript `subscript`: the items of an unparenthesized tuple, or the
/// one index.
fn arguments(tree: &SyntaxTree, subscript: NodeId) -> Vec<NodeId> {
    let Some(index) = tree.child(subscript, Role::Index) else {
        return Vec::new();
    };
    if tree.kind(index) == SyntaxKind::Tuple
        && !tree
            .node(index)
            .flags()
            .contains(syntax::Flags::PARENTHESIZED)
    {
        tree.children_with(index, Role::Item).collect()
    } else {
        vec![index]
    }
}

/// The value of an integer literal's text, underscores and a base prefix allowed.
fn integer(written: &str) -> Option<i128> {
    let digits = written.replace('_', "");
    let lower = digits.to_ascii_lowercase();
    let (radix, body) = if let Some(body) = lower.strip_prefix("0x") {
        (16, body)
    } else if let Some(body) = lower.strip_prefix("0o") {
        (8, body)
    } else if let Some(body) = lower.strip_prefix("0b") {
        (2, body)
    } else {
        (10, lower.as_str())
    };
    i128::from_str_radix(body, radix).ok()
}

impl<'db> Lowerer<'db> {
    /// The type `Literal[...]` at `node` lowers to: the plain type of its values, `str`, `int`
    /// or `bool`.
    ///
    /// # Errors
    ///
    /// The unknown type, after reporting a `Literal` with no values, a value that is not a
    /// string, integer or `bool` literal, or values of more than one kind.
    pub(crate) fn literal(&mut self, node: NodeId, values: &[NodeId]) -> Type<'db> {
        let hint = Some("for example `Literal[\"RK45\", \"DOP853\"]`");
        let mut kinds = Vec::new();
        for &value in values {
            let Some(found) = written(self.tree, self.text, value) else {
                return self.error(
                    value,
                    "a `Literal` lists string, integer or `bool` literals",
                    "not a literal",
                    hint,
                );
            };
            let kind = match found {
                Value::Text(_) => TypeKind::Str,
                Value::Integer(_) => TypeKind::Primitive(Primitive::Integer(Integer::I64)),
                Value::Bool(_) => TypeKind::Primitive(Primitive::Bool),
            };
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        match kinds.as_slice() {
            [kind] => Type::new(self.db, kind.clone()),
            [] => self.error(
                node,
                "a `Literal` lists at least one value",
                "no values",
                hint,
            ),
            _ => self.error(
                node,
                "the values of a `Literal` are all of one type",
                "values of more than one type",
                hint,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Value, integer};

    /// Integer literals read in every base the language writes, with underscores.
    #[test]
    fn integers_read_in_every_base() {
        assert_eq!(integer("1_000"), Some(1000));
        assert_eq!(integer("0x1F"), Some(31));
        assert_eq!(integer("0o17"), Some(15));
        assert_eq!(integer("0b101"), Some(5));
        assert_eq!(integer("1.5"), None);
    }

    /// A literal is shown as a program writes it.
    #[test]
    fn literals_are_shown_as_written() {
        assert_eq!(Value::Text("RK45".to_owned()).shown(), "\"RK45\"");
        assert_eq!(Value::Integer(-1).shown(), "-1");
        assert_eq!(Value::Bool(false).shown(), "False");
    }
}

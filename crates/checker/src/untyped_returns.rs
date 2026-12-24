//! A function that returns a value but declares no return type, as every Python function
//! without annotations does.
//!
//! Its body reports the missing `-> T` once. Its callers would otherwise take what it gives for
//! `None` and report every use of it, so its signature returns the unknown type instead, which
//! no use reports.
//!
//! ```text
//! error: this function has no return type, so it cannot return `list[str]`
//! ```

use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};

/// Whether the function declared by `statement`, a node of `tree` over `text`, returns a value
/// that is surely not `None`: a number, a text, a display, arithmetic or a comparison of numbers
/// and texts, or a variable that is assigned one. `return other()` is not one, since a function
/// with no return type may end so when `other` returns nothing, and neither is `return a + b` of a
/// class, whose `__add__` may.
pub(crate) fn returns_a_value(tree: &SyntaxTree, text: &str, statement: NodeId) -> bool {
    let plain = plain_parameters(tree, text, statement);
    let is_value = |node| is_value(tree, text, &plain, node);
    let mut pending: Vec<NodeId> = tree.children_with(statement, Role::Body).collect();
    let mut returned = Vec::new();
    let mut valued = Vec::new();
    while let Some(node) = pending.pop() {
        match tree.kind(node) {
            SyntaxKind::Return => {
                let value = tree.child(node, Role::Value);
                if value.is_some_and(is_value) {
                    return true;
                }
                returned.extend(value.filter(|&value| tree.kind(value) == SyntaxKind::Name));
            }
            SyntaxKind::Assign => {
                let value = tree.child(node, Role::Value);
                if value.is_some_and(is_value) {
                    valued.extend(tree.children_with(node, Role::Target));
                }
            }
            SyntaxKind::FunctionDefinition | SyntaxKind::ClassDefinition => {}
            _ => pending.extend(tree.children(node)),
        }
    }
    returned.iter().any(|&name| {
        valued
            .iter()
            .any(|&target| tree.text(target, text) == tree.text(name, text))
    })
}

/// The names of the parameters of the function `statement` that are declared as a number, a text
/// or a `bool`, whose operators give a value.
fn plain_parameters<'a>(tree: &SyntaxTree, text: &'a str, statement: NodeId) -> Vec<&'a str> {
    tree.children_with(statement, Role::Parameters)
        .flat_map(|parameters| tree.children(parameters))
        .filter_map(|parameter| {
            let annotation = tree.child(parameter, Role::Annotation)?;
            let name = tree.child(parameter, Role::Name)?;
            matches!(
                tree.text(annotation, text),
                "int" | "float" | "str" | "bool" | "i32" | "i64" | "u8" | "u64" | "f32" | "f64"
            )
            .then(|| tree.text(name, text))
        })
        .collect()
}

/// Whether the expression `node` has a value other than `None`, where the names `plain` stand for
/// numbers and texts and the others for anything.
fn is_value(tree: &SyntaxTree, text: &str, plain: &[&str], node: NodeId) -> bool {
    let operand = |node: NodeId| {
        is_value(tree, text, plain, node)
            || (tree.kind(node) == SyntaxKind::Name && plain.contains(&tree.text(node, text)))
    };
    if matches!(
        tree.kind(node),
        SyntaxKind::BinaryOperation | SyntaxKind::Compare
    ) {
        return tree.child(node, Role::Left).is_some_and(operand)
            && tree.child(node, Role::Right).is_none_or(operand);
    }
    matches!(
        tree.kind(node),
        SyntaxKind::Integer
            | SyntaxKind::Float
            | SyntaxKind::Imaginary
            | SyntaxKind::True
            | SyntaxKind::False
            | SyntaxKind::StringLiteral
            | SyntaxKind::FormattedString
            | SyntaxKind::List
            | SyntaxKind::Tuple
            | SyntaxKind::Dictionary
            | SyntaxKind::Set
            | SyntaxKind::ListComprehension
            | SyntaxKind::DictionaryComprehension
            | SyntaxKind::SetComprehension
            | SyntaxKind::BooleanOperation
    )
}

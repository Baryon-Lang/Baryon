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
/// that is surely not `None`: a number, a text, a display, a comparison or arithmetic, or a
/// variable that is assigned one. `return other()` is not one, since a function with no return
/// type may end so when `other` returns nothing.
pub(crate) fn returns_a_value(tree: &SyntaxTree, text: &str, statement: NodeId) -> bool {
    let mut pending: Vec<NodeId> = tree.children_with(statement, Role::Body).collect();
    let mut returned = Vec::new();
    let mut valued = Vec::new();
    while let Some(node) = pending.pop() {
        match tree.kind(node) {
            SyntaxKind::Return => {
                let value = tree.child(node, Role::Value);
                if value.is_some_and(|value| is_value(tree, value)) {
                    return true;
                }
                returned.extend(value.filter(|&value| tree.kind(value) == SyntaxKind::Name));
            }
            SyntaxKind::Assign => {
                let value = tree.child(node, Role::Value);
                if value.is_some_and(|value| is_value(tree, value)) {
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

/// Whether the expression `node` has a value other than `None` whatever its names stand for.
fn is_value(tree: &SyntaxTree, node: NodeId) -> bool {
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
            | SyntaxKind::BinaryOperation
            | SyntaxKind::Compare
    )
}

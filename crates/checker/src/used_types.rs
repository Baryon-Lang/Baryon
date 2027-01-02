//! The type a note proposes for a parameter written without one, from how its function uses it:
//! `u[1:-1]` is an array and `f(x)` a function.
//!
//! The note is an example to write down and correct, so a likely type is enough. Where no use says,
//! the default value and the name do ([`example_type`](crate::example_types::example_type)).

use crate::example_types::named_type;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};

/// The attributes and methods that an array has and a list, a text or a number has not.
const ARRAY_MEMBERS: [&str; 16] = [
    "T", "argmax", "argmin", "argsort", "astype", "cumsum", "dot", "flatten", "max", "mean", "min",
    "ravel", "reshape", "shape", "std", "sum",
];

/// The type that the body of `function` shows its parameter `name` to have: an array of as many
/// dimensions as it is indexed by, or a function. `None` when no use of it says.
///
/// Cost: one pass over the function, and only for a parameter that misses its type.
pub(crate) fn used_type(
    tree: &SyntaxTree,
    text: &str,
    (function, name): (NodeId, &str),
) -> Option<String> {
    let mut uses = Uses {
        tree,
        text,
        name,
        rank: 0,
        calls: None,
    };
    for statement in tree.children_with(function, Role::Body) {
        uses.visit(statement);
    }
    match (uses.calls, uses.rank) {
        (Some(arguments), _) => {
            let arguments = vec!["f64"; arguments].join(", ");
            Some(format!("Callable[[{arguments}], f64]"))
        }
        (None, 0) => None,
        // `line[1:]` of a text, or `words[0]` of a list, is no array.
        (None, 1) if named_type(name) != "f64" => None,
        (None, rank) => Some(format!("Array[f64, {rank}]")),
    }
}

/// What a walk through a function has found about one of its parameters.
struct Uses<'a> {
    /// The file's tree.
    tree: &'a SyntaxTree,
    /// The file's text, for reading names.
    text: &'a str,
    /// The parameter's name.
    name: &'a str,
    /// The most dimensions it is indexed by, 1 when only an attribute of it is read; 0 for none.
    rank: usize,
    /// The number of arguments it is called with, if it is called.
    calls: Option<usize>,
}

impl Uses<'_> {
    /// Notes what `node` and everything in it says.
    fn visit(&mut self, node: NodeId) {
        match self.tree.kind(node) {
            SyntaxKind::Subscript if self.is_parameter(node, Role::Value) => {
                let rank = self.tree.child(node, Role::Index).map_or(0, |index| {
                    match self.tree.kind(index) {
                        SyntaxKind::Tuple => {
                            let places = self.tree.children(index);
                            places
                                .filter(|&place| self.tree.kind(place) != SyntaxKind::None)
                                .count()
                        }
                        SyntaxKind::StringLiteral => 0,
                        _ => 1,
                    }
                });
                self.rank = self.rank.max(rank);
            }
            SyntaxKind::Attribute if self.is_parameter(node, Role::Value) => {
                let member = self.tree.child(node, Role::Attribute);
                let member = member.map(|member| self.tree.text(member, self.text));
                if member.is_some_and(|member| ARRAY_MEMBERS.contains(&member)) {
                    self.rank = self.rank.max(1);
                }
            }
            SyntaxKind::Call if self.is_parameter(node, Role::Function) => {
                let arguments = self.tree.child(node, Role::Arguments);
                let count = arguments.map_or(0, |list| self.tree.children(list).count());
                self.calls = Some(count);
            }
            _ => {}
        }
        for child in self.tree.children(node) {
            self.visit(child);
        }
    }

    /// Whether the child of `node` in `role` is the parameter itself.
    fn is_parameter(&self, node: NodeId, role: Role) -> bool {
        self.tree.child(node, role).is_some_and(|child| {
            self.tree.kind(child) == SyntaxKind::Name
                && self.tree.text(child, self.text) == self.name
        })
    }
}

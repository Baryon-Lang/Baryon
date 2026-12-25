//! Texts that would need the name of a unit left open (decision 0124): `print(self.x)` in a method
//! of `class Position[V, U: Unit]`, where `x` is a `Quantity[V, U]`.
//!
//! Units are erased before a generic body is compiled for its types, so the body never learns
//! which unit its `U` is, and it cannot write one. Showing such a value is an error where it is
//! written, and so is handing it to a function that shows its `T`, directly or through others.
//! Outside the generic definition the unit is known, and `print(position)` writes it.
//!
//! ```text
//! error: the unit `U` has no text here
//! ```

use crate::body::relations;
use crate::instances::{in_scope, instance};
use crate::open_units::unit_parameters;
use crate::outline::{Entry, Kind, outline};
use database::{File, Package};
use diagnostics::Diagnostic;
use std::collections::HashSet;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Callee, Item, Type, TypeDb, TypeKind, TypedBody};

/// The errors of the functions in `file`, a file of `package`, that show a value whose unit is a
/// unit parameter.
///
/// Cost: nothing for a function without a unit parameter in scope; for one with, a walk of its
/// body and, once each, of the generic functions it hands such a value to.
pub(crate) fn check(db: &dyn TypeDb, package: Package, file: File) -> Vec<Diagnostic> {
    let tree = db.parse(file).tree();
    let mut found = Vec::new();
    for entry in outline(db, file).entries() {
        if entry.kind != Kind::Function {
            continue;
        }
        let units = units_in_scope(db, file, entry);
        if units.is_empty() {
            continue;
        }
        let typed = db.body(Item::new(db, package, file, entry.name));
        let open = |ty: Type<'_>| units.iter().any(|&unit| relations::mentions(db, ty, unit));
        for node in shown((tree, entry.statement), typed) {
            if typed.expression(node).is_some_and(open) {
                found.push(no_text(tree, node));
            }
        }
        for (&node, call) in &typed.calls {
            if tree.kind(node.0) != SyntaxKind::Call {
                continue;
            }
            let Some((callee, arguments)) = instance(db, (tree, typed), node.0, call) else {
                continue;
            };
            let mut visited = HashSet::new();
            let through = arguments.iter().enumerate().any(|(index, &argument)| {
                !matches!(
                    argument.kind(db),
                    TypeKind::Parameter { .. } | TypeKind::Unit(_)
                ) && open(argument)
                    && shows(db, callee, index, &mut visited)
            });
            if through {
                found.push(no_text(tree, node.0));
            }
        }
    }
    found
}

/// The unit parameters in scope in the function `entry` of `file`, as types: its class's and its
/// own.
fn units_in_scope<'db>(db: &'db dyn TypeDb, file: File, entry: &Entry) -> Vec<Type<'db>> {
    let class = entry.class.and_then(|class| outline(db, file).get(class));
    [class.map(|class| class.statement), Some(entry.statement)]
        .into_iter()
        .flatten()
        .flat_map(|statement| unit_parameters(db, file, statement))
        .map(|name| Type::new(db, TypeKind::Parameter { file, name }))
        .collect()
}

/// Whether the function `item` shows a value whose type mentions its type parameter at `index`,
/// itself or through a function it hands the value to.
fn shows<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
    index: usize,
    visited: &mut HashSet<(Item<'db>, usize)>,
) -> bool {
    if !visited.insert((item, index)) {
        return false;
    }
    let file = item.file(db);
    let Some(entry) = outline(db, file).get(item.name(db)) else {
        return false;
    };
    let Some(&name) = in_scope(db, file, entry).get(index) else {
        return false;
    };
    let parameter = Type::new(db, TypeKind::Parameter { file, name });
    let (tree, typed) = (db.parse(file).tree(), db.body(item));
    shown((tree, entry.statement), typed)
        .into_iter()
        .any(|node| {
            typed
                .expression(node)
                .is_some_and(|ty| relations::mentions(db, ty, parameter))
        })
        || typed.calls.iter().any(|(node, call)| {
            let Some((callee, arguments)) = instance(db, (tree, typed), node.0, call) else {
                return false;
            };
            arguments.iter().enumerate().any(|(index, &argument)| {
                relations::mentions(db, argument, parameter) && shows(db, callee, index, visited)
            })
        })
}

/// The expressions in `statement` that become text: what `print`, `str` and `repr` are given, and
/// what an f-string interpolates.
fn shown((tree, statement): (&SyntaxTree, NodeId), typed: &TypedBody<'_>) -> Vec<NodeId> {
    let mut found = Vec::new();
    let mut stack = vec![statement];
    while let Some(node) = stack.pop() {
        match tree.kind(node) {
            SyntaxKind::Interpolation => found.extend(tree.child(node, Role::Value)),
            SyntaxKind::Call => {
                let builtin = typed.call(node).and_then(|call| match &call.callee {
                    Callee::Builtin(name) => Some((name.as_str(), &call.arguments)),
                    _ => None,
                });
                if let Some(("print" | "str" | "repr", arguments)) = builtin {
                    found.extend(arguments.iter().flatten().map(|key| key.0));
                    found.extend(
                        tree.child(node, Role::Arguments)
                            .into_iter()
                            .flat_map(|list| tree.children_with(list, Role::Item)),
                    );
                }
            }
            _ => {}
        }
        stack.extend(tree.children(node));
    }
    found.sort_unstable_by_key(|node| node.index());
    found.dedup();
    found
}

/// The error at `node`, where a unit left open would be written as text.
fn no_text(tree: &SyntaxTree, node: NodeId) -> Diagnostic {
    Diagnostic::error("a unit parameter has no text inside the generic definition")
        .with_primary(tree.span(node), "its unit is not known here")
        .with_note(
            "the definition is compiled once for every unit; show the value where the unit is known, \
             outside it, or show its number with `.value` (decision 0124)",
        )
}

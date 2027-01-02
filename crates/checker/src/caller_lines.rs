//! Functions that warn at their caller's line, `warnings.warn(text, stacklevel=2)`, read as
//! values (row 1.9.2288).
//!
//! Every direct call passes such a function its own line, hidden from the program. A call through
//! a `Callable` has no place for it, so the function cannot be handed on, `sorted(xs, key=f)`.
//! What a function warns at is known once its body is checked, so this looks at the bodies of a
//! file afterwards.

use crate::outline::{Kind, outline};
use database::{File, Package};
use diagnostics::Diagnostic;
use std::collections::BTreeSet;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Item, TypeDb, TypeKind};

/// An error at each place in `file` that reads a function which warns at its caller's line as a
/// value instead of calling it.
pub(crate) fn check(db: &dyn TypeDb, package: Package, file: File) -> Vec<Diagnostic> {
    let tree = db.parse(file).tree();
    let mut found = Vec::new();
    for entry in outline(db, file).entries() {
        if entry.kind != Kind::Function {
            continue;
        }
        let typed = db.body(Item::new(db, package, file, entry.name));
        let called: BTreeSet<NodeId> = typed
            .expressions
            .keys()
            .filter(|key| tree.kind(key.0) == SyntaxKind::Call)
            .filter_map(|key| tree.child(key.0, Role::Function))
            .collect();
        for (node, ty) in &typed.expressions {
            let TypeKind::Function { item, .. } = ty.kind(db) else {
                continue;
            };
            if called.contains(&node.0) || !db.body(*item).caller_location {
                continue;
            }
            let message = "a function that warns at its caller's line is not built as a value yet";
            found.push(
                Diagnostic::error(message)
                    .with_primary(tree.span(node.0), "its caller is not known here")
                    .with_note(
                        "call it directly, pass a `lambda` that calls it, or leave out \
                         `stacklevel=2`",
                    ),
            );
        }
    }
    found
}

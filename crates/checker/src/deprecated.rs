//! `@deprecated` (decision 0082, rule 7): Python 3.13's `warnings.deprecated`, as a compiler
//! warning at each call instead of a warning when the program runs.
//!
//! `@deprecated("message")` or `@warnings.deprecated("message")` before a `def` or a `class`
//! marks the function, method or class. Each call of it, a class's construction included, is
//! a warning that names it and gives the message, which `baryon check` and the editor show,
//! and `baryon build -W error` turns into an error. Nothing happens when the program runs.
//!
//! This module finds the mark and its message, and reports a mark whose message is not one
//! string literal, since the message is read when the program is compiled.

use crate::outline::outline;
use database::{Db, File};
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};

/// The message of the `@deprecated` mark of the function, method or class whose `Name` node
/// is `name`, in `file`, or `None` when it has none or its mark is not sound.
///
/// Cost: a search of the file's outline, which holds tens of definitions.
pub(crate) fn deprecation(db: &dyn Db, file: File, name: NodeId) -> Option<String> {
    let entry = outline(db, file).get(name)?;
    let (tree, text) = (db.parse(file).tree(), file.source(db).text());
    let (_, call) = marked(tree, text, entry.statement)?;
    message(tree, text, call).map(str::to_owned)
}

/// The `@deprecated` decorator of the definition `statement` and its `Call` node, if it has
/// one, spelled `deprecated(...)` or `warnings.deprecated(...)`.
fn marked(tree: &SyntaxTree, text: &str, statement: NodeId) -> Option<(NodeId, NodeId)> {
    tree.children_with(statement, Role::Decorator)
        .find_map(|decorator| {
            let call = tree.child(decorator, Role::Value)?;
            let function = (tree.kind(call) == SyntaxKind::Call)
                .then(|| tree.child(call, Role::Function))??;
            let named = match tree.kind(function) {
                SyntaxKind::Name => tree.text(function, text) == "deprecated",
                SyntaxKind::Attribute => tree.text(function, text) == "warnings.deprecated",
                _ => false,
            };
            named.then_some((decorator, call))
        })
}

/// The message of the mark `call` when it is one string literal and nothing else, without
/// its quotes.
fn message<'text>(tree: &SyntaxTree, text: &'text str, call: NodeId) -> Option<&'text str> {
    let arguments: Vec<NodeId> = tree
        .child(call, Role::Arguments)
        .into_iter()
        .flat_map(|list| tree.children_with(list, Role::Item))
        .collect();
    let [argument] = arguments[..] else {
        return None;
    };
    (tree.kind(argument) == SyntaxKind::StringLiteral)
        .then(|| tree.text(argument, text))
        .and_then(|literal| literal.get(1..literal.len().checked_sub(1)?))
}

/// An error for each `@deprecated` mark in `file` whose message is not one string literal, at
/// the decorator, in source order.
pub(crate) fn check(db: &dyn Db, file: File) -> Vec<Diagnostic> {
    let (tree, text) = (db.parse(file).tree(), file.source(db).text());
    outline(db, file)
        .entries()
        .iter()
        .filter_map(|entry| marked(tree, text, entry.statement))
        .filter(|&(_, call)| message(tree, text, call).is_none())
        .map(|(decorator, _)| {
            Diagnostic::error("`@deprecated` takes one message, written as a string")
                .with_primary(tree.span(decorator), "no message")
                .with_note(
                    "the message is shown where the program is compiled, so it is written out: \
                     `@deprecated(\"use `step` instead\")` (decision 0082)",
                )
        })
        .collect()
}

/// The warning for a call of `name`, deprecated with `message`, at `node` of `tree`, the
/// function the call writes.
pub(crate) fn warning(tree: &SyntaxTree, node: NodeId, name: &str, message: &str) -> Diagnostic {
    Diagnostic::warning(format!("`{name}` is deprecated: {message}"))
        .with_primary(tree.span(node), "deprecated")
        .with_note(
            "`@deprecated` marks it; `baryon build -W error` makes this an error (decision 0082)",
        )
}

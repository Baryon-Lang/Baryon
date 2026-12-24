//! `@property` (decision 0083, roadmap 3.34.2): a struct's method that is read as an
//! attribute, `t.jd`, and computed again on every read.
//!
//! This module finds the methods a file marks and checks each where it is defined: it is a
//! method of a struct, takes `self` and nothing else, and declares the type it gives. Reading
//! one is checked with the bodies (the `body::properties` module).
//!
//! Not built yet, each reported at the definition: a property whose `self` is `InOut` or
//! `Owned`, and one with type parameters of its own.

use crate::classes::Classes;
use crate::outline::{Base, Entry, Kind, outline};
use database::{Db, File};
use diagnostics::Diagnostic;
use std::collections::BTreeMap;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Item, Mode, TypeDb};

/// The methods `file` marks `@property`, each found by its `Name` node. Cached until the file's
/// tree changes.
///
/// Cost: one pass over the file's classes and their methods.
#[salsa::tracked(returns(ref))]
pub(crate) fn properties(db: &dyn Db, file: File) -> BTreeMap<NodeId, NodeId> {
    let tree = db.parse(file).tree();
    let text = file.source(db).text();
    outline(db, file)
        .entries()
        .iter()
        .filter(|entry| matches!(entry.kind, Kind::Class(_)))
        .flat_map(|entry| tree.children_with(entry.statement, Role::Body))
        .filter(|&method| marked(tree, text, method).is_some())
        .filter_map(|method| Some((tree.child(method, Role::Name)?, method)))
        .collect()
}

/// Whether the method `item` is a property.
pub(crate) fn is_property(db: &dyn TypeDb, item: Item<'_>) -> bool {
    properties(db, item.file(db)).contains_key(&item.name(db))
}

/// The field a property gives a copy of: `meta` for the method `item` when it is a property whose
/// body ends in `return self.meta.copy()`. `None` for one that computes its value, and for a field
/// that starts with `_`, which a program does not name.
pub(crate) fn copied_field<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> Option<&'db str> {
    let file = item.file(db);
    let tree = db.parse(file).tree();
    let &method = properties(db, file).get(&item.name(db))?;
    let last = tree.children_with(method, Role::Body).last()?;
    let given = tree.text(last, file.source(db).text());
    let field = given
        .strip_prefix("return self.")?
        .strip_suffix(".copy()")?;
    let named = field.chars().all(|c| c.is_alphanumeric() || c == '_');
    (named && !field.starts_with('_')).then_some(field)
}

/// Whether the definition `method` is marked `@property`.
pub(crate) fn is_marked_property(tree: &SyntaxTree, text: &str, method: NodeId) -> bool {
    marked(tree, text, method).is_some()
}

/// The `@property` decorator of the definition `method`, if it is a function with one.
fn marked(tree: &SyntaxTree, text: &str, method: NodeId) -> Option<NodeId> {
    if tree.kind(method) != SyntaxKind::FunctionDefinition {
        return None;
    }
    tree.children_with(method, Role::Decorator)
        .find(|&decorator| {
            tree.child(decorator, Role::Value).is_some_and(|value| {
                tree.kind(value) == SyntaxKind::Name && tree.text(value, text) == "property"
            })
        })
}

impl Classes<'_> {
    /// Reports each `@property` of the class `entry` that does not fit decision 0083, at the
    /// method's name.
    pub(crate) fn properties(&self, entry: &Entry, base: Base, diagnostics: &mut Vec<Diagnostic>) {
        let methods = self
            .tree
            .children_with(entry.statement, Role::Body)
            .filter(|&method| marked(self.tree, self.text, method).is_some());
        for method in methods {
            let Some(name) = self.tree.child(method, Role::Name) else {
                continue;
            };
            if let Some(error) = self.unfit_property(method, name, base) {
                diagnostics.push(error);
            }
        }
    }

    /// The first reason the property `method`, named by the node `name`, of a class with the
    /// base `base` does not fit, or `None` when it does.
    fn unfit_property(&self, method: NodeId, name: NodeId, base: Base) -> Option<Diagnostic> {
        let written = self.text(name);
        let span = self.tree.span(name);
        if !matches!(base, Base::Struct | Base::Error) {
            return Some(
                Diagnostic::error("`@property` is for a method of a struct")
                    .with_primary(span, "not a struct's method")
                    .with_note("a trait lists methods, and an enum has members only"),
            );
        }
        let item = Item::new(self.db, self.package, self.file, name);
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        if signature.parameters.len() != 1 {
            return Some(
                Diagnostic::error(format!(
                    "the property `{written}` takes `self` and nothing else"
                ))
                .with_primary(span, "wrong parameters")
                .with_note(format!(
                    "it is read as `value.{written}`, with nothing to pass; a method that \
                         takes arguments is written without `@property`"
                )),
            );
        }
        if self.tree.child(method, Role::Returns).is_none() {
            return Some(
                Diagnostic::error(format!(
                    "the property `{written}` does not say what it gives"
                ))
                .with_primary(span, "no return type")
                .with_note(format!("declare it: `def {written}(self) -> f64:`")),
            );
        }
        let unbuilt = if signature.parameters[0].mode != Mode::Borrow {
            Some("a property that takes `self` as `InOut` or `Owned`")
        } else if !signature.type_parameters.is_empty() {
            Some("a property with type parameters of its own")
        } else {
            None
        };
        unbuilt.map(|what| {
            Diagnostic::error(format!("{what} is not built yet"))
                .with_primary(span, "not built yet")
                .with_note("write it as a method, without `@property`, and call it")
        })
    }
}

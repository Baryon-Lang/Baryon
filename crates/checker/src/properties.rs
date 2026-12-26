//! `@property` (decision 0083, roadmap 3.34.2): a struct's method that is read as an
//! attribute, `t.jd`, and computed again on every read.
//!
//! This module finds the methods a file marks and checks each where it is defined: it is a
//! method of a struct, takes `self` and nothing else, and declares the type it gives. Reading
//! one is checked with the bodies (the `body::properties` module).
//!
//! A `@cached_property` (decision 0125) is a property that keeps the value of its first
//! read: the struct's declaration gives it a slot, and a read is a place in the struct.
//!
//! Not built yet, each reported at the definition: a property whose `self` is `InOut` or
//! `Owned`, one with type parameters of its own, and a `@cached_property` that gives a data frame
//! or an array of text.

use crate::classes::Classes;
use crate::outline::{Base, Entry, Kind, outline};
use database::{Db, File};
use diagnostics::Diagnostic;
use std::collections::{BTreeMap, BTreeSet};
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
        .filter(|&method| is_marked_property(tree, text, method))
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
    marked(tree, text, method, DECORATORS).is_some()
}

/// Whether the method `item` is a `@cached_property`: one that keeps the value of its first read.
pub(crate) fn is_kept(db: &dyn TypeDb, item: Item<'_>) -> bool {
    kept_properties(db, item.file(db)).contains(&item.name(db))
}

/// The `Name` nodes of the methods `file` marks `@cached_property`. Cached as
/// [`properties`] is.
#[salsa::tracked(returns(ref))]
fn kept_properties(db: &dyn Db, file: File) -> BTreeSet<NodeId> {
    let tree = db.parse(file).tree();
    let text = file.source(db).text();
    outline(db, file)
        .entries()
        .iter()
        .filter(|entry| matches!(entry.kind, Kind::Class(_)))
        .flat_map(|entry| tree.children_with(entry.statement, Role::Body))
        .filter(|&method| is_marked_kept(tree, text, method))
        .filter_map(|method| tree.child(method, Role::Name))
        .collect()
}

/// Whether the definition `method` is marked `@cached_property`.
pub(crate) fn is_marked_kept(tree: &SyntaxTree, text: &str, method: NodeId) -> bool {
    marked(tree, text, method, &DECORATORS[1..]).is_some()
}

/// The decorators of a method that is read as an attribute: first `@property`, then the ways to
/// write the one that keeps its value.
const DECORATORS: &[&str] = &["property", "cached_property", "functools.cached_property"];

/// The decorator of the definition `method` that is one of `names`, if it is a function with one.
fn marked(tree: &SyntaxTree, text: &str, method: NodeId, names: &[&str]) -> Option<NodeId> {
    if tree.kind(method) != SyntaxKind::FunctionDefinition {
        return None;
    }
    tree.children_with(method, Role::Decorator)
        .find(|&decorator| {
            tree.child(decorator, Role::Value).is_some_and(|value| {
                matches!(tree.kind(value), SyntaxKind::Name | SyntaxKind::Attribute)
                    && names.contains(&tree.text(value, text))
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
            .filter(|&method| is_marked_property(self.tree, self.text, method));
        let copies = matches!(&entry.kind, Kind::Class(class) if class.copy);
        for method in methods {
            let Some(name) = self.tree.child(method, Role::Name) else {
                continue;
            };
            if let Some(error) = self.unfit_property(method, name, base) {
                diagnostics.push(error);
            } else if copies && is_marked_kept(self.tree, self.text, method) {
                diagnostics.push(self.kept_in_copy(name));
            }
        }
    }

    /// The error for a `@cached_property`, named by the node `name`, of a `Copy` struct.
    fn kept_in_copy(&self, name: NodeId) -> Diagnostic {
        Diagnostic::error("a `Copy` struct cannot have a `@cached_property`")
            .with_primary(self.tree.span(name), "keeps a value")
            .with_note(
                "a `Copy` struct is copied by its bits, so two copies would own one kept value; \
                 use `@property`, or remove `Copy`",
            )
    }

    /// Why a `@cached_property` of the type `ty` is not built, if it is not: a frame, an array of
    /// text or an array with gaps is stored in another form than its type.
    fn unbuilt_kept(&self, ty: types::Type<'_>) -> Option<&'static str> {
        match ty.kind(self.db) {
            &types::TypeKind::Fallible { value, .. } => self.unbuilt_kept(value),
            types::TypeKind::DataFrame { .. }
            | types::TypeKind::TextArray
            | types::TypeKind::OptionalArray(_)
            | types::TypeKind::None => Some("a `@cached_property` of this type"),
            _ => None,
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
        let mut instead = "write it as a method, without `@property`, and call it";
        let unbuilt = if signature.parameters[0].mode != Mode::Borrow {
            Some("a property that takes `self` as `InOut` or `Owned`")
        } else if !signature.type_parameters.is_empty() {
            Some("a property with type parameters of its own")
        } else if is_marked_kept(self.tree, self.text, method) {
            instead = "write `@property`, which computes the value on every read";
            self.unbuilt_kept(signature.returns)
        } else {
            None
        };
        unbuilt.map(|what| {
            Diagnostic::error(format!("{what} is not built yet"))
                .with_primary(span, "not built yet")
                .with_note(instead)
        })
    }
}

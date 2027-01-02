//! Forms that no stage builds, reported where the program uses them (row 1.9.2288).
//!
//! `matrix @= other` is not built yet. In a function that the build always reaches, the check says
//! so at the form itself. But a generic function is built for its calls alone: one that nothing
//! calls is never built, and a program of 1.0.0 may hold one with such a form, which still has to
//! build (decision 0105). The same goes for a constant, a class and a default value that nothing
//! uses. So the form is noted where it stands ([`Lowerer::unbuilt`](crate::lower::Lowerer::unbuilt)),
//! and this module follows what the functions of a file use and reports the use:
//!
//! ```text
//! error: `step` cannot be used: `@=` is not built yet
//! ```

use crate::caller_lines;
use crate::field_defaults;
use crate::outline::{Entry, Kind, outline, type_parameters};
use crate::unknown_functions::callables;
use database::{Definition, File, Package};
use diagnostics::{Diagnostic, Severity};
use source::Span;
use std::collections::HashMap;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Callee, Declaration, Item, TypeDb};

/// Whether `item` is a function that is built for its calls alone: one with type parameters, its
/// class's included, or with a `Callable` parameter (decision 0026).
pub(crate) fn is_open<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> bool {
    let file = item.file(db);
    let Some(entry) = outline(db, file).get(item.name(db)) else {
        return false;
    };
    entry.kind == Kind::Function
        && (is_generic(db, file, entry.class)
            || !type_parameters(db.parse(file).tree(), entry.statement).is_empty()
            || !callables(db, item).is_empty())
}

/// Whether the class whose `Name` node is `class` has type parameters.
fn is_generic(db: &dyn TypeDb, file: File, class: Option<NodeId>) -> bool {
    class
        .and_then(|class| outline(db, file).get(class))
        .is_some_and(
            |entry| matches!(&entry.kind, Kind::Class(class) if !class.type_parameters.is_empty()),
        )
}

/// The error that the note `found` of a form that no stage builds becomes; any other diagnostic as
/// it is.
pub(crate) fn as_error(found: &Diagnostic) -> Diagnostic {
    if found.severity() != Severity::Note {
        return found.clone();
    }
    described(Diagnostic::error(found.message()), found, true)
}

/// `error` with the labels and the notes of `found`; its main label too when `primary`, and beside
/// that of `error` otherwise.
fn described(mut error: Diagnostic, found: &Diagnostic, primary: bool) -> Diagnostic {
    if let Some(label) = found.primary() {
        error = if primary {
            error.with_primary(label.span(), label.message())
        } else {
            error.with_secondary(label.span(), label.message())
        };
    }
    for label in found.secondary() {
        error = error.with_secondary(label.span(), label.message());
    }
    for note in found.notes() {
        error = error.with_note(note);
    }
    error
}

/// The diagnostics of the declaration of `entry`, a definition in `file`, and, for a function, of
/// its body: a form that no stage builds only where the build always reaches it.
pub(crate) fn reported(
    db: &dyn TypeDb,
    package: Package,
    file: File,
    entry: &Entry,
) -> Vec<Diagnostic> {
    let item = Item::new(db, package, file, entry.name);
    let mut found = db.declaration(item).diagnostics.clone();
    if entry.kind != Kind::Function {
        found.retain(|one| one.severity() != Severity::Note);
        return found;
    }
    found.extend(db.body(item).diagnostics.iter().cloned());
    if is_open(db, item) {
        found.retain(|one| one.severity() != Severity::Note);
        return found;
    }
    found.extend(caller_lines::read_as_values(db, item));
    let tree = db.parse(file).tree();
    found.retain(|one| one.severity() != Severity::Note || !is_in_default(tree, entry, one));
    found.iter().map(as_error).collect()
}

/// The diagnostics of the default of the struct field whose `Name` node is `name`, of which the
/// build reaches a generic struct's only where it is left out.
pub(crate) fn default(
    db: &dyn TypeDb,
    package: Package,
    file: File,
    name: NodeId,
) -> Vec<Diagnostic> {
    let found = &db.body(Item::new(db, package, file, name)).diagnostics;
    let class = field_defaults::find(db.parse(file).tree(), name).map(|(class, _)| class);
    let generic = is_generic(db, file, class);
    found
        .iter()
        .filter(|one| !generic || one.severity() != Severity::Note)
        .map(as_error)
        .collect()
}

/// Whether `found` lies in the default value of a parameter of the function `entry`, which a call
/// that gives the argument never computes.
fn is_in_default(tree: &SyntaxTree, entry: &Entry, found: &Diagnostic) -> bool {
    parameters(tree, entry.statement)
        .any(|parameter| is_within(tree, tree.child(parameter, Role::Default), found))
}

/// Whether the main label of `found` lies in `node`.
fn is_within(tree: &SyntaxTree, node: Option<NodeId>, found: &Diagnostic) -> bool {
    let (Some(node), Some(label)) = (node, found.primary()) else {
        return false;
    };
    let (outer, inner) = (tree.span(node), label.span());
    outer.start() <= inner.start() && inner.end() <= outer.end()
}

/// The parameters of the function `statement`.
fn parameters(tree: &SyntaxTree, statement: NodeId) -> impl Iterator<Item = NodeId> {
    (tree.child(statement, Role::Parameters).into_iter()).flat_map(|list| tree.children(list))
}

/// An error at each first use in `file`, a file of `package`, of something that holds a form no
/// stage builds.
///
/// Cost: one look at the names and calls of each function that the build always reaches, and one at
/// those of each generic function, constant and class they use, in any file.
pub(crate) fn check(db: &dyn TypeDb, package: Package, file: File) -> Vec<Diagnostic> {
    let mut followed = Followed {
        db,
        known: HashMap::new(),
        depth: 0,
    };
    let mut found: Vec<(Item, Diagnostic)> = Vec::new();
    for entry in outline(db, file).entries() {
        let item = Item::new(db, package, file, entry.name);
        if entry.kind != Kind::Function || is_open(db, item) {
            continue;
        }
        for (place, used, fault) in followed.uses(item) {
            if found.iter().all(|(reported, _)| *reported != used) {
                found.push((used, at(db, place, used, &fault)));
            }
        }
    }
    found.into_iter().map(|(_, error)| error).collect()
}

/// The error at `place`, where the program uses `used`, which holds the form that `fault` names.
fn at<'db>(db: &'db dyn TypeDb, place: Span, used: Item<'db>, fault: &Diagnostic) -> Diagnostic {
    let file = used.file(db);
    let (tree, text) = (db.parse(file).tree(), file.source(db).text());
    let name = tree.text(used.name(db), text);
    let message = format!("`{name}` cannot be used: {}", fault.message());
    let error = Diagnostic::error(message).with_primary(place, "used here");
    described(error, fault, false)
}

/// Something a function uses that holds a form no stage builds: where it uses it, what it is, and
/// the form.
type Use<'db> = (Span, Item<'db>, Diagnostic);

/// Follows what functions use, each once.
struct Followed<'db> {
    /// The database.
    db: &'db dyn TypeDb,
    /// What was found in each item; `None` too for one still being looked at, whose own uses of
    /// itself add nothing.
    known: HashMap<Item<'db>, Option<Diagnostic>>,
    /// How many items are being looked at, each used by the one before it.
    depth: usize,
}

impl<'db> Followed<'db> {
    /// The first form that no stage builds in `item`, a generic function, a constant or a class, or
    /// in what it uses.
    fn fault(&mut self, item: Item<'db>) -> Option<Diagnostic> {
        if let Some(known) = self.known.get(&item) {
            return known.clone();
        }
        self.known.insert(item, None);
        self.depth += 1;
        let found = self.first_fault(item);
        self.depth -= 1;
        // Of two functions that call each other, the second was looked at while the first was not
        // known yet, so "nothing found" holds for it only once the first has nothing either.
        if self.depth == 0 && found.is_some() {
            self.known.retain(|_, known| known.is_some());
        }
        self.known.insert(item, found.clone());
        found
    }

    /// [`fault`](Self::fault) of an item that is not known yet.
    fn first_fault(&mut self, item: Item<'db>) -> Option<Diagnostic> {
        let (db, file) = (self.db, item.file(self.db));
        let entry = outline(db, file).get(item.name(db))?;
        let tree = db.parse(file).tree();
        let is_note = |one: &&Diagnostic| one.severity() == Severity::Note;
        let declared = db.declaration(item).diagnostics.iter().find(is_note);
        let mut found = declared.cloned();
        if found.is_none() && entry.kind == Kind::Function {
            let in_body = |one: &&Diagnostic| is_note(one) && !is_in_default(tree, entry, one);
            let noted = db.body(item).diagnostics.iter().find(in_body).cloned();
            found = noted.or_else(|| {
                let read = caller_lines::read_as_values(db, item);
                read.into_iter().next()
            });
        }
        found.or_else(|| self.uses(item).into_iter().next().map(|(.., fault)| fault))
    }

    /// What `item` uses that holds a form no stage builds, in the order of the source: the
    /// constants and classes it names, the generic functions it calls or hands on, and the
    /// default values its calls leave out.
    fn uses(&mut self, item: Item<'db>) -> Vec<Use<'db>> {
        let (db, package, file) = (self.db, item.package(self.db), item.file(self.db));
        let Some(entry) = outline(db, file).get(item.name(db)) else {
            return Vec::new();
        };
        let tree = db.parse(file).tree();
        let resolution = db.resolve(package, file);
        let mut used: Vec<(Span, Item<'db>)> = Vec::new();
        let mut nodes = vec![entry.statement];
        while let Some(node) = nodes.pop() {
            // The methods of a class are used by their calls.
            let method =
                node != entry.statement && tree.kind(node) == SyntaxKind::FunctionDefinition;
            if !method {
                nodes.extend(tree.children(node));
            }
            if let Some(&Definition::Item(other, name)) = resolution.definition(node)
                && name != entry.name
            {
                used.push((tree.span(node), Item::new(db, package, other, name)));
            }
        }
        let mut found = Vec::new();
        if entry.kind == Kind::Function {
            for (node, call) in &db.body(item).calls {
                let place = tree.span(node.0);
                match call.callee {
                    Callee::Function(callee) | Callee::Method(callee) => {
                        used.push((place, callee));
                        if let Some(fault) = self.left_out(callee, &call.arguments) {
                            found.push((place, callee, fault));
                        }
                    }
                    Callee::Constructor(class) => {
                        if let Some(fault) = self.field_left_out(class, &call.arguments) {
                            found.push((place, class, fault));
                        }
                    }
                    _ => {}
                }
            }
        }
        for (place, one) in used {
            let closed = outline(db, one.file(db))
                .get(one.name(db))
                .is_none_or(|entry| entry.kind == Kind::Function && !is_open(db, one));
            if !closed && let Some(fault) = self.fault(one) {
                found.push((place, one, fault));
            }
        }
        found.sort_by_key(|(place, ..)| place.start());
        found
    }

    /// The form no stage builds in a default value of `callee` that a call with `arguments` leaves
    /// out.
    fn left_out(&self, callee: Item<'db>, arguments: &[Option<types::Key>]) -> Option<Diagnostic> {
        let db = self.db;
        let Declaration::Function(signature) = &db.declaration(callee).declaration else {
            return None;
        };
        let file = callee.file(db);
        let (tree, text) = (db.parse(file).tree(), file.source(db).text());
        let entry = outline(db, file).get(callee.name(db))?;
        let notes = db.body(callee).diagnostics.iter();
        let mut notes = notes.filter(|one| one.severity() == Severity::Note);
        notes
            .find(|note| {
                parameters(tree, entry.statement).any(|parameter| {
                    let name = tree.child(parameter, Role::Name);
                    let name = name.map(|name| tree.text(name, text));
                    let position = signature
                        .parameters
                        .iter()
                        .position(|one| Some(one.name.as_str()) == name);
                    let given = position.and_then(|position| arguments.get(position)?.as_ref());
                    given.is_none() && is_within(tree, tree.child(parameter, Role::Default), note)
                })
            })
            .cloned()
    }

    /// The form no stage builds in the default of a field of the generic struct `class` that its
    /// constructor, called with `arguments`, leaves out.
    fn field_left_out(
        &self,
        class: Item<'db>,
        arguments: &[Option<types::Key>],
    ) -> Option<Diagnostic> {
        let (db, file) = (self.db, class.file(self.db));
        let Declaration::Struct { fields, .. } = &db.declaration(class).declaration else {
            return None;
        };
        if !is_generic(db, file, Some(class.name(db))) {
            return None;
        }
        let (tree, text) = (db.parse(file).tree(), file.source(db).text());
        field_defaults::names(db, file)
            .into_iter()
            .find_map(|name| {
                let (of, _) = field_defaults::find(tree, name)?;
                let position =
                    (fields.iter()).position(|field| field.name == tree.text(name, text))?;
                if of != class.name(db) || arguments.get(position).is_some_and(Option::is_some) {
                    return None;
                }
                let body = db.body(Item::new(db, class.package(db), file, name));
                let mut notes = body.diagnostics.iter();
                notes.find(|one| one.severity() == Severity::Note).cloned()
            })
    }
}

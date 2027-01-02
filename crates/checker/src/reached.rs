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
use crate::shown::shown_by;
use crate::unknown_functions::callables;
use database::{Definition, File, LIBRARY_ROOT, Package};
use diagnostics::{Diagnostic, Severity};
use source::Span;
use std::collections::{HashMap, HashSet};
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Callee, Declaration, Item, Key, TypeDb, TypeKind};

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

/// Whether `file` is one of the standard library.
fn is_library(db: &dyn TypeDb, file: File) -> bool {
    file.source(db).name().starts_with(LIBRARY_ROOT)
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
/// its body: a form that no stage builds only where the build always reaches it. The library holds
/// none at all, which its own test checks, so what a program uses of it is not followed.
pub(crate) fn reported(
    db: &dyn TypeDb,
    package: Package,
    file: File,
    entry: &Entry,
) -> Vec<Diagnostic> {
    let item = Item::new(db, package, file, entry.name);
    let mut found = db.declaration(item).diagnostics.clone();
    let strict = is_library(db, file);
    if entry.kind != Kind::Function && !strict {
        found.retain(|one| one.severity() != Severity::Note);
        return found;
    }
    found.extend(db.body(item).diagnostics.iter().cloned());
    if strict {
        return found.iter().map(as_error).collect();
    }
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

    /// What `item` uses that holds a form no stage builds, in the order of the source.
    fn uses(&mut self, item: Item<'db>) -> Vec<Use<'db>> {
        let db = self.db;
        let mut found = Vec::new();
        for used in named(db, item) {
            let left_out = used.left_out.clone();
            if let Some(fault) = left_out.or_else(|| self.fault(used.item)) {
                found.push((used.place, used.item, fault));
            }
        }
        found
    }
}

/// Something that an item names or calls.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
struct Named<'db> {
    /// Where the item uses it.
    place: Span,
    /// What it is.
    item: Item<'db>,
    /// The form no stage builds in a default value of it that this call leaves out.
    left_out: Option<Diagnostic>,
}

/// What `item` uses that the build may not reach otherwise, in the order of the source: the
/// constants and classes it names, the generic functions it calls or hands on, and, with the form
/// no stage builds that it holds, each default value that its calls leave out. Cached, since every
/// file of a program uses the same functions of the library.
#[salsa::tracked(returns(ref))]
fn named<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> Vec<Named<'db>> {
    let (package, file) = (item.package(db), item.file(db));
    let Some(entry) = outline(db, file).get(item.name(db)) else {
        return Vec::new();
    };
    let tree = db.parse(file).tree();
    let resolution = db.resolve(package, file);
    let mut used = Vec::new();
    let mut add = |place, item, left_out| {
        used.push(Named {
            place,
            item,
            left_out,
        });
    };
    let mut nodes = vec![entry.statement];
    while let Some(node) = nodes.pop() {
        // The methods of a class are used by their calls.
        let method = node != entry.statement && tree.kind(node) == SyntaxKind::FunctionDefinition;
        if !method {
            nodes.extend(tree.children(node));
        }
        if tree.kind(node) == SyntaxKind::Interpolation
            && let Some(value) = tree.child(node, Role::Value)
            && let Some(method) = written_by(db, item, Key(value))
        {
            add(tree.span(value), method, None);
        }
        if let Some(&Definition::Item(other, name)) = resolution.definition(node)
            && name != entry.name
            && !is_library(db, other)
        {
            add(tree.span(node), Item::new(db, package, other, name), None);
        }
    }
    if entry.kind == Kind::Function {
        called(db, item, tree, &mut add);
    }
    // Only the first use of each is reported.
    used.sort_by_key(|one| (one.place.start(), one.left_out.is_none()));
    let mut seen = HashSet::new();
    used.retain(|one| {
        let left_out = one.left_out.is_some();
        (left_out || !is_settled(db, one.item)) && seen.insert((one.item, left_out))
    });
    used
}

/// Gives `add` what the calls and the `print`s of the function `item`, of a file
/// whose tree is `tree`, use, as [`named`] lists it.
fn called<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
    tree: &SyntaxTree,
    add: &mut impl FnMut(Span, Item<'db>, Option<Diagnostic>),
) {
    let body = db.body(item);
    let type_of = |key: &Key| body.expressions.get(key).map(|ty| ty.kind(db));
    for (node, call) in &body.calls {
        let place = tree.span(node.0);
        match &call.callee {
            Callee::Function(callee) | Callee::Method(callee) if !is_library_item(db, *callee) => {
                // The build leaves out the method of a union's member that the program never
                // makes, so a call through a union says nothing about any one of them.
                let receiver = call.arguments.first().and_then(Option::as_ref);
                let through_union = matches!(call.callee, Callee::Method(_))
                    && matches!(receiver.and_then(type_of), Some(TypeKind::Union(_)));
                if !through_union {
                    add(place, *callee, None);
                    if let Some(fault) = left_out(db, *callee, &call.arguments) {
                        add(place, *callee, Some(fault));
                    }
                }
            }
            Callee::Constructor(class) if !is_library_item(db, *class) => {
                if let Some(fault) = field_left_out(db, *class, &call.arguments) {
                    add(place, *class, Some(fault));
                }
            }
            Callee::Builtin(name) if matches!(name.as_str(), "print" | "str") => {
                for key in call.arguments.iter().flatten() {
                    if let Some(method) = written_by(db, item, *key) {
                        add(tree.span(key.0), method, None);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The method that writes the value of the expression `key` of the function `item`: the `__str__` of
/// a struct, or its `__repr__` without one (the `shown` module).
fn written_by<'db>(db: &'db dyn TypeDb, item: Item<'db>, key: Key) -> Option<Item<'db>> {
    match db.body(item).expressions.get(&key)?.kind(db) {
        TypeKind::Struct(nominal) => shown_by(db, item.package(db), nominal, false),
        _ => None,
    }
}

/// Whether `item` is the library's.
fn is_library_item<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> bool {
    is_library(db, item.file(db))
}

/// Whether `item` need not be followed: a function that is not built for its calls, whose own forms
/// are reported in it, or one of the library, which has none.
fn is_settled<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> bool {
    if is_library(db, item.file(db)) {
        return true;
    }
    outline(db, item.file(db))
        .get(item.name(db))
        .is_none_or(|entry| entry.kind == Kind::Function && !is_open(db, item))
}

/// The form no stage builds in a default value of `callee` that a call with `arguments` leaves
/// out.
fn left_out<'db>(
    db: &'db dyn TypeDb,
    callee: Item<'db>,
    arguments: &[Option<Key>],
) -> Option<Diagnostic> {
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
fn field_left_out<'db>(
    db: &'db dyn TypeDb,
    class: Item<'db>,
    arguments: &[Option<Key>],
) -> Option<Diagnostic> {
    let file = class.file(db);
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
            let position = (fields.iter()).position(|field| field.name == tree.text(name, text))?;
            if of != class.name(db) || arguments.get(position).is_some_and(Option::is_some) {
                return None;
            }
            let body = db.body(Item::new(db, class.package(db), file, name));
            let mut notes = body.diagnostics.iter();
            notes.find(|one| one.severity() == Severity::Note).cloned()
        })
}

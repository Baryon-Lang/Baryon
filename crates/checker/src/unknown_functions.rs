//! Names and tuples whose function is not known when compiling (row 1.9.2288).
//!
//! A `Callable` parameter stands for the one function a call passes, and the body is compiled once
//! for each (decision 0026). A local given one parameter and then another, `h = f` and `h = g`,
//! holds one function only where the call passes the same for both, and so does a tuple that holds
//! one of two parameters with the same signature. Whether it does depends on the call, so this
//! follows the calls of a file with the functions they pass, as the `instances` module does with
//! types, and reports the call:
//!
//! ```text
//! error: `pick` cannot take `sin` as its `f` and `cos` as its `g`: `h` may hold two
//! different functions
//! ```

use crate::body::relations;
use crate::outline::{Kind, outline};
use crate::reached;
use database::{Definition, File, Package, Resolution};
use diagnostics::Diagnostic;
use source::Span;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Callee, Declaration, Item, Type, TypeDb, TypeKind, TypedBody};

/// How many calls deep the functions passed on are followed.
const DEEPEST: usize = 32;

/// The functions a call passes to the `Callable` parameters of what it calls, each by the name of
/// its parameter in the callee's tree; no entry for one that is not known here.
type Received<'db> = BTreeMap<NodeId, Type<'db>>;

/// The errors of the calls in `file`, a file of `package`, that pass two functions where the called
/// function needs one.
///
/// Cost: one look at each call of a function with `Callable` parameters, and one at the body of
/// that function for each new choice of functions.
pub(crate) fn check(db: &dyn TypeDb, package: Package, file: File) -> Vec<Diagnostic> {
    let mut followed = Followed {
        db,
        known: HashMap::new(),
    };
    let mut found = Vec::new();
    for entry in outline(db, file).entries() {
        if entry.kind != Kind::Function {
            continue;
        }
        let item = Item::new(db, package, file, entry.name);
        // A generic function, one with `Callable` parameters included, is judged where it is called.
        if reached::is_open(db, item) {
            continue;
        }
        let Some(reader) = Reader::new(db, item, Received::new()) else {
            continue;
        };
        for (span, callee, received) in reader.calls() {
            if let Some(fault) = followed.fault(callee, &received, 0) {
                found.push(fault.at(db, span, callee, &received));
            }
        }
    }
    found
}

/// The `Callable` parameters of `item`, by position: the name of each and its type. Empty for
/// anything but a function.
pub(crate) fn callables<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
) -> BTreeMap<usize, (NodeId, Type<'db>)> {
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return BTreeMap::new();
    };
    let held = |ty: Type<'db>| matches!(ty.kind(db), TypeKind::Callable { .. });
    if !signature.parameters.iter().any(|one| held(one.ty)) {
        return BTreeMap::new();
    }
    let file = item.file(db);
    let (tree, text) = (db.parse(file).tree(), file.source(db).text());
    let names: BTreeMap<&str, NodeId> = outline(db, file)
        .get(item.name(db))
        .and_then(|entry| tree.child(entry.statement, Role::Parameters))
        .into_iter()
        .flat_map(|parameters| tree.children(parameters))
        .filter_map(|parameter| tree.child(parameter, Role::Name))
        .map(|name| (tree.text(name, text), name))
        .collect();
    let parameters = signature.parameters.iter().enumerate();
    parameters
        .filter(|(_, parameter)| held(parameter.ty))
        .filter_map(|(position, parameter)| {
            let name = *names.get(parameter.name.as_str())?;
            Some((position, (name, parameter.ty)))
        })
        .collect()
}

/// Why a body cannot be compiled for the functions a call passes.
#[derive(Clone)]
struct Fault {
    /// What holds more than one function.
    message: String,
    /// Where that is.
    place: Span,
}

impl Fault {
    /// The error at `span`, a call of `callee` that passes `received`.
    fn at<'db>(
        &self,
        db: &'db dyn TypeDb,
        span: Span,
        callee: Item<'db>,
        received: &Received<'db>,
    ) -> Diagnostic {
        let file = callee.file(db);
        let (tree, text) = (db.parse(file).tree(), file.source(db).text());
        let given = received
            .iter()
            .map(|(&name, &ty)| format!("{} as its `{}`", named(db, ty), tree.text(name, text)))
            .collect::<Vec<_>>()
            .join(" and ");
        // A call of a class is a call of its `__init__`.
        let name = match tree.text(callee.name(db), text) {
            "__init__" => outline(db, file)
                .get(callee.name(db))
                .and_then(|entry| entry.class)
                .map_or("__init__", |class| tree.text(class, text)),
            name => name,
        };
        let message = format!("`{name}` cannot take {given}: {}", self.message);
        Diagnostic::error(message)
            .with_primary(span, "called here")
            .with_secondary(self.place, "not one function")
            .with_note(
                "which function a value holds must be known when compiling (decision 0026); call \
                 each by its own name, `f(x) if condition else g(x)`",
            )
    }
}

/// The function of type `ty` in a message: its name, or that it is a `lambda`.
fn named(db: &dyn TypeDb, ty: Type<'_>) -> String {
    let TypeKind::Function { item, .. } = ty.kind(db) else {
        return "a function".to_owned();
    };
    let file = item.file(db);
    let (tree, text) = (db.parse(file).tree(), file.source(db).text());
    match tree.kind(item.name(db)) {
        SyntaxKind::Name => format!("`{}`", tree.text(item.name(db), text)),
        _ => "a `lambda`".to_owned(),
    }
}

/// Follows calls with the functions they pass, each choice once.
struct Followed<'db> {
    /// The database.
    db: &'db dyn TypeDb,
    /// What was found for each function and the functions it receives; `None` too for one still
    /// being looked at, whose own calls of itself add nothing.
    known: HashMap<(Item<'db>, Received<'db>), Option<Fault>>,
}

impl<'db> Followed<'db> {
    /// What stops `item` from being compiled for `received`, in its own body or in that of a
    /// function it passes them on to.
    fn fault(&mut self, item: Item<'db>, received: &Received<'db>, depth: usize) -> Option<Fault> {
        let key = (item, received.clone());
        if let Some(known) = self.known.get(&key) {
            return known.clone();
        }
        if depth > DEEPEST {
            return None;
        }
        self.known.insert(key.clone(), None);
        let reader = Reader::new(self.db, item, received.clone())?;
        let found = reader.fault().or_else(|| {
            reader
                .calls()
                .into_iter()
                .find_map(|(_, callee, given)| self.fault(callee, &given, depth + 1))
        });
        self.known.insert(key, found.clone());
        found
    }
}

/// The body of one function read for the functions its `Callable` parameters received.
struct Reader<'db> {
    /// The database.
    db: &'db dyn TypeDb,
    /// The file the function is in, and its tree.
    file: (File, &'db SyntaxTree),
    /// What each name refers to.
    resolution: &'db Resolution,
    /// The checked body, with the `Callable` parameters left open.
    typed: &'db TypedBody<'db>,
    /// The function's own `Callable` parameters, each with its type.
    parameters: BTreeMap<NodeId, Type<'db>>,
    /// The function each of them holds.
    received: Received<'db>,
    /// The nodes of the function.
    nodes: Vec<NodeId>,
    /// The values given to each local variable of a `Callable` type, by its binding, with the
    /// target of each.
    given: BTreeMap<NodeId, Vec<(NodeId, NodeId)>>,
}

impl<'db> Reader<'db> {
    /// The body of `item` with `received`. `None` for anything but a function.
    fn new(db: &'db dyn TypeDb, item: Item<'db>, received: Received<'db>) -> Option<Self> {
        let file = item.file(db);
        let tree = db.parse(file).tree();
        let statement = outline(db, file).get(item.name(db))?.statement;
        let mut nodes = vec![statement];
        let mut next = 0;
        while let Some(&node) = nodes.get(next) {
            nodes.extend(tree.children(node));
            next += 1;
        }
        let mut reader = Self {
            db,
            file: (file, tree),
            resolution: db.resolve(item.package(db), file),
            typed: db.body(item),
            parameters: callables(db, item).into_values().collect(),
            received,
            nodes,
            given: BTreeMap::new(),
        };
        if reader.received.is_empty() {
            return Some(reader);
        }
        for &node in &reader.nodes {
            let Some(value) = assigned(tree, node) else {
                continue;
            };
            for target in tree.children_with(node, Role::Target) {
                if let Some(binding) = reader.local(target) {
                    reader
                        .given
                        .entry(binding)
                        .or_default()
                        .push((target, value));
                }
            }
        }
        Some(reader)
    }

    /// The binding of the `Name` node `name` when it is a local variable.
    fn local(&self, name: NodeId) -> Option<NodeId> {
        match self.resolution.definition(name)? {
            Definition::Local(binding) => Some(*binding),
            _ => None,
        }
    }

    /// The functions that `node` may be, as far as they are known; `seen` holds the locals being
    /// followed.
    fn held(&self, node: NodeId, seen: &mut BTreeSet<NodeId>) -> HashSet<Type<'db>> {
        let Some(ty) = self.typed.expression(node) else {
            return HashSet::new();
        };
        match ty.kind(self.db) {
            // Two functions at types still open may turn out to be one.
            TypeKind::Function { .. } if relations::is_open(self.db, ty) => return HashSet::new(),
            TypeKind::Function { .. } => return [ty].into(),
            TypeKind::Callable { .. } => {}
            _ => return HashSet::new(),
        }
        if self.file.1.kind(node) != SyntaxKind::Name {
            // Read out of a tuple, which holds one function for each signature.
            return self.sharing(ty);
        }
        let Some(binding) = self.local(node) else {
            return HashSet::new();
        };
        if let Some(&function) = self.received.get(&binding) {
            return [function].into();
        }
        if !seen.insert(binding) {
            return HashSet::new();
        }
        let given = self.given.get(&binding).into_iter().flatten();
        given
            .flat_map(|&(_, value)| self.held(value, seen))
            .collect()
    }

    /// The one function that `node` is, when it is known.
    fn only(&self, node: NodeId) -> Option<Type<'db>> {
        let held = self.held(node, &mut BTreeSet::new());
        let mut held = held.into_iter();
        held.next().filter(|_| held.next().is_none())
    }

    /// The functions received by the parameters of the type `callable`.
    fn sharing(&self, callable: Type<'db>) -> HashSet<Type<'db>> {
        self.parameters
            .iter()
            .filter(|(_, ty)| **ty == callable)
            .filter_map(|(name, _)| self.received.get(name).copied())
            .collect()
    }

    /// The first local that may hold two functions and is used, or the first tuple or list that
    /// holds a parameter which shares its signature with one that received another function. A
    /// local that is only copied asks for nothing.
    fn fault(&self) -> Option<Fault> {
        let (file, tree) = self.file;
        let text = file.source(self.db).text();
        if self.received.len() + self.given.len() < 2 {
            return None;
        }
        let copied: BTreeSet<NodeId> = self
            .given
            .values()
            .flatten()
            .flat_map(|&(target, value)| [target, value])
            .collect();
        self.nodes.iter().find_map(|&node| {
            let display = matches!(tree.kind(node), SyntaxKind::Tuple | SyntaxKind::List);
            if display && let Some(item) = self.shared_item(node) {
                let held = match tree.kind(node) {
                    SyntaxKind::List => "list",
                    _ => "tuple",
                };
                let message = format!(
                    "a {held} cannot hold `{}` while another parameter of its signature holds \
                     another function",
                    tree.text(item, text)
                );
                return Some(Fault {
                    message,
                    place: tree.span(item),
                });
            }
            if tree.kind(node) != SyntaxKind::Name || copied.contains(&node) {
                return None;
            }
            let binding = self.local(node)?;
            let given = self.given.get(&binding)?;
            if self.held(node, &mut BTreeSet::new()).len() < 2 {
                return None;
            }
            let &(last, _) = given.last()?;
            Some(Fault {
                message: format!(
                    "`{}` may hold two different functions",
                    tree.text(node, text)
                ),
                place: tree.span(last),
            })
        })
    }

    /// The first item of the tuple or list `display` that is a `Callable` whose signature two
    /// parameters with different functions have.
    fn shared_item(&self, display: NodeId) -> Option<NodeId> {
        let tree = self.file.1;
        tree.children_with(display, Role::Item).find(|&item| {
            self.typed.expression(item).is_some_and(|ty| {
                matches!(ty.kind(self.db), TypeKind::Callable { .. }) && self.sharing(ty).len() > 1
            })
        })
    }

    /// The calls in the body of functions with `Callable` parameters: where each is, what it
    /// calls, and the functions it passes.
    fn calls(&self) -> Vec<(Span, Item<'db>, Received<'db>)> {
        let tree = self.file.1;
        let mut found = Vec::new();
        for (node, call) in &self.typed.calls {
            let callee = match call.callee {
                Callee::Function(item) | Callee::Method(item) => item,
                // A received function that takes functions itself (decision 0095).
                Callee::Value => {
                    let function = tree.child(node.0, Role::Function);
                    let one = function.and_then(|function| self.only(function));
                    match one.map(|ty| ty.kind(self.db)) {
                        Some(TypeKind::Function { item, captures, .. }) if captures.is_empty() => {
                            *item
                        }
                        _ => continue,
                    }
                }
                _ => continue,
            };
            let mut received = Received::new();
            for (position, (name, _)) in callables(self.db, callee) {
                let passed = match call.arguments.get(position) {
                    Some(Some(argument)) => self.only(argument.0),
                    _ => default(self.db, callee, name),
                };
                if let Some(one) = passed {
                    received.insert(name, one);
                }
            }
            if !received.is_empty() || reached::is_open(self.db, callee) {
                found.push((tree.span(node.0), callee, received));
            }
        }
        found
    }
}

/// The value the statement `node` gives to its targets, when it is an assignment.
fn assigned(tree: &SyntaxTree, node: NodeId) -> Option<NodeId> {
    match tree.kind(node) {
        SyntaxKind::Assign | SyntaxKind::AnnotatedAssign => tree.child(node, Role::Value),
        _ => None,
    }
}

/// The function that the parameter `name` of `callee` defaults to.
fn default<'db>(db: &'db dyn TypeDb, callee: Item<'db>, name: NodeId) -> Option<Type<'db>> {
    let tree = db.parse(callee.file(db)).tree();
    let entry = outline(db, callee.file(db)).get(callee.name(db))?;
    let parameters = tree.child(entry.statement, Role::Parameters)?;
    let parameter = tree
        .children(parameters)
        .find(|&parameter| tree.child(parameter, Role::Name) == Some(name))?;
    let ty = db
        .body(callee)
        .expression(tree.child(parameter, Role::Default)?)?;
    matches!(ty.kind(db), TypeKind::Function { .. }).then_some(ty)
}

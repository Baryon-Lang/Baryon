//! Generic structs that hold ever larger instances of themselves.
//!
//! `class Node[T](Struct)` with a field `next: Node[list[T]] | None` has no last instance:
//! `Node[i64]` holds a `Node[list[i64]]`, which holds a `Node[list[list[i64]]]`, and so on, so any
//! walk over the types it holds would never end. [`growth`] finds such a class from the
//! declarations alone, without following instances, so it always ends (roadmap 1.9.888, 1.9.1208,
//! 1.9.1346 and 1.9.1349).
//!
//! # How it works
//!
//! Each type parameter of each class is a node of a graph. When a class with the parameter `T`
//! holds a `Box[A]`, and `T` occurs in the argument `A`, an edge goes from `T` to `Box`'s
//! parameter: a plain one when `A` is `T`, and a growing one when `A` is larger, as `list[T]` is.
//! Following an edge is one step from an instance to one it holds. A cycle of plain edges comes
//! back to arguments of the same size, so there are finitely many instances; a cycle with a
//! growing edge makes the argument larger each time round, without end. .NET and Java refuse
//! generic classes by the same rule, which is exact: the instances are infinitely many if and only
//! if a class held has such a cycle.

use crate::TypeDb;
use crate::outline::{Kind, outline};
use database::{File, Package};
use std::collections::{BTreeSet, HashMap};
use syntax::NodeId;
use types::{Declaration, Item, Nominal, Type, TypeKind};

/// What [`growth`] finds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Growth {
    /// The class holds finitely many types.
    None,
    /// The class holds ever larger instances of itself, from its field at this position on.
    Field(usize),
    /// A class it holds does, which is reported at that class's own declaration.
    Held,
}

/// One class of the graph.
struct Class<'db> {
    /// The file that declares it.
    file: File,
    /// The `Name` nodes of its type parameters, in order.
    parameters: Vec<NodeId>,
    /// Its fields' types, in order, written with those parameters.
    fields: Vec<Type<'db>>,
}

/// A type parameter in the graph: the position of its class, then its own position there.
type Parameter = (usize, usize);

/// One struct that a class holds.
struct Instance<'db> {
    /// The position of the field that holds it.
    field: usize,
    /// The position of its class in the graph.
    class: usize,
    /// Its type arguments, written with the holder's parameters.
    arguments: Vec<Type<'db>>,
}

/// One step from a type parameter to one it becomes the argument of, or part of it.
struct Edge {
    /// The parameter of the class that holds the other.
    from: Parameter,
    /// The parameter of the class held.
    to: Parameter,
    /// Whether the argument is larger than the parameter alone.
    grows: bool,
    /// The position of the field that holds the class.
    field: usize,
}

/// Whether the class `nominal` names, or one it holds through any number of fields, elements,
/// keys, values, members and optionals, holds ever larger instances of itself.
///
/// Cost: one visit of each class the fields name, directly or through other classes, and, among
/// the generic ones, one walk of the graph per type parameter. A class that reaches no generic
/// one costs the visits alone.
pub(crate) fn growth<'db>(db: &'db dyn TypeDb, package: Package, nominal: &Nominal<'db>) -> Growth {
    let (classes, positions) = classes(db, package, nominal);
    if classes.iter().all(|class| class.parameters.is_empty()) {
        return Growth::None;
    }
    let held = held(db, &classes, &positions);
    let edges = edges(db, &classes, &held);
    let endless = |edge: &Edge| edge.grows && reaches(&edges, edge.to, edge.from);
    if !edges.iter().any(endless) {
        return Growth::None;
    }
    // The class itself is at position 0. A field is on an endless cycle when its edge leads to a
    // growing one that leads back.
    let own = edges.iter().filter(|edge| edge.from.0 == 0);
    let field = own.map(|edge| (edge.field, edge)).find(|(_, edge)| {
        edges.iter().any(|other| {
            endless(other)
                && (std::ptr::eq(*edge, other)
                    || reaches(&edges, edge.to, other.from) && reaches(&edges, other.to, edge.from))
        })
    });
    if let Some((field, _)) = field {
        return Growth::Field(field);
    }
    let mut reached = BTreeSet::from([0]);
    let mut pending = vec![0];
    while let Some(class) = pending.pop() {
        for instance in &held[class] {
            if reached.insert(instance.class) {
                pending.push(instance.class);
            }
        }
    }
    if edges
        .iter()
        .any(|edge| reached.contains(&edge.from.0) && endless(edge))
    {
        Growth::Held
    } else {
        Growth::None
    }
}

/// Every class named anywhere in the fields of `nominal`'s class or of another of these, that
/// class first, and the position of each by its file and its `Name` node.
fn classes<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
) -> (Vec<Class<'db>>, HashMap<(File, NodeId), usize>) {
    let mut positions = HashMap::from([((nominal.file, nominal.name), 0)]);
    let mut names = vec![(nominal.file, nominal.name)];
    let mut classes: Vec<Class<'db>> = Vec::new();
    while let Some(&(file, name)) = names.get(classes.len()) {
        let item = Item::new(db, package, file, name);
        let fields: Vec<Type<'db>> = match &db.declaration(item).declaration {
            Declaration::Struct { fields, .. } => fields.iter().map(|field| field.ty).collect(),
            _ => Vec::new(),
        };
        let mut pending = fields.clone();
        while let Some(ty) = pending.pop() {
            if let TypeKind::Struct(inner) = ty.kind(db) {
                let key = (inner.file, inner.name);
                positions.entry(key).or_insert_with(|| {
                    names.push(key);
                    names.len() - 1
                });
                pending.extend(&inner.arguments);
            } else {
                pending.extend(parts(db, ty));
            }
        }
        let parameters = match outline(db, file).get(name).map(|entry| &entry.kind) {
            Some(Kind::Class(class)) => class.type_parameters.clone(),
            _ => Vec::new(),
        };
        classes.push(Class {
            file,
            parameters,
            fields,
        });
    }
    (classes, positions)
}

/// The structs each class holds. An argument's own structs count only where the class it is
/// given to holds a value of that parameter: `Tag[Node[list[T]]]` holds no `Node` when `Tag` never
/// uses its parameter. Which parameters are held depends on what the classes held hold, so this
/// repeats until nothing changes.
fn held<'db>(
    db: &'db dyn TypeDb,
    classes: &[Class<'db>],
    positions: &HashMap<(File, NodeId), usize>,
) -> Vec<Vec<Instance<'db>>> {
    let mut kept: BTreeSet<Parameter> = BTreeSet::new();
    loop {
        let before = kept.len();
        let mut held = Vec::with_capacity(classes.len());
        for (position, class) in classes.iter().enumerate() {
            let mut instances = Vec::new();
            for (field, &ty) in class.fields.iter().enumerate() {
                let mut pending = vec![ty];
                while let Some(ty) = pending.pop() {
                    match ty.kind(db) {
                        TypeKind::Parameter { file, name } if *file == class.file => {
                            let index = class.parameters.iter().position(|other| other == name);
                            kept.extend(index.map(|index| (position, index)));
                        }
                        TypeKind::Struct(inner) => {
                            let Some(&other) = positions.get(&(inner.file, inner.name)) else {
                                continue;
                            };
                            let arguments = inner.arguments.iter().enumerate();
                            pending.extend(
                                arguments
                                    .filter(|&(index, _)| kept.contains(&(other, index)))
                                    .map(|(_, &argument)| argument),
                            );
                            instances.push(Instance {
                                field,
                                class: other,
                                arguments: inner.arguments.clone(),
                            });
                        }
                        _ => pending.extend(parts(db, ty)),
                    }
                }
            }
            held.push(instances);
        }
        if kept.len() == before {
            return held;
        }
    }
}

/// The graph's edges, those of the first class first, by field.
fn edges<'db>(
    db: &'db dyn TypeDb,
    classes: &[Class<'db>],
    held: &[Vec<Instance<'db>>],
) -> Vec<Edge> {
    let mut edges = Vec::new();
    for (position, (class, instances)) in classes.iter().zip(held).enumerate() {
        for instance in instances {
            for (to, &argument) in instance.arguments.iter().enumerate() {
                for (from, &name) in class.parameters.iter().enumerate() {
                    let is_parameter = |ty: Type<'db>| {
                        matches!(ty.kind(db), TypeKind::Parameter { file, name: other }
                            if (*file, *other) == (class.file, name))
                    };
                    if crate::body::relations::contains(db, argument, &is_parameter) {
                        edges.push(Edge {
                            from: (position, from),
                            to: (instance.class, to),
                            grows: !is_parameter(argument),
                            field: instance.field,
                        });
                    }
                }
            }
        }
    }
    edges
}

/// Whether `edges` lead from `from` to `to`, in any number of steps, none included.
fn reaches(edges: &[Edge], from: Parameter, to: Parameter) -> bool {
    let mut seen = BTreeSet::from([from]);
    let mut pending = vec![from];
    while let Some(parameter) = pending.pop() {
        if parameter == to {
            return true;
        }
        for edge in edges.iter().filter(|edge| edge.from == parameter) {
            if seen.insert(edge.to) {
                pending.push(edge.to);
            }
        }
    }
    false
}

/// The types a value of the built-in type `ty` holds one step down: elements, keys, values,
/// members and an optional's value. A struct has none here, since its fields need its class.
fn parts<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> Vec<Type<'db>> {
    match ty.kind(db) {
        TypeKind::Tuple(items) | TypeKind::Union(items) => items.clone(),
        TypeKind::List(element)
        | TypeKind::Optional(element)
        | TypeKind::OptionalArray(element)
        | TypeKind::Array { element, .. }
        | TypeKind::DeviceArray { element, .. }
        | TypeKind::Fixed { element, .. } => vec![*element],
        TypeKind::Dict { key, value } => vec![*key, *value],
        _ => Vec::new(),
    }
}

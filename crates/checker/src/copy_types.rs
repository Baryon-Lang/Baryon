//! Which structs are copy types, and for which type arguments (decision 0090).
//!
//! A struct declared `Copy` is copied by its bits, so each of its fields must be a copy type
//! (card 100). A generic struct declared `Copy` is a copy type for exactly those type arguments
//! that make every field a copy type (card 177): `SkyCoord[f64]` copies, as one position in
//! `AstroPy` does, and `SkyCoord[Array[f64, 1]]` moves, so an array is never copied by accident.
//!
//! The rule is read from the syntax of the class, as [the outline](crate::outline) reads it, so
//! a struct's copy rule never waits on a declaration and structs that name each other are not a
//! cycle: a type parameter that a field's annotation names, other than inside a `Callable[...]`,
//! must be given a copy type for the struct to copy. A parameter that no field names, or that
//! only a function type names, does not matter, as a function value copies whatever it takes.

use crate::outline::Class;
use database::File;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Float, Primitive, Type, TypeDb, TypeKind};

/// Whether a field of type `ty` may be part of a `Copy` struct, and whether `ty` meets a `Copy`
/// bound: a copy type, or a tuple or a `T | None` of copy types, which are copied by their bits
/// as safely (the reference's "Copy types", issue #930).
pub(crate) fn field_copies<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    match ty.kind(db) {
        TypeKind::Tuple(items) => items.iter().all(|&item| field_copies(db, item)),
        // A quantity is its number, so a scalar quantity copies as the number does (roadmap
        // 1.9.452).
        &TypeKind::Optional(value) | &TypeKind::Quantity { value, .. } => field_copies(db, value),
        // A unit takes no room in the compiled program (decision 0124).
        TypeKind::None | TypeKind::Unit(_) => true,
        _ => crate::forms::is_copy(db, ty),
    }
}

/// Whether the struct `class`, declared `Copy`, copies with these type `arguments`: each
/// argument whose parameter a field names is a copy type, as [`field_copies`] reads one.
pub(crate) fn copies_with<'db>(
    db: &'db dyn TypeDb,
    class: &Class,
    arguments: &[Type<'db>],
) -> bool {
    arguments
        .iter()
        .zip(&class.copy_parameters)
        .all(|(&argument, &named)| !named || field_copies(db, argument))
}

/// Whether a field of type `ty`, in a class of `file` with the type `parameters`, is a copy
/// type once each parameter is given a copy type: the test a field of a generic `Copy` struct
/// passes when some type arguments make it a copy type. `f64` stands for every copy type, as
/// whether a field copies depends only on whether its parameters do.
pub(crate) fn copies_for_some<'db>(
    db: &'db dyn TypeDb,
    ty: Type<'db>,
    file: File,
    parameters: &[NodeId],
) -> bool {
    let number = Type::new(db, TypeKind::Primitive(Primitive::Float(Float::F64)));
    let numbers = vec![number; parameters.len()];
    let fixed = crate::body::relations::substitute(db, ty, file, parameters, &numbers);
    field_copies(db, fixed)
}

/// For each of the class `statement`'s type `parameters`, whether a field's annotation names
/// it outside a `Callable[...]`, so that its type argument decides whether the struct copies.
pub(crate) fn copy_parameters(
    tree: &SyntaxTree,
    text: &str,
    statement: NodeId,
    parameters: &[NodeId],
) -> Vec<bool> {
    let names: Vec<&str> = parameters
        .iter()
        .map(|&parameter| tree.text(parameter, text))
        .collect();
    let mut found = vec![false; parameters.len()];
    for field in tree.children_with(statement, Role::Body) {
        if tree.kind(field) == SyntaxKind::AnnotatedAssign
            && let Some(annotation) = tree.child(field, Role::Annotation)
        {
            mark(tree, text, annotation, &names, &mut found);
        }
    }
    found
}

/// Marks in `found` each of `names` that `node` or a node inside it names, skipping what a
/// `Callable[...]` holds.
fn mark(tree: &SyntaxTree, text: &str, node: NodeId, names: &[&str], found: &mut [bool]) {
    match tree.kind(node) {
        SyntaxKind::Name => {
            let written = tree.text(node, text);
            for (index, name) in names.iter().enumerate() {
                if *name == written {
                    found[index] = true;
                }
            }
        }
        SyntaxKind::Subscript
            if tree
                .child(node, Role::Value)
                .is_some_and(|value| tree.text(value, text) == "Callable") => {}
        _ => {
            for child in tree.children(node) {
                mark(tree, text, child, names, found);
            }
        }
    }
}

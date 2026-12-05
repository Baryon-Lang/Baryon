//! `@elementwise` (decision 0073): a standard-library function of numbers that the compiler
//! also applies to arrays, element by element, as the `math` functions are applied.
//!
//! `@elementwise` before a `def` in a standard-library file marks the function. A call with an
//! array argument then checks each argument's element against its parameter and gives an array
//! of the shape the array arguments broadcast to, whose element is what the function returns
//! (the body's `calls` module), and lowering makes the call a node of the whole-array
//! expression it stands in.
//!
//! This module finds the mark and reports where it does not fit:
//!
//! - in a program's own files, since overloads and marks like this one are the library's
//!   (decision 0067);
//! - on a method, or a generic function, which are not built yet;
//! - on a function that does not take only numbers, each borrowed, the default mode, with no
//!   default value, and return a number or a `bool`, so each element is one call of numbers;
//! - on a function whose signature has `Raises`, since one failing element would leave an
//!   array half computed.

use crate::outline::{Kind, outline};
use database::{Db, File, LIBRARY_ROOT, Package};
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Item, Mode, Primitive, Type, TypeDb, TypeKind};

/// Whether the function whose `Name` node is `name`, in `file`, is decorated `@elementwise`.
/// Only a standard-library function can be: one in a program's own file is reported by
/// [`check`] and treated as unmarked.
///
/// Cost: a search of the file's outline, which holds tens of definitions.
pub(crate) fn is_elementwise(db: &dyn Db, file: File, name: NodeId) -> bool {
    file.source(db).name().starts_with(LIBRARY_ROOT)
        && outline(db, file).get(name).is_some_and(|entry| {
            entry.kind == Kind::Function
                && marked(
                    db.parse(file).tree(),
                    file.source(db).text(),
                    entry.statement,
                )
                .is_some()
        })
}

/// The `@elementwise` decorator of the definition `statement`, if it has one.
fn marked(tree: &SyntaxTree, text: &str, statement: NodeId) -> Option<NodeId> {
    tree.children_with(statement, Role::Decorator)
        .find(|&decorator| {
            tree.child(decorator, Role::Value).is_some_and(|value| {
                tree.kind(value) == SyntaxKind::Name && tree.text(value, text) == "elementwise"
            })
        })
}

/// An error for each `@elementwise` in `file`, a file of `package`, that does not fit, at the
/// decorator, in source order.
pub(crate) fn check(db: &dyn TypeDb, package: Package, file: File) -> Vec<Diagnostic> {
    let tree = db.parse(file).tree();
    let text = file.source(db).text();
    let library = file.source(db).name().starts_with(LIBRARY_ROOT);
    let mut diagnostics = Vec::new();
    for entry in outline(db, file).entries() {
        if entry.kind != Kind::Function {
            continue;
        }
        let Some(decorator) = marked(tree, text, entry.statement) else {
            continue;
        };
        let span = tree.span(decorator);
        let problem = if library {
            let item = Item::new(db, package, file, entry.name);
            problem(db, item, entry.class.is_some())
        } else {
            Some((
                "`@elementwise` is for the standard library",
                "a function of a program's own",
                "apply a function to each element with a loop, or call a `math` function, \
                 which takes arrays",
            ))
        };
        if let Some((message, label, note)) = problem {
            diagnostics.push(
                Diagnostic::error(message)
                    .with_primary(span, label)
                    .with_note(note),
            );
        }
    }
    diagnostics
}

/// What keeps the library function `item`, a method when `method` is set, from being
/// `@elementwise`: the message, the label and the note; `None` when it fits.
fn problem(
    db: &dyn TypeDb,
    item: Item<'_>,
    method: bool,
) -> Option<(&'static str, &'static str, &'static str)> {
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return None;
    };
    if method || !signature.type_parameters.is_empty() {
        return Some((
            "an `@elementwise` method or generic function is not built yet",
            "a method or a generic function",
            "mark a function of concrete number types at the top level of the module",
        ));
    }
    if matches!(signature.returns.kind(db), TypeKind::Fallible { .. }) {
        return Some((
            "an `@elementwise` function cannot have `Raises`",
            "its signature has `Raises`",
            "one failing element would leave the array half computed; return NaN or another \
             value instead, as NumPy's functions do",
        ));
    }
    let numbers = signature.parameters.iter().all(|parameter| {
        parameter.mode == Mode::Borrow && !parameter.default && is_number(db, parameter.ty)
    });
    let returns = is_number(db, signature.returns)
        || matches!(
            signature.returns.kind(db),
            TypeKind::Primitive(Primitive::Bool)
        );
    (!numbers || !returns || signature.parameters.is_empty()).then_some((
        "an `@elementwise` function takes numbers and returns a number or a `bool`",
        "not a function of numbers",
        "each parameter is an integer, float or complex number with no mode and no default",
    ))
}

/// Whether `ty` is an integer, float or complex number.
fn is_number(db: &dyn Db, ty: Type<'_>) -> bool {
    matches!(
        ty.kind(db),
        TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_) | Primitive::Complex(_))
    )
}

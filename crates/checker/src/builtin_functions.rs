//! `@builtin` (decision 0072): a standard-library function the runtime implements, declared by
//! its signature, with `...` for a body.
//!
//! A call of one is an ordinary call: its arguments, defaults and keywords are checked against
//! the signature, and it compiles to a call of the runtime's function `baryon_rt_`, the module's
//! name, `_` and the function's name, so `open` in `<std>/window.byn` is `baryon_rt_window_open`.
//!
//! This module finds the mark and reports where it does not fit:
//!
//! - in a program's own files, which cannot name a function of the runtime (decision 0012);
//! - on a method, a generic function, an overload, or one whose signature has `Raises`, for which
//!   no way to call the runtime is defined: a wrapper in Baryon raises from the number it returns;
//! - on a parameter or result the runtime cannot take. Compiled code and Rust agree on how an
//!   `int`, a `u64` and an `f64` travel, and a `str` or an `Array` travels as a pointer to its
//!   header;
//! - on a body other than `...`, after a docstring if it has one.

use crate::outline::{Entry, Kind, outline};
use database::{Db, File, LIBRARY_ROOT, Package};
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Float, Integer, Item, Mode, Primitive, Type, TypeDb, TypeKind};

/// Whether the function whose `Name` node is `name`, in `file`, is implemented by the runtime: a
/// function of a standard-library file decorated `@builtin`. One in a program's own file is
/// reported by the check and treated as unmarked.
///
/// Cost: a search of the file's outline, which holds tens of definitions.
#[must_use]
pub fn is_builtin(db: &dyn Db, file: File, name: NodeId) -> bool {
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

/// The `@builtin` decorator of the definition `statement`, if it has one.
fn marked(tree: &SyntaxTree, text: &str, statement: NodeId) -> Option<NodeId> {
    tree.children_with(statement, Role::Decorator)
        .find(|&decorator| {
            tree.child(decorator, Role::Value).is_some_and(|value| {
                tree.kind(value) == SyntaxKind::Name && tree.text(value, text) == "builtin"
            })
        })
}

/// An error for each `@builtin` in `file`, a file of `package`, that does not fit, at the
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
        let problem = if library {
            problem(db, tree, Item::new(db, package, file, entry.name), entry)
        } else {
            Some((
                "`@builtin` is for the standard library",
                "a function of a program's own",
                "a program calls the system through the standard library (decision 0012)",
            ))
        };
        if let Some((message, label, note)) = problem {
            diagnostics.push(
                Diagnostic::error(message)
                    .with_primary(tree.span(decorator), label)
                    .with_note(note),
            );
        }
    }
    diagnostics
}

/// What keeps the library function `item`, defined by `entry`, from being `@builtin`: the
/// message, the label and the note; `None` when it fits.
fn problem(
    db: &dyn TypeDb,
    tree: &SyntaxTree,
    item: Item<'_>,
    entry: &Entry,
) -> Option<(&'static str, &'static str, &'static str)> {
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return None;
    };
    if entry.class.is_some() || !signature.type_parameters.is_empty() {
        return Some((
            "a `@builtin` method or generic function is not built yet",
            "a method or a generic function",
            "declare a function of concrete types at the top level of the module",
        ));
    }
    let source = item.file(db).source(db).text();
    let named = outline(db, item.file(db)).entries().iter().filter(|other| {
        other.kind == Kind::Function
            && other.class.is_none()
            && tree.text(other.name, source) == tree.text(entry.name, source)
    });
    if named.count() > 1 {
        return Some((
            "an overloaded `@builtin` function is not built yet",
            "a second function has its name",
            "give each a name of its own, since the runtime's function is found by it",
        ));
    }
    if matches!(signature.returns.kind(db), TypeKind::Fallible { .. }) {
        return Some((
            "a `@builtin` function cannot have `Raises`",
            "its signature has `Raises`",
            "return a number that says what failed, and raise in a function that calls this one",
        ));
    }
    let parameters = signature.parameters.iter().all(|parameter| {
        parameter.mode != Mode::Owned
            && (is_number(db, parameter.ty)
                || matches!(
                    parameter.ty.kind(db),
                    TypeKind::Str | TypeKind::Array { .. }
                ))
    });
    let returns =
        is_number(db, signature.returns) || matches!(signature.returns.kind(db), TypeKind::None);
    if !parameters || !returns {
        return Some((
            "the runtime cannot take a parameter or give the result of this `@builtin` function",
            "not a type that travels to the runtime",
            "a parameter is an `int`, a `u64`, an `f64`, a `str` or an `Array`, and the result is \
             one of the three numbers or `None`",
        ));
    }
    let declared = tree
        .children_with(entry.statement, Role::Body)
        .last()
        .and_then(|statement| tree.child(statement, Role::Value))
        .is_some_and(|value| tree.kind(value) == SyntaxKind::Ellipsis);
    (!declared).then_some((
        "a `@builtin` function's body is `...`",
        "has a body of its own",
        "the runtime implements it; put Baryon code in a function that calls this one",
    ))
}

/// Whether `ty` is a number compiled code and the runtime pass the same way.
fn is_number(db: &dyn Db, ty: Type<'_>) -> bool {
    matches!(
        ty.kind(db),
        TypeKind::Primitive(
            Primitive::Integer(Integer::I64 | Integer::U64) | Primitive::Float(Float::F64)
        )
    )
}

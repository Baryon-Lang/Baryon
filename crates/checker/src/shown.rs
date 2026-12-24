//! A class's `__str__` and `__repr__`, which say how `print`, `str` and an f-string write a value
//! of the class (decision 0108), as in Python.
//!
//! `print(x)`, `str(x)` and `f"{x}"` write what `x.__str__()` returns, or `x.__repr__()` when the
//! class has no `__str__`. Inside a tuple, a list, a dict or another class's fields it is
//! `__repr__`. A class with neither is written as its fields, as a dataclass is.
//!
//! An f-string calls `__format__` instead, `x.__format__(".2f")` for `f"{x:.2f}"` and
//! `x.__format__("")` for `f"{x}"`, when the class defines it. That call is recorded at the
//! interpolation, as an operator's is (the `formatted` module of the body).
//!
//! The checker finds the methods and checks their shape where the class is declared. The backend
//! calls them where it writes a value, so a class inside a list, or one a generic function is
//! compiled for, is written the same way as one named in the `print` itself.

use crate::embed::{self, Own};
use crate::outline::{Base, Kind, outline};
use database::{File, Package};
use diagnostics::Diagnostic;
use syntax::{Role, SyntaxKind};
use types::{Declaration, Item, Mode, Nominal, TypeDb, TypeKind};

/// The method that writes a value of the struct `nominal`, a class of `package`: for `inside`, a
/// value inside another one, its `__repr__`, and otherwise its `__str__` or else its `__repr__`.
/// An error with a message has no `__repr__` in its place: its text is the message
/// ([`message_of`]).
/// `None` when the class defines no such method, or one the checker reports, so a program with
/// that error is never built. A method whose receiver names other type arguments, `self:
/// Box[f64]`, writes only values of that type (record 0087).
///
/// The method takes the value borrowed and returns a `str`. A method of a generic class is an
/// instance at the class's own type arguments.
#[must_use]
pub fn shown_by<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
    inside: bool,
) -> Option<Item<'db>> {
    let names: &[&str] = if inside {
        &["__repr__"]
    } else if message_of(db, package, nominal).is_some() {
        &["__str__"]
    } else {
        &["__str__", "__repr__"]
    };
    names.iter().find_map(|name| {
        let Own::Method { item, .. } = embed::own(db, package, nominal, name)? else {
            return None;
        };
        fits(db, item, name).then_some(item)
    })
}

/// The position of the field that is the text of the error `nominal`, a class of `package`, when it
/// has no `__str__`: its `message`, a `str`, as `str(error)` is in Python. `None` for an error
/// without one and for any other class.
#[must_use]
pub fn message_of<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
) -> Option<usize> {
    let item = Item::new(db, package, nominal.file, nominal.name);
    let Declaration::Struct {
        fields,
        error: true,
        ..
    } = &db.declaration(item).declaration
    else {
        return None;
    };
    fields
        .iter()
        .position(|field| field.name == "message" && matches!(field.ty.kind(db), TypeKind::Str))
}

/// Whether the class `nominal`, of `package`, defines a `__format__` an f-string can call.
pub(crate) fn has_format<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
) -> bool {
    match embed::own(db, package, nominal, "__format__") {
        Some(Own::Method { item, .. }) => fits(db, item, "__format__"),
        _ => false,
    }
}

/// Whether the method `item`, named `name`, takes only `self`, borrowed, and for `__format__` a
/// `str`, and returns a `str`.
fn fits<'db>(db: &'db dyn TypeDb, item: Item<'db>, name: &str) -> bool {
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return false;
    };
    let borrowed = signature
        .parameters
        .iter()
        .all(|parameter| parameter.mode == Mode::Borrow);
    let taken = match signature.parameters.as_slice() {
        [_] => name != "__format__",
        [_, given] => name == "__format__" && matches!(given.ty.kind(db), TypeKind::Str),
        _ => false,
    };
    borrowed
        && taken
        && signature.type_parameters.is_empty()
        && !signature.borrows
        && matches!(signature.returns.kind(db), TypeKind::Str)
}

/// The errors of each `__str__`, `__repr__` and `__format__` in `file`, a file of `package`: one
/// that takes anything but `self`, and the specification for the last, may raise, or returns
/// anything but a `str`.
pub(crate) fn check(db: &dyn TypeDb, package: Package, file: File) -> Vec<Diagnostic> {
    let tree = db.parse(file).tree();
    let text = file.source(db).text();
    let mut diagnostics = Vec::new();
    for entry in outline(db, file).entries() {
        let Kind::Class(class) = &entry.kind else {
            continue;
        };
        if !matches!(class.base, Base::Struct | Base::Error) {
            continue;
        }
        let names = tree
            .children_with(entry.statement, Role::Body)
            .filter(|&statement| tree.kind(statement) == SyntaxKind::FunctionDefinition)
            .filter_map(|method| tree.child(method, Role::Name));
        for name in names {
            let method = tree.text(name, text);
            if !matches!(method, "__str__" | "__repr__" | "__format__")
                || fits(db, Item::new(db, package, file, name), method)
            {
                continue;
            }
            let written = tree.text(entry.name, text);
            let (takes, form) = if method == "__format__" {
                ("`self` and a `str`", "self, specification: str")
            } else {
                ("only `self`", "self")
            };
            diagnostics.push(
                Diagnostic::error(format!(
                    "`{written}.{method}` must take {takes} and return a `str`"
                ))
                .with_primary(tree.span(name), "called to write the value")
                .with_note(format!(
                    "write `def {method}({form}) -> str:`; it cannot raise, since `print` and \
                     f-strings call it (decision 0108)"
                )),
            );
        }
    }
    diagnostics
}

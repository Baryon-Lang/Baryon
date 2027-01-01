//! The warning for a special method that Python calls by itself and this language never does.
//!
//! Python calls a method such as `__post_init__` or `__setattr__` without the program naming it.
//! Most of these methods work here too: `__init__`, `__eq__`, `__len__`, `__str__` and the
//! operators. A few do not, and a class may still define them, since a method may have any name.
//! In
//!
//! ```python
//! class Sample(Struct):
//!     mass: f64
//!
//!     def __post_init__(self) -> None:
//!         assert self.mass > 0.0
//! ```
//!
//! `Sample(-1.0)` is built and nothing is checked, so the program gives another result than it
//! does in Python, without a word (issue #3909). This module warns at the method's name and says
//! what to write instead.
//!
//! The rule is one for all of them: the class defines the method, Python would call it by itself,
//! nothing here does, and no file of the program calls it by name. `instead` lists the methods.
//! No method of an enum can be called, by name either, so each special method of an enum is
//! reported.
//!
//! Where a use of the method is an error, such as `round(x)` of a class with `__round__`, the
//! warning says beforehand what the error says later. It stays a warning: a class written for
//! Python keeps building (decision 0105).

use crate::outline::{Base, Entry, Kind, Outline, outline};
use database::{Db, File, LIBRARY_ROOT, Package};
use diagnostics::Diagnostic;
use syntax::SyntaxKind;

/// A warning for each method in `file`, a file of `package`, that Python would call by itself,
/// that nothing here calls, and that no file of the package names, in source order.
///
/// [`check_file`](crate::check_file) gives these warnings among the others. They are public on
/// their own since `baryon run` and `baryon build`, which show no other warning, show them: a
/// method that never runs gives a wrong result without a word to somebody who only runs programs.
///
/// Cost: a comparison per method of the file. A file that defines such a method also costs a
/// search of the program's files for a call of it.
#[must_use]
pub fn check(db: &dyn Db, package: Package, file: File) -> Vec<Diagnostic> {
    let (tree, text) = (db.parse(file).tree(), file.source(db).text());
    let outline = outline(db, file);
    outline
        .entries()
        .iter()
        .filter_map(|entry| {
            let name = tree.text(entry.name, text);
            let (label, advice) = match class_of(outline, entry)? {
                Base::Enum if name.starts_with("__") && name.ends_with("__") => (
                    "the methods of an enum are never called",
                    "write a function that takes a member, `def label(phase: Phase) -> str`, and \
                     call it",
                ),
                Base::Struct | Base::Error => {
                    let advice = instead(name)?;
                    if is_named(db, package, name) {
                        return None;
                    }
                    ("Python calls it by itself, Baryon does not", advice)
                }
                Base::Enum | Base::Protocol => return None,
            };
            Some(
                Diagnostic::warning(format!("`{name}` is never called"))
                    .with_primary(tree.span(entry.name), label)
                    .with_note(advice),
            )
        })
        .collect()
}

/// What the class is that the method `entry` of `outline` belongs to, or `None` for a definition
/// that is no method.
fn class_of(outline: &Outline, entry: &Entry) -> Option<Base> {
    match &outline.get(entry.class?)?.kind {
        Kind::Class(class) => Some(class.base),
        _ => None,
    }
}

/// Whether a file of the program in `package` reads the attribute `name` of a value, as the call
/// `x.__post_init__()` does. The library's files are left out: they call none of these methods, and
/// reading all of them would take a third of a second.
fn is_named(db: &dyn Db, package: Package, name: &str) -> bool {
    let mut written = package
        .files(db)
        .iter()
        .filter(|file| !file.source(db).name().starts_with(LIBRARY_ROOT));
    written.any(|&file| {
        let text = file.source(db).text();
        db.parse(file).tree().nodes().iter().any(|node| {
            node.kind() == SyntaxKind::Attribute
                && text
                    .get(..node.end() as usize)
                    .and_then(|read| read.strip_suffix(name))
                    .is_some_and(|value| value.trim_end().ends_with('.'))
        })
    })
}

/// What to write instead of the method `name` of a struct or an error type, or `None` for a
/// method that is called, or that Python does not call by itself either.
///
/// A method that the language learns to call leaves this list in the same change.
fn instead(name: &str) -> Option<&'static str> {
    Some(match name {
        "__post_init__" => {
            "write `__init__`, which can check and compute: see `__init__` in the \
             reference's page on structs"
        }
        "__new__" => "write `__init__`, or a function that returns the value",
        "__getattr__" | "__getattribute__" => {
            "a field is read directly; write a method, or a \
             `@property` for each name"
        }
        "__setattr__" | "__delattr__" => {
            "a field is set directly; write a method that checks the \
             value and sets the field, and call it"
        }
        "__get__" | "__set__" | "__delete__" | "__set_name__" => {
            "a field is read and set \
             directly; write a `@property` or a method in the class that holds this value"
        }
        "__hash__" => {
            "a class cannot be the key of a dict or an element of a set yet; use a \
             tuple of its fields, or a text, as the key"
        }
        "__copy__" | "__deepcopy__" => {
            "`x.copy()` copies every field; write a method with a name \
             of its own for another kind of copy, and call it"
        }
        "__missing__" => {
            "a class cannot be a kind of dict; give `get` a default, \
             `counts.get(key, 0)`"
        }
        "__reversed__" => {
            "`reversed` does not take a class; write a method that returns the \
             list, and loop over that"
        }
        "__init_subclass__" | "__class_getitem__" => {
            "a class cannot be a base or be indexed; \
             write a function, and call it"
        }
        "__round__" | "__trunc__" | "__floor__" | "__ceil__" | "__index__" | "__complex__"
        | "__bytes__" | "__divmod__" | "__rdivmod__" | "__length_hint__" | "__fspath__"
        | "__dir__" | "__sizeof__" | "__reduce__" | "__reduce_ex__" | "__getstate__"
        | "__setstate__" | "__getnewargs__" | "__getnewargs_ex__" | "__await__" | "__aiter__"
        | "__anext__" | "__aenter__" | "__aexit__" => {
            "give the method a name of its own, and call it where its result is needed"
        }
        _ => return None,
    })
}

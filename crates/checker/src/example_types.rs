//! The types that notes suggest: for a parameter or a field whose type is not written, and for a
//! type whose name a variable hides.

use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};

/// The type that something called `name` most likely has, for the note that asks for it: that of
/// the number, text, `bool` or list that `value` writes, else the class of the file that `name`
/// names, `Meadow` for `meadow` and `list[Meadow]` for `meadows`, else the one the name suggests.
/// With the value `None`, the same or `None`.
pub(crate) fn example_type(
    tree: &SyntaxTree,
    text: &str,
    value: Option<NodeId>,
    name: &str,
) -> String {
    let kind = value.map(|value| tree.kind(value));
    let simple = match kind {
        Some(SyntaxKind::Integer) => "int",
        Some(SyntaxKind::StringLiteral | SyntaxKind::FormattedString) => "str",
        Some(SyntaxKind::True | SyntaxKind::False) => "bool",
        Some(SyntaxKind::List) => "list[f64]",
        Some(SyntaxKind::None) => {
            return match named_class(tree, text, name) {
                Some(class) => format!("{class} | None"),
                None => "f64 | None".to_owned(),
            };
        }
        _ => return named_class(tree, text, name).unwrap_or_else(|| named_type(name).to_owned()),
    };
    simple.to_owned()
}

/// The class of the file that a value called `name` is most likely of: the one with the same name
/// written as a class, `RaceResult` for `race_result`, or with that of its last word, `Meadow` for
/// `big_meadow`. A list of them for the plural.
///
/// Cost: a few passes over the file's classes, and only for a note.
fn named_class(tree: &SyntaxTree, text: &str, name: &str) -> Option<String> {
    let last = name.rsplit('_').next().unwrap_or(name);
    [name, last].into_iter().find_map(|words| {
        let words = words.replace('_', "").to_lowercase();
        tree.children_with(tree.root(), Role::Body)
            .filter(|&statement| tree.kind(statement) == SyntaxKind::ClassDefinition)
            .filter_map(|class| tree.child(class, Role::Name))
            .map(|class| tree.text(class, text))
            .find_map(|class| {
                let lower = class.to_lowercase();
                if lower == words {
                    return Some(class.to_owned());
                }
                let plural = match lower.strip_suffix('y') {
                    Some(stem) => format!("{stem}ies"),
                    None => format!("{lower}s"),
                };
                (plural == words).then(|| format!("list[{class}]"))
            })
    })
}

/// The note for a type `name` that means a variable: where the file imports or defines something
/// else of that name, such as `date` beside the field `date: date`, the import under another name.
pub(crate) fn hidden_type_note(tree: &SyntaxTree, text: &str, name: &str) -> Option<String> {
    let module = tree
        .children_with(tree.root(), Role::Body)
        .filter(|&statement| tree.kind(statement) == SyntaxKind::ImportFrom)
        .find(|&statement| {
            tree.children_with(statement, Role::Item).any(|item| {
                let bound = tree
                    .child(item, Role::Alias)
                    .or_else(|| tree.child(item, Role::Name));
                bound.is_some_and(|bound| tree.text(bound, text) == name)
            })
        })
        .and_then(|statement| tree.child(statement, Role::Module))?;
    let module = tree.text(module, text);
    let mut letters = name.chars();
    let other: String = letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .filter(|other| other != name)
        .unwrap_or_else(|| format!("{name}Type"));
    Some(format!(
        "the variable or field `{name}` hides the class that the file imports; import the class \
         under another name, `from {module} import {name} as {other}`, and write `{other}` here"
    ))
}

/// The type a value called `name` most often has, for a note's example: a `str` for words that
/// name a text or a file, an `int` for a count or a place, and `f64` otherwise.
pub(crate) fn named_type(name: &str) -> &'static str {
    match name.rsplit('_').next().unwrap_or(name) {
        "path" | "file" | "filename" | "folder" | "directory" | "name" | "text" | "line"
        | "word" | "message" | "title" | "label" | "url" | "pattern" | "prefix" | "suffix"
        | "command" | "prompt" | "key" | "owner" | "tag" | "letter" | "sentence" | "city"
        | "email" | "password" => "str",
        "n" | "i" | "j" | "k" | "count" | "index" | "size" | "limit" => "int",
        "names" | "words" | "lines" | "paths" | "files" => "list[str]",
        "values" | "numbers" | "data" | "items" => "list[f64]",
        _ => "f64",
    }
}

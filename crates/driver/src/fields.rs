//! The two class functions the compiler writes for a struct that names `Fields` (decision
//! 0096, roadmap 1.7.41): `fields()`, which lists the struct's fields, and `from_texts(values)`,
//! which builds the struct from texts by field name.
//!
//! Both are written as Baryon code, in a standard-library file of their own for each such
//! struct, `<std>/fields_of__main__Options.byn` for `Options` in `main.byn`. The checker
//! counts the file's two functions among the struct's methods, so `Options.fields()` and a
//! generic `S.fields()` call them like any method. Writing them as code, rather than building
//! their compiled form by hand, means they are checked, compiled and optimized by the same
//! stages as every other function, and a reader can see exactly what they do.
//!
//! `from_texts` reads each field with a reader of `<std>/fields_texts.byn` chosen by the
//! field's written type ([`checker::field_reading`]): the fields with no default first, which
//! the struct is built from, so the field defaults of decision 0097 fill the rest; then each
//! field with a default that `values` names is set. A struct with a field no reader converts
//! gets no file: the checker reports that field.

use checker::{FieldShape, field_reading};
use database::{Db, File};
use std::fmt::Write as _;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};

use checker::FIELDS_FILE_PREFIX as PREFIX;

/// One field of a struct that names `Fields`, as written.
struct Written<'a> {
    /// The field's name.
    name: &'a str,
    /// Its type as written, `list[str]`.
    annotation: &'a str,
    /// Its default as written, `3.0`, if it has one.
    default: Option<&'a str>,
    /// The string literal of its docstring as written, quotes included, if it has one.
    doc: Option<&'a str>,
}

/// The file written for each struct of `file` that names the standard `Fields`: its name and
/// its text, in the order the structs come. A file whose text never says `Fields`, as nearly
/// every file's does not, is not parsed for this; another costs one walk of its top level.
pub(crate) fn generated(db: &dyn Db, file: File) -> Vec<(String, String)> {
    let mut written = Vec::new();
    let text = file.source(db).text();
    if !text.contains("Fields") {
        return written;
    }
    let tree = db.parse(file).tree();
    if let Ok(module) = database::module_name(db, file)
        && !binds_fields(tree, text)
    {
        let module = module.to_string();
        for class in tree.children_with(tree.root(), Role::Body) {
            if tree.kind(class) != SyntaxKind::ClassDefinition || !names_fields(tree, text, class) {
                continue;
            }
            let Some(name) = tree
                .child(class, Role::Name)
                .map(|name| tree.text(name, text))
            else {
                continue;
            };
            let Some(fields) = fields(tree, text, class) else {
                continue;
            };
            let path = format!("{PREFIX}{}__{name}.byn", module.replace('.', "__"));
            let doc = documentation(tree, text, class);
            written.push((path, source(&module, (name, doc), &fields)));
        }
    }
    written
}

/// Whether the file defines or imports a name `Fields` of its own, which hides the standard
/// trait there: a program's own trait of that name gets no functions written.
fn binds_fields(tree: &SyntaxTree, text: &str) -> bool {
    let is_fields =
        |node: Option<NodeId>| node.is_some_and(|name| tree.text(name, text) == "Fields");
    tree.children_with(tree.root(), Role::Body)
        .any(|statement| match tree.kind(statement) {
            SyntaxKind::Import | SyntaxKind::ImportFrom => {
                tree.children_with(statement, Role::Item).any(|item| {
                    is_fields(
                        tree.child(item, Role::Alias)
                            .or_else(|| tree.child(item, Role::Name)),
                    )
                })
            }
            _ => {
                is_fields(tree.child(statement, Role::Name))
                    || is_fields(tree.child(statement, Role::Target))
            }
        })
}

/// Whether the class `class` names `Fields` among its bases.
fn names_fields(tree: &SyntaxTree, text: &str, class: NodeId) -> bool {
    tree.child(class, Role::Arguments)
        .into_iter()
        .flat_map(|arguments| tree.children_with(arguments, Role::Item))
        .any(|base| tree.kind(base) == SyntaxKind::Name && tree.text(base, text) == "Fields")
}

/// The fields of `class` in declaration order, or `None` when one has a type no reader
/// converts or the class defines `__init__`, which the checker reports.
fn fields<'a>(tree: &SyntaxTree, text: &'a str, class: NodeId) -> Option<Vec<Written<'a>>> {
    let statements: Vec<NodeId> = tree.children_with(class, Role::Body).collect();
    let mut fields = Vec::new();
    for (index, &statement) in statements.iter().enumerate() {
        if tree.kind(statement) != SyntaxKind::AnnotatedAssign {
            let name = tree.child(statement, Role::Name);
            if name.is_some_and(|name| tree.text(name, text) == "__init__") {
                return None;
            }
            continue;
        }
        let target = tree.child(statement, Role::Target)?;
        let annotation = tree.text(tree.child(statement, Role::Annotation)?, text);
        field_reading(annotation)?;
        let doc = statements.get(index + 1).and_then(|&next| {
            let value = tree.child(next, Role::Value)?;
            (tree.kind(next) == SyntaxKind::ExpressionStatement
                && tree.kind(value) == SyntaxKind::StringLiteral)
                .then(|| tree.text(value, text))
        });
        fields.push(Written {
            name: tree.text(target, text),
            annotation,
            default: tree
                .child(statement, Role::Value)
                .map(|value| tree.text(value, text)),
            doc,
        });
    }
    Some(fields)
}

/// The string literal of the docstring that opens the body of `class`, as written, if any.
fn documentation<'a>(tree: &SyntaxTree, text: &'a str, class: NodeId) -> Option<&'a str> {
    let first = tree.children_with(class, Role::Body).next()?;
    let value = tree.child(first, Role::Value)?;
    (tree.kind(first) == SyntaxKind::ExpressionStatement
        && tree.kind(value) == SyntaxKind::StringLiteral)
        .then(|| tree.text(value, text))
}

/// The text `value` as a Baryon string literal in double quotes.
fn literal(value: &str) -> String {
    let mut quoted = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

/// The reader of `<std>/fields_texts.byn` for a field written `annotation`: `one_f64`.
fn reader(annotation: &str) -> String {
    let reading = field_reading(annotation).unwrap_or(checker::FieldReading {
        scalar: "str",
        shape: FieldShape::One,
    });
    match reading.shape {
        FieldShape::List => format!("list_{}", reading.scalar),
        FieldShape::One | FieldShape::Optional => format!("one_{}", reading.scalar),
    }
}

/// The text of the file for the struct `class` of `module`, whose docstring is `doc`, as
/// written, and whose fields are `fields`. The struct is imported as `Built`, so one that shares
/// a name with something the file uses, such as `Field`, hides nothing.
fn source(module: &str, (class, doc): (&str, Option<&str>), fields: &[Written<'_>]) -> String {
    let mut readers: Vec<String> = fields
        .iter()
        .map(|field| reader(field.annotation))
        .collect();
    readers.sort();
    readers.dedup();
    let mut text = format!(
        "\"\"\"`fields` and `from_texts` of `{module}.{class}`, which names `Fields`, written by \
         the compiler (decision 0096).\"\"\"\n\nfrom {module} import {class} as Built\n"
    );
    if !readers.is_empty() {
        let _ = writeln!(text, "from fields_texts import {}", readers.join(", "));
    }
    let _ = write!(
        text,
        "\n\ndef fields() -> list[Field]:\n    \"\"\"The fields of `{class}`, in order.\"\"\"\n    \
         return [\n"
    );
    for field in fields {
        let default = field.default.map_or_else(|| "None".to_owned(), literal);
        let _ = writeln!(
            text,
            "        Field({}, {}, {}, {default}),",
            literal(field.name),
            literal(field.annotation),
            field.doc.unwrap_or("\"\""),
        );
    }
    let _ = write!(
        text,
        "    ]\n\n\ndef from_texts(values: dict[str, list[str]]) -> Raises[Built, ValueError]:\n    \
         \"\"\"A `{class}` from texts by field name.\"\"\"\n"
    );
    let required: Vec<String> = fields
        .iter()
        .filter(|field| field.default.is_none())
        .map(|field| {
            format!(
                "{}={}(values, {})",
                field.name,
                reader(field.annotation),
                literal(field.name)
            )
        })
        .collect();
    let _ = writeln!(text, "    built = Built({})", required.join(", "));
    for field in fields.iter().filter(|field| field.default.is_some()) {
        let _ = write!(
            text,
            "    if {name} in values:\n        built.{field} = {reader}(values, {name})\n",
            name = literal(field.name),
            field = field.name,
            reader = reader(field.annotation),
        );
    }
    let _ = write!(
        text,
        "    return built\n\n\ndef docstring() -> str:\n    \"\"\"The docstring of `{class}`, or \
         `\"\"` when it has none.\"\"\"\n    return {}\n",
        doc.unwrap_or("\"\"")
    );
    text
}

#[cfg(test)]
mod tests {
    use super::{Written, source};

    #[test]
    fn a_struct_s_functions_are_written_as_baryon() {
        let fields = [
            Written {
                name: "image",
                annotation: "str",
                default: None,
                doc: Some("\"\"\"The image.\"\"\""),
            },
            Written {
                name: "radius",
                annotation: "float",
                default: Some("3.0"),
                doc: None,
            },
        ];
        assert_eq!(
            source("main", ("Options", Some("\"Measure.\"")), &fields),
            "\"\"\"`fields` and `from_texts` of `main.Options`, which names `Fields`, written by \
             the compiler (decision 0096).\"\"\"\n\nfrom main import Options as Built\nfrom fields_texts \
             import one_f64, one_str\n\n\ndef fields() -> list[Field]:\n    \"\"\"The fields of \
             `Options`, in order.\"\"\"\n    return [\n        Field(\"image\", \"str\", \
             \"\"\"The image.\"\"\", None),\n        Field(\"radius\", \"float\", \"\", \
             \"3.0\"),\n    ]\n\n\ndef from_texts(values: dict[str, list[str]]) -> \
             Raises[Built, ValueError]:\n    \"\"\"A `Options` from texts by field name.\"\"\"\n    \
             built = Built(image=one_str(values, \"image\"))\n    if \"radius\" in values:\n        \
             built.radius = one_f64(values, \"radius\")\n    return built\n\n\ndef \
             docstring() -> str:\n    \"\"\"The docstring of `Options`, or `\"\"` when it has \
             none.\"\"\"\n    return \"Measure.\"\n"
        );
    }
}

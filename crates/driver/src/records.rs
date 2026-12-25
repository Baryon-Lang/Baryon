//! The two functions the compiler writes for a struct that names `json.Record` (decision 0110,
//! roadmap 3.29.4): `from_json(reader)`, which reads the struct from JSON text, and `to_json()`,
//! which gives it as a `json.Value`.
//!
//! Both are written as Baryon code in a file of their own, `<std>/json_of/main/Star.byn` for
//! `Star` in `main.byn` ([`checker::record_file`]), as the functions of `Fields` are (the
//! `fields` module). `from_json` keeps what it has read in one variable a field, so the names may
//! come in any order, and builds the struct when the object ends. A list, a `dict` and a value
//! that may be `null` are read and written by functions of the file, one for each type of the
//! struct's fields that holds others.

use checker::{RecordType, record_file, record_type, stops_record};
use database::{Db, File};
use std::fmt::Write as _;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};

/// One field of a struct that names `Record`.
struct Written<'a> {
    /// The field's name.
    name: &'a str,
    /// Its type.
    ty: RecordType,
    /// Whether it has a default.
    defaulted: bool,
}

/// The file written for each struct of `file` that names `json.Record`: its name and its text, in
/// the order the structs come. A file whose text never says `Record` is not parsed for this.
pub(crate) fn generated(db: &dyn Db, file: File) -> Vec<(String, String)> {
    let mut written = Vec::new();
    let text = file.source(db).text();
    if !text.contains("Record") {
        return written;
    }
    let tree = db.parse(file).tree();
    let Ok(module) = database::module_name(db, file) else {
        return written;
    };
    let imported = imported(tree, text);
    let (records, values) = (of_json(&imported, "Record"), of_json(&imported, "Value"));
    for class in tree.children_with(tree.root(), Role::Body) {
        if tree.kind(class) != SyntaxKind::ClassDefinition
            || !names_record(tree, text, class, &records)
        {
            continue;
        }
        if let Some(name) = tree.child(class, Role::Name)
            && let Some(mut fields) = fields(tree, text, class)
        {
            let name = tree.text(name, text);
            let imports = own_names(&imported, &module.to_string(), &values, &mut fields);
            let source = source((&module.to_string(), name), &imports, &fields);
            written.push((record_file(module, name), source));
        }
    }
    written
}

/// One name that an import statement of a module gives it.
struct Imported<'a> {
    /// The name in the module, `sky` or `catalogs.sky`.
    bound: &'a str,
    /// The module a `from` statement takes it from.
    from: Option<&'a str>,
    /// What is imported, as the statement writes it without `as`.
    what: &'a str,
}

/// The names the import statements of the module give it.
fn imported<'a>(tree: &SyntaxTree, text: &'a str) -> Vec<Imported<'a>> {
    let mut names = Vec::new();
    for statement in tree.children_with(tree.root(), Role::Body) {
        if !matches!(
            tree.kind(statement),
            SyntaxKind::Import | SyntaxKind::ImportFrom
        ) {
            continue;
        }
        let from = tree.child(statement, Role::Module);
        for item in tree.children_with(statement, Role::Item) {
            let what = tree.text(tree.child(item, Role::Name).unwrap_or(item), text);
            let alias = tree.child(item, Role::Alias);
            names.push(Imported {
                bound: alias.map_or(what, |alias| tree.text(alias, text)),
                from: from.map(|from| tree.text(from, text)),
                what,
            });
        }
    }
    names
}

/// Each way the module writes the class `class` of `json`: `json.Record`, `js.Record` after
/// `import json as js`, and `Rec` after `from json import Record as Rec`.
fn of_json(imported: &[Imported<'_>], class: &str) -> Vec<String> {
    imported
        .iter()
        .filter_map(|name| match name.from {
            None if name.what == "json" => Some(format!("{}.{class}", name.bound)),
            Some("json") if name.what == class => Some(name.bound.to_owned()),
            _ => None,
        })
        .collect()
}

/// Whether the class `class` has one of `records`, the names of `json.Record`, among its bases.
fn names_record(tree: &SyntaxTree, text: &str, class: NodeId, records: &[String]) -> bool {
    tree.child(class, Role::Arguments)
        .into_iter()
        .flat_map(|arguments| tree.children_with(arguments, Role::Item))
        .any(|base| records.iter().any(|name| name == tree.text(base, text)))
}

/// The fields of `class` in declaration order, or `None` when JSON cannot hold one, or the class
/// takes type parameters or defines a name that [`stops_record`].
fn fields<'a>(tree: &SyntaxTree, text: &'a str, class: NodeId) -> Option<Vec<Written<'a>>> {
    if tree.child(class, Role::TypeParameters).is_some() {
        return None;
    }
    let mut fields = Vec::new();
    for statement in tree.children_with(class, Role::Body) {
        if tree.kind(statement) != SyntaxKind::AnnotatedAssign {
            let name = tree.child(statement, Role::Name);
            if name.is_some_and(|name| stops_record(tree.text(name, text))) {
                return None;
            }
            continue;
        }
        let name = tree.text(tree.child(statement, Role::Target)?, text);
        if stops_record(name) {
            return None;
        }
        fields.push(Written {
            name,
            ty: record_type(tree.text(tree.child(statement, Role::Annotation)?, text))?,
            defaulted: tree.child(statement, Role::Value).is_some(),
        });
    }
    Some(fields)
}

/// Gives each class that `fields` name a name of the file's own, `_class_0`, and returns the import
/// statements that bring them, from where the module `module` has each by its imports `imported`,
/// or from the module itself. So no class or module of a program hides a name the file uses. The
/// class `json.Value`, which the module writes as one of `values`, is the file's `Value`.
fn own_names(
    imported: &[Imported<'_>],
    module: &str,
    values: &[String],
    fields: &mut [Written<'_>],
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut rename = |ty: &mut RecordType| {
        let RecordType::Struct(name) = ty else {
            return;
        };
        if values.contains(name) {
            *ty = RecordType::Any;
            return;
        }
        let mut found = None;
        for import in imported {
            if let Some(rest) = name.strip_prefix(import.bound)
                && (rest.is_empty() || rest.starts_with('.'))
            {
                let from = import.from.map(|from| format!("from {from} "));
                let line = format!("{}import {}", from.unwrap_or_default(), import.what);
                found = Some((line, rest.to_owned()));
            }
        }
        let (line, rest) =
            found.unwrap_or_else(|| (format!("from {module} import {name}"), String::new()));
        let number = lines
            .iter()
            .position(|known| *known == line)
            .unwrap_or_else(|| {
                lines.push(line);
                lines.len() - 1
            });
        *name = format!("_class_{number}{rest}");
    };
    for field in fields {
        each_class(&mut field.ty, &mut rename);
    }
    lines
        .iter()
        .enumerate()
        .map(|(number, line)| format!("{line} as _class_{number}"))
        .collect()
}

/// Calls `change` with each class in `ty`.
fn each_class(ty: &mut RecordType, change: &mut impl FnMut(&mut RecordType)) {
    match ty {
        RecordType::Struct(_) => change(ty),
        RecordType::List(inner) | RecordType::Dict(inner) | RecordType::Optional(inner) => {
            each_class(inner, change);
        }
        _ => {}
    }
}

/// `ty` as Baryon writes it.
fn annotation(ty: &RecordType) -> String {
    match ty {
        RecordType::Text => "str".to_owned(),
        RecordType::Truth => "bool".to_owned(),
        RecordType::Float(name) | RecordType::Integer(name) => (*name).to_owned(),
        RecordType::List(inner) => format!("list[{}]", annotation(inner)),
        RecordType::Dict(inner) => format!("dict[str, {}]", annotation(inner)),
        RecordType::Optional(inner) => format!("{} | None", annotation(inner)),
        RecordType::Any => "Value".to_owned(),
        RecordType::Struct(name) => name.clone(),
    }
}

/// The functions for the types that hold others, in the order they are first needed.
#[derive(Default)]
struct Helpers {
    /// Each type with a function pair of its own, whose number is its position.
    types: Vec<RecordType>,
}

impl Helpers {
    /// The number of the functions for `ty`.
    fn number(&mut self, ty: &RecordType) -> usize {
        if let Some(found) = self.types.iter().position(|known| known == ty) {
            return found;
        }
        self.types.push(ty.clone());
        self.types.len() - 1
    }

    /// The expression that reads a value of type `ty` from `reader`.
    fn read(&mut self, ty: &RecordType) -> String {
        match ty {
            RecordType::Text => "read_text(reader)".to_owned(),
            RecordType::Truth => "read_truth(reader)".to_owned(),
            RecordType::Float("f32") => "f32(read_float(reader))".to_owned(),
            RecordType::Float(_) => "read_float(reader)".to_owned(),
            RecordType::Integer("int" | "i64") => "read_whole(reader)".to_owned(),
            RecordType::Integer(name) => {
                let (signed, bits) = name.split_at(1);
                let bits: u32 = bits.parse().unwrap_or(32);
                let (low, high) = if signed == "i" {
                    (-(1_i64 << (bits - 1)), (1_i64 << (bits - 1)) - 1)
                } else {
                    (0, (1_i64 << bits) - 1)
                };
                format!("{name}(read_whole_within(reader, {low}, {high}, \"{name}\"))")
            }
            RecordType::Any => "reader.value()".to_owned(),
            RecordType::Struct(name) => format!("{name}.from_json(reader)"),
            _ => format!("_read_{}(reader)", self.number(ty)),
        }
    }

    /// The expression that gives `value`, of type `ty`, as a `Value`.
    fn write(&mut self, ty: &RecordType, value: &str) -> String {
        match ty {
            RecordType::Text => format!("text_value({value})"),
            RecordType::Truth => format!("truth_value({value})"),
            RecordType::Float("f32") => format!("real_value(float({value}))"),
            RecordType::Float(_) => format!("real_value({value})"),
            RecordType::Integer("int" | "i64") => format!("whole_value({value})"),
            RecordType::Integer(_) => format!("whole_value(int({value}))"),
            RecordType::Any => format!("{value}.copy()"),
            RecordType::Struct(_) => format!("{value}.to_json()"),
            _ => format!("_write_{}({value})", self.number(ty)),
        }
    }

    /// The two functions of the type numbered `number`.
    fn functions(&mut self, number: usize) -> String {
        let ty = self.types[number].clone();
        let written = annotation(&ty);
        let (reading, writing) = match &ty {
            RecordType::List(inner) => {
                let (read, write) = (self.read(inner), self.write(inner, "item"));
                (
                    format!(
                        "    items: {written} = []\n    open_list(reader)\n    while \
                         next_item(reader, len(items)):\n        items.append({read})\n    \
                         return items\n"
                    ),
                    format!("    return list_value([{write} for item in value])\n"),
                )
            }
            RecordType::Dict(inner) => {
                let (read, write) = (self.read(inner), self.write(inner, "item"));
                (
                    format!(
                        "    items: {written} = {{}}\n    open_object(reader)\n    turn = 0\n    \
                         while next_name(reader, turn):\n        name = name_read(reader)\n        \
                         items[name] = {read}\n        turn += 1\n    return items\n"
                    ),
                    format!(
                        "    names = [name.copy() for name in value]\n    return \
                         object_value([{write} for item in value.values()], names)\n"
                    ),
                )
            }
            RecordType::Optional(inner) => {
                let (read, write) = (self.read(inner), self.write(inner, "value"));
                (
                    format!("    if takes_null(reader):\n        return None\n    return {read}\n"),
                    format!(
                        "    if value is None:\n        return null_value()\n    return {write}\n"
                    ),
                )
            }
            _ => (String::new(), String::new()),
        };
        format!(
            "\n\ndef _read_{number}(reader: InOut[Reader]) -> Raises[{written}, ValueError]:\n    \
             \"\"\"A `{written}`.\"\"\"\n{reading}\n\ndef _write_{number}(value: {written}) -> \
             Value:\n    \"\"\"A `{written}` as JSON.\"\"\"\n{writing}"
        )
    }
}

/// The text of the file for the struct `class` of `module`, whose fields are `fields` and whose
/// file needs `imports`. The struct is imported as `Built`, so it hides nothing the file uses.
fn source((module, class): (&str, &str), imports: &[String], fields: &[Written<'_>]) -> String {
    let mut helpers = Helpers::default();
    let mut text = format!(
        "\"\"\"`from_json` and `to_json` of `{module}.{class}`, which names `json.Record`, written \
         by the compiler (decision 0110).\"\"\"\n\nfrom {module} import {class} as Built\nfrom \
         json_records import field_named, missing_name, name_read, next_item, next_name, open_list\nfrom \
         json_records import open_object, read_float, read_text, read_truth, read_whole\nfrom \
         json_records import read_whole_within, skip_value, takes_null\nfrom json_read import \
         Reader\nfrom json_value import Value, list_value, null_value, object_value, \
         real_value\nfrom json_value import text_value, truth_value, whole_value\n"
    );
    for line in imports {
        let _ = writeln!(text, "{line}");
    }
    let _ = write!(
        text,
        "\n\ndef from_json(reader: InOut[Reader]) -> Raises[Built, ValueError]:\n    \"\"\"The \
         `{class}` whose object is next.\"\"\"\n"
    );
    let names: Vec<String> = fields
        .iter()
        .map(|field| format!("\"{}\"", field.name))
        .collect();
    let names = format!("    names: list[str] = [{}]\n", names.join(", "));
    reading(&mut text, class, &names, fields, &mut helpers);
    let _ = write!(
        text,
        "\n\ndef to_json(self: Built) -> Value:\n    \"\"\"The `{class}` as an object, its fields in \
         order.\"\"\"\n{names}    items: list[Value] = []\n"
    );
    for field in fields {
        let value = helpers.write(&field.ty, &format!("self.{}", field.name));
        let _ = writeln!(text, "    items.append({value})");
    }
    text.push_str("    return object_value(items, names)\n");
    let mut number = 0;
    while number < helpers.types.len() {
        let functions = helpers.functions(number);
        text.push_str(&functions);
        number += 1;
    }
    text
}

/// Writes the body of `from_json` of the struct `class` onto `text`: each value is read into a
/// variable of its own, in whatever order the names stand, and then the struct is built. `names` is
/// the line that lists the fields' names.
fn reading(
    text: &mut String,
    class: &str,
    names: &str,
    fields: &[Written<'_>],
    helpers: &mut Helpers,
) {
    for (at, field) in fields.iter().enumerate() {
        let inner = present(&field.ty);
        let _ = writeln!(text, "    value_{at}: {} | None = None", annotation(inner));
        if inner != &field.ty {
            let _ = writeln!(text, "    found_{at} = False");
        }
    }
    text.push_str(names);
    text.push_str(
        "    start = open_object(reader)\n    turn = 0\n    while next_name(reader, turn):\n        \
         field = field_named(reader, names, turn)\n        turn += 1\n",
    );
    for (at, field) in fields.iter().enumerate() {
        let word = if at == 0 { "if" } else { "elif" };
        let read = helpers.read(&field.ty);
        let _ = writeln!(
            text,
            "        {word} field == {at}:\n            value_{at} = {read}"
        );
        if present(&field.ty) != &field.ty {
            let _ = writeln!(text, "            found_{at} = True");
        }
    }
    text.push_str(if fields.is_empty() {
        "        skip_value(reader)\n"
    } else {
        "        else:\n            skip_value(reader)\n"
    });
    let mut required = Vec::new();
    for (at, field) in fields
        .iter()
        .enumerate()
        .filter(|(_, field)| !field.defaulted)
    {
        let name = field.name;
        let absent = missing(at, field);
        let _ = writeln!(
            text,
            "    if {absent}:\n        raise missing_name(reader, start, \"{name}\", \"{class}\")"
        );
        required.push(format!("{name}=value_{at}"));
    }
    let _ = writeln!(text, "    built = Built({})", required.join(", "));
    for (at, field) in fields
        .iter()
        .enumerate()
        .filter(|(_, field)| field.defaulted)
    {
        let given = if present(&field.ty) == &field.ty {
            format!("value_{at} is not None")
        } else {
            format!("found_{at}")
        };
        let _ = writeln!(
            text,
            "    if {given}:\n        built.{} = value_{at}",
            field.name
        );
    }
    text.push_str("    return built\n");
}

/// The condition that the text had no value for `field`, the field at `at`.
fn missing(at: usize, field: &Written<'_>) -> String {
    if present(&field.ty) == &field.ty {
        format!("value_{at} is None")
    } else {
        format!("not found_{at}")
    }
}

/// The type of a value of type `ty` that is not `null`.
fn present(ty: &RecordType) -> &RecordType {
    match ty {
        RecordType::Optional(inner) => inner,
        _ => ty,
    }
}

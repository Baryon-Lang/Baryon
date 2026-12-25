//! The `Record` trait of `json` (decision 0110, roadmap 3.29.4): which fields a struct read from
//! JSON may have, by how their type is written.
//!
//! A struct that names `json.Record` gets `from_json` and `to_json`, which the application writes
//! as Baryon code in a file of their own, as it writes the functions of `Fields` (the `fields`
//! module). The application, when it writes them, and the checker, when it reports a field they
//! cannot hold, decide from the same rule here. The rule reads the type as written, so an alias
//! of a built-in type does not fit.
//!
//! ```
//! use checker::{RecordType, record_type};
//!
//! assert_eq!(record_type("float"), Some(RecordType::Float("float")));
//! let bands = record_type("list[Band]").unwrap();
//! assert_eq!(bands, RecordType::List(Box::new(RecordType::Struct("Band".to_owned()))));
//! assert!(record_type("Array[f64, 1]").is_none());
//! ```

use crate::classes::Classes;
use crate::lower::Lowerer;
use crate::traits;
use database::{Db, LIBRARY_ROOT, ModuleName, Package};
use diagnostics::Diagnostic;
use source::Span;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Nominal, Type, TypeDb, TypeKind};

/// The type of a field that JSON can hold, as the field writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordType {
    /// `str`, a text.
    Text,
    /// `bool`, `true` or `false`.
    Truth,
    /// A float type by its name, `float`: a number.
    Float(&'static str),
    /// An integer type by its name, `u8`: a number without a fraction, in the type's range.
    Integer(&'static str),
    /// `list[T]`: a list.
    List(Box<RecordType>),
    /// `dict[str, T]`: an object with any names.
    Dict(Box<RecordType>),
    /// `T | None`: a value or `null`.
    Optional(Box<RecordType>),
    /// `json.Value`: any value.
    Any,
    /// A class by its name, `Band` or `sky.Band`, which names `Record` too.
    Struct(String),
}

/// The float types a field may have.
const FLOATS: [&str; 3] = ["float", "f64", "f32"];
/// The integer types a field may have: those whose every value fits an `int`.
const INTEGERS: [&str; 8] = ["int", "i64", "i32", "i16", "i8", "u32", "u16", "u8"];

/// What JSON holds for a field whose type is written `annotation`, or `None` for a type it cannot
/// hold. Spaces do not matter.
#[must_use]
pub fn record_type(annotation: &str) -> Option<RecordType> {
    let written: String = annotation.chars().filter(|c| !c.is_whitespace()).collect();
    let inside = |start: &str| {
        let inner = written.strip_prefix(start)?.strip_suffix(']')?;
        record_type(inner).map(Box::new)
    };
    if let Some(value) = written
        .strip_suffix("|None")
        .or_else(|| written.strip_prefix("None|"))
    {
        return record_type(value).map(|value| RecordType::Optional(Box::new(value)));
    }
    if written.contains('|') && !written.ends_with(']') {
        return None;
    }
    if written.starts_with("list[") {
        return inside("list[").map(RecordType::List);
    }
    if written.starts_with("dict[") {
        return inside("dict[str,").map(RecordType::Dict);
    }
    if let Some(name) = FLOATS.iter().find(|name| **name == written) {
        return Some(RecordType::Float(name));
    }
    if let Some(name) = INTEGERS.iter().find(|name| **name == written) {
        return Some(RecordType::Integer(name));
    }
    match written.as_str() {
        "str" => Some(RecordType::Text),
        "bool" => Some(RecordType::Truth),
        "json.Value" => Some(RecordType::Any),
        "None" | "u64" | "complex" => None,
        name if name
            .chars()
            .all(|c| c.is_alphanumeric() || "_.".contains(c)) =>
        {
            Some(RecordType::Struct(written))
        }
        _ => None,
    }
}

/// Whether a struct that defines `name` cannot name `json.Record`: its `__init__` would
/// be passed over, and `from_json` and `to_json` are the two the compiler writes.
///
/// ```
/// assert!(checker::stops_record("to_json"));
/// assert!(!checker::stops_record("brighter"));
/// ```
#[must_use]
pub fn stops_record(name: &str) -> bool {
    matches!(name, "__init__" | "from_json" | "to_json")
}

/// The name of the file the application writes for the struct `class` of `module`, which names
/// `json.Record`, as [`fields_file`](crate::fields_file) names those of `Fields`.
///
/// ```
/// use database::ModuleName;
///
/// let module = ModuleName::from_dotted("main").unwrap();
/// assert_eq!(checker::record_file(&module, "Star"), "<std>/json_of/main/Star.byn");
/// ```
#[must_use]
pub fn record_file(module: &ModuleName, class: &str) -> String {
    let folders = module.components().join("/");
    format!("{LIBRARY_ROOT}json_of/{folders}/{class}.byn")
}

/// Whether the class declared at `name` in `file` is the trait `Record` of `json`.
pub(crate) fn is_record_trait(db: &dyn Db, (file, name): (database::File, NodeId)) -> bool {
    file.source(db).name() == "<std>/json_records.byn"
        && db.parse(file).tree().text(name, file.source(db).text()) == "Record"
}

/// Whether the class `ty` names `json.Record`.
pub(crate) fn is_record<'db>(db: &'db dyn TypeDb, package: Package, ty: Type<'db>) -> bool {
    traits::implemented(db, package, ty)
        .iter()
        .any(|named| is_record_trait(db, (named.file, named.name)))
}

impl<'db> Lowerer<'db> {
    /// The functions the application wrote for the struct `class` when it names `json.Record`
    /// among `traits`; empty when it does not, or when a field stopped them.
    pub(crate) fn record_methods(&self, class: NodeId, traits: &[Item<'db>]) -> Vec<Item<'db>> {
        let named = traits
            .iter()
            .any(|&item| is_record_trait(self.db, (item.file(self.db), item.name(self.db))));
        let (true, Ok(module), Some(name)) = (
            named,
            database::module_name(self.db, self.file),
            self.tree.child(class, Role::Name),
        ) else {
            return Vec::new();
        };
        self.written_functions(&record_file(module, self.tree.text(name, self.text)))
    }
}

/// What a field of a record may be, for a note.
const HOLDS: &str = "a record holds `str`, `bool`, integers up to 64 bits with a sign, floats, \
                     `json.Value`, classes that name `json.Record`, and `list[T]`, `dict[str, T]` \
                     or `T | None` of these";

/// The error for a member `name`, at `span`, of a struct that names `json.Record`, which has the name
/// of a method the compiler writes.
fn written_twice(name: &str, span: Span) -> Diagnostic {
    Diagnostic::error(format!(
        "a struct that names `json.Record` cannot define `{name}`"
    ))
    .with_primary(span, "the compiler writes this method")
    .with_note("give this one another name")
}

impl<'db> Classes<'db> {
    /// Reports what keeps the compiler from writing `from_json` and `to_json` for the struct at
    /// `class`, `nominal`, which names `json.Record`: type parameters, an `__init__`, `from_json`
    /// or `to_json` of its own, or a field JSON cannot hold.
    pub(crate) fn record_fields(
        &self,
        class: NodeId,
        nominal: &Nominal<'db>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if let Some(parameters) = self.tree.child(class, Role::TypeParameters) {
            diagnostics.push(
                Diagnostic::error("a generic struct cannot name `json.Record` yet")
                    .with_primary(self.tree.span(parameters), "type parameters")
                    .with_note("give each field a type of its own, such as `f64`"),
            );
            return;
        }
        let item = Item::new(self.db, self.package, nominal.file, nominal.name);
        let Declaration::Struct { fields, .. } = &self.db.declaration(item).declaration else {
            return;
        };
        for statement in self.tree.children_with(class, Role::Body) {
            if self.tree.kind(statement) == SyntaxKind::FunctionDefinition {
                diagnostics.extend(self.record_method(statement));
                continue;
            }
            let (Some(target), Some(annotation)) = (
                self.tree.child(statement, Role::Target),
                self.tree.child(statement, Role::Annotation),
            ) else {
                continue;
            };
            let name = self.tree.text(target, self.text);
            if stops_record(name) {
                diagnostics.push(written_twice(name, self.tree.span(target)));
                continue;
            }
            let Some(field) = fields.iter().find(|field| field.name == name) else {
                continue;
            };
            let written = self.tree.text(annotation, self.text);
            let stops = match record_type(written) {
                Some(_) => self.not_a_record(field.ty),
                None => Some(field.ty),
            };
            let Some(stops) = stops else {
                continue;
            };
            if matches!(stops.kind(self.db), TypeKind::Unknown) {
                continue;
            }
            let shown = stops.display(self.db);
            let note = match stops.kind(self.db) {
                TypeKind::Struct(other) if other.file == self.file => {
                    format!("name it there too: `class {shown}(Struct, json.Record)`")
                }
                _ => HOLDS.to_owned(),
            };
            diagnostics.push(
                Diagnostic::error(format!(
                    "JSON cannot hold the field `{name}` of type `{written}`"
                ))
                .with_primary(
                    self.tree.span(annotation),
                    format!("`{shown}` is not a record"),
                )
                .with_note(note),
            );
        }
    }

    /// The error for the method `method` when it is an `__init__`, which building the struct from
    /// its fields would pass over, or has the name of one the compiler writes.
    fn record_method(&self, method: NodeId) -> Option<Diagnostic> {
        let name = self.tree.child(method, Role::Name)?;
        let written = self.tree.text(name, self.text);
        if written == "__init__" {
            return Some(
                Diagnostic::error("a struct with `__init__` cannot name `json.Record` yet")
                    .with_primary(self.tree.span(name), "its own constructor")
                    .with_note(
                        "`json.loads` builds the struct from its fields; leave `__init__` out",
                    ),
            );
        }
        stops_record(written).then(|| written_twice(written, self.tree.span(name)))
    }

    /// The first type in `ty` that is a class without `json.Record`, or no type JSON holds.
    fn not_a_record(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Str | TypeKind::Primitive(_) => None,
            TypeKind::List(inner) | TypeKind::Optional(inner) => self.not_a_record(*inner),
            TypeKind::Dict { value, .. } => self.not_a_record(*value),
            TypeKind::Struct(nominal)
                if nominal.file.source(self.db).name() == "<std>/json_value.byn" =>
            {
                None
            }
            TypeKind::Struct(_) => (!is_record(self.db, self.package, ty)).then_some(ty),
            _ => Some(ty),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{RecordType, record_type};

    #[test]
    fn types_that_json_holds_are_read() {
        let float = || Box::new(RecordType::Float("f64"));
        assert_eq!(
            record_type("dict[str, list[ f64 ] | None]"),
            Some(RecordType::Dict(Box::new(RecordType::Optional(Box::new(
                RecordType::List(float())
            )))))
        );
        assert_eq!(
            record_type("None | f64"),
            Some(RecordType::Optional(float()))
        );
        assert_eq!(record_type("json.Value"), Some(RecordType::Any));
        assert_eq!(
            record_type("sky.Band"),
            Some(RecordType::Struct("sky.Band".to_owned()))
        );
    }

    #[test]
    fn other_types_are_not_read() {
        for written in [
            "int | str",
            "list[int] | dict[str, int]",
            "dict[int, str]",
            "tuple[int, int]",
            "u64",
            "complex",
            "Array[f64, 1]",
        ] {
            assert_eq!(record_type(written), None, "{written}");
        }
    }
}

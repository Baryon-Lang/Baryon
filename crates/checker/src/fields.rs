//! The `Fields` trait (decision 0096, roadmap 1.7.41): which fields `from_texts` can read, by
//! how their type is written.
//!
//! A struct that names `Fields` gets two class functions the compiler writes, `fields()` and
//! `from_texts(values)`, as Baryon code in a file of their own, which the application makes.
//! Both the application, when it writes `from_texts`, and the checker, when it reports a field
//! no reader converts, decide from the same rule here, so a struct either gets both functions
//! or an error at each field that stops it.
//!
//! The rule reads the type as written, not as resolved: `f64`, `float`, `list[str]` and
//! `int | None` convert; an alias of one of them does not, since what the field says it holds
//! is then a name the reader would have to look up.
//!
//! ```
//! use checker::{FieldShape, field_reading};
//!
//! let reading = field_reading("list[float]").unwrap();
//! assert_eq!((reading.scalar, reading.shape), ("f64", FieldShape::List));
//! assert_eq!(field_reading("int | None").unwrap().shape, FieldShape::Optional);
//! assert!(field_reading("Angle").is_none());
//! ```

use crate::lower::Lowerer;
use database::{Db, LIBRARY_ROOT, ModuleName};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Item, Type, TypeKind};

/// The name of the file the application writes for the struct `class` of `module`, which names
/// `Fields`: a folder for each part of the module's name, then the struct's. A `/` cannot be
/// part of a name, so no two structs share a file, as `C` in `pack/a.byn` and `C` in
/// `pack__a.byn` would if the parts were joined by `__`.
///
/// ```
/// use database::ModuleName;
///
/// let module = ModuleName::from_dotted("pack.tools").unwrap();
/// assert_eq!(
///     checker::fields_file(&module, "Options"),
///     "<std>/fields_of/pack/tools/Options.byn",
/// );
/// ```
#[must_use]
pub fn fields_file(module: &ModuleName, class: &str) -> String {
    let folders = module.components().join("/");
    format!("{LIBRARY_ROOT}fields_of/{folders}/{class}.byn")
}

/// Whether the class declared at `name` in `file` is the standard `Fields` trait, the class of
/// that name in the library's `builtins` file, whose class functions the compiler writes for
/// each struct naming it.
pub(crate) fn is_fields_trait(db: &dyn Db, (file, name): (database::File, NodeId)) -> bool {
    file.source(db).name() == "<std>/builtins.byn"
        && db.parse(file).tree().text(name, file.source(db).text()) == "Fields"
}

/// Whether `ty` is the built-in `type[S]`, the type of a class named as a value, such as
/// `Options` passed for `kind: type[S]` (decision 0096).
pub(crate) fn is_class_type(db: &dyn Db, ty: Type<'_>) -> bool {
    let TypeKind::Struct(nominal) = ty.kind(db) else {
        return false;
    };
    let file = nominal.file;
    file.source(db).name() == "<std>/builtins.byn"
        && db
            .parse(file)
            .tree()
            .text(nominal.name, file.source(db).text())
            == "type"
}

/// How many values a field holds, which decides how `from_texts` reads its texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldShape {
    /// One value, from exactly one text: `radius: f64`.
    One,
    /// One value or `None`, from exactly one text: `limit: int | None`.
    Optional,
    /// Any number of values, one per text: `masks: list[str]`.
    List,
}

/// What `from_texts` reads a field with: the built-in type of each value, spelled as the
/// standard type it is (`f64` for `float`, `i64` for `int`), and the field's shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldReading {
    /// The type of each value: `str`, `bool`, `f32`, `f64`, or an integer type such as `i64`.
    pub scalar: &'static str,
    /// Whether the field holds one value, an optional value, or a list.
    pub shape: FieldShape,
}

/// The built-in types a text converts to (decision 0096, point 3), each as written and as the
/// standard type it means.
const SCALARS: [(&str, &str); 14] = [
    ("str", "str"),
    ("bool", "bool"),
    ("float", "f64"),
    ("f64", "f64"),
    ("f32", "f32"),
    ("int", "i64"),
    ("i64", "i64"),
    ("i32", "i32"),
    ("i16", "i16"),
    ("i8", "i8"),
    ("u64", "u64"),
    ("u32", "u32"),
    ("u16", "u16"),
    ("u8", "u8"),
];

/// How `from_texts` reads a field whose type is written `annotation`, or `None` when it is not
/// a type a text converts to: a built-in scalar, `list[S]`, or `S | None` (either order) of
/// one. Spaces in the annotation do not matter.
#[must_use]
pub fn field_reading(annotation: &str) -> Option<FieldReading> {
    let written: String = annotation.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some(inner) = written
        .strip_prefix("list[")
        .and_then(|rest| rest.strip_suffix(']'))
    {
        return scalar(inner).map(|scalar| FieldReading {
            scalar,
            shape: FieldShape::List,
        });
    }
    let optional = written
        .strip_suffix("|None")
        .or_else(|| written.strip_prefix("None|"));
    match optional {
        Some(inner) => scalar(inner).map(|scalar| FieldReading {
            scalar,
            shape: FieldShape::Optional,
        }),
        None => scalar(&written).map(|scalar| FieldReading {
            scalar,
            shape: FieldShape::One,
        }),
    }
}

/// The standard type a built-in scalar written `name` means, or `None` for any other name.
fn scalar(name: &str) -> Option<&'static str> {
    SCALARS
        .iter()
        .find(|(written, _)| *written == name)
        .map(|&(_, standard)| standard)
}

impl<'db> Lowerer<'db> {
    /// The class functions the application wrote for the struct `class` when it names the
    /// standard trait `Fields` among `traits`: `fields`, `from_texts` and `docstring`, from the
    /// struct's file of its own. Each field is checked first (decision 0096, points 3 and 6): a
    /// field no reader converts, a `bool` with no default, a second list with no default and
    /// an option whose flag is taken are reported at the field, and the application then wrote
    /// no file. A generic struct cannot name `Fields` yet, nor can one with its own `__init__`.
    /// Empty when the struct does not name `Fields`.
    pub(crate) fn fields_methods(&mut self, class: NodeId, traits: &[Item<'db>]) -> Vec<Item<'db>> {
        if !self.names_fields(traits) {
            return Vec::new();
        }
        if let Some(parameters) = self.tree.child(class, Role::TypeParameters) {
            self.error(
                parameters,
                "a generic struct cannot name `Fields` yet",
                "type parameters",
                Some("give each field a built-in type, such as `f64` or `list[str]`"),
            );
            return Vec::new();
        }
        if let Some(initializer) = self.initializer(class) {
            self.error(
                initializer,
                "a struct with `__init__` cannot name `Fields` yet",
                "its own constructor",
                Some("`from_texts` builds the struct from its fields; leave `__init__` out"),
            );
            return Vec::new();
        }
        if !self.fields_convert(class) {
            return Vec::new();
        }
        let (Ok(module), Some(name)) = (
            database::module_name(self.db, self.file),
            self.tree.child(class, Role::Name),
        ) else {
            return Vec::new();
        };
        self.written_functions(&fields_file(module, self.tree.text(name, self.text)))
    }

    /// The functions of the file named `path`, which the application wrote for a struct; empty
    /// when it wrote none.
    pub(crate) fn written_functions(&self, path: &str) -> Vec<Item<'db>> {
        let Some(&file) = self
            .package
            .files(self.db)
            .iter()
            .find(|file| file.source(self.db).name() == path)
        else {
            return Vec::new();
        };
        let tree = self.db.parse(file).tree();
        tree.children_with(tree.root(), Role::Body)
            .filter(|&statement| tree.kind(statement) == SyntaxKind::FunctionDefinition)
            .filter_map(|statement| tree.child(statement, Role::Name))
            .map(|name| Item::new(self.db, self.package, file, name))
            .collect()
    }

    /// The `Name` node of the `__init__` the struct `class` defines, if it defines one.
    pub(crate) fn initializer(&self, class: NodeId) -> Option<NodeId> {
        self.tree
            .children_with(class, Role::Body)
            .filter(|&statement| self.tree.kind(statement) == SyntaxKind::FunctionDefinition)
            .filter_map(|statement| self.tree.child(statement, Role::Name))
            .find(|&name| self.tree.text(name, self.text) == "__init__")
    }

    /// Reports a parameter of type `type[S]`, written at `annotation`, outside the standard
    /// library: in version 0 only a library function, such as `argparse.parse_args`, takes a
    /// class (decision 0096). Any program may still pass its class to one.
    pub(crate) fn class_parameter(&mut self, annotation: NodeId, ty: Type<'db>) {
        if is_class_type(self.db, ty) && !self.file.source(self.db).name().starts_with(LIBRARY_ROOT)
        {
            self.error(
                annotation,
                "only a standard-library function may take a class yet",
                "a `type[...]` parameter",
                Some(
                    "pass the class to a library function that takes one, such as \
                     `argparse.parse_args(Options)`",
                ),
            );
        }
    }

    /// Whether `traits` holds the standard `Fields` trait, the class of that name in the
    /// library's `builtins` file.
    fn names_fields(&self, traits: &[Item<'db>]) -> bool {
        traits
            .iter()
            .any(|&item| is_fields_trait(self.db, (item.file(self.db), item.name(self.db))))
    }

    /// Whether every field of `class` is one `from_texts` reads and `argparse` maps, reporting
    /// each that is not.
    fn fields_convert(&mut self, class: NodeId) -> bool {
        let statements: Vec<NodeId> = self
            .tree
            .children_with(class, Role::Body)
            .filter(|&statement| self.tree.kind(statement) == SyntaxKind::AnnotatedAssign)
            .collect();
        let mut fine = true;
        let mut positional_list: Option<String> = None;
        let mut flags: Vec<(String, String)> = Vec::new();
        for statement in statements {
            let (Some(target), Some(annotation)) = (
                self.tree.child(statement, Role::Target),
                self.tree.child(statement, Role::Annotation),
            ) else {
                continue;
            };
            let name = self.tree.text(target, self.text).to_owned();
            let written = self.tree.text(annotation, self.text).to_owned();
            let default = self.tree.child(statement, Role::Value);
            let defaulted = default.is_some();
            let Some(reading) = field_reading(&written) else {
                let message = format!(
                    "the field `{name}` has type `{written}`, which `from_texts` cannot convert"
                );
                self.error(
                    annotation,
                    &message,
                    "not a built-in type",
                    Some(
                        "a struct that names `Fields` holds `str`, `bool`, integers, floats, and \
                         `T | None` or `list[T]` of one; other types come later (decision 0096)",
                    ),
                );
                fine = false;
                continue;
            };
            if reading.scalar == "bool" && reading.shape == FieldShape::One && !defaulted {
                let hint = format!(
                    "give it `= False` for a `--{flag}` flag that turns it on, or `= True` for \
                     `--no-{flag}` that turns it off",
                    flag = name.replace('_', "-")
                );
                self.error(
                    statement,
                    "a `bool` field read from the command line needs a default",
                    "no default",
                    Some(&hint),
                );
                fine = false;
            }
            if let Some(default) = default {
                let turns_off = reading.scalar == "bool"
                    && reading.shape == FieldShape::One
                    && self.tree.text(default, self.text) == "True";
                let flag = option_flag(&name, turns_off);
                fine &= self.flag_is_free(statement, &flag, &flags);
                flags.push((flag, name.clone()));
            }
            if reading.shape == FieldShape::List && !defaulted {
                if let Some(first) = &positional_list {
                    let hint = format!(
                        "`{first}` already takes every value left over; give `{name}` a \
                         default, such as `= []`, to make it an option `--{}`",
                        name.replace('_', "-")
                    );
                    self.error(
                        statement,
                        "only one list field may be a positional argument",
                        "second list without a default",
                        Some(&hint),
                    );
                    fine = false;
                } else {
                    positional_list = Some(name);
                }
            }
        }
        fine
    }

    /// Whether no earlier field has the option `flag` of the field at `statement`, reporting the
    /// field if one has, or if it is the `--help` of every tool. Each earlier option in `flags`
    /// is its flag and its field's name. Python's `add_argument` raises for the same two.
    fn flag_is_free(&mut self, statement: NodeId, flag: &str, flags: &[(String, String)]) -> bool {
        let earlier = flags.iter().find(|(taken, _)| taken == flag);
        let (message, label) = if flag == "--help" {
            (
                "an option field cannot be named `help`".to_owned(),
                "`--help` prints the tool's help".to_owned(),
            )
        } else if let Some((_, first)) = earlier {
            (
                format!("two fields are both the option `{flag}`"),
                format!("the flag `{first}` already has"),
            )
        } else {
            return true;
        };
        self.error(statement, &message, &label, Some("rename the field"));
        false
    }
}

/// The option `argparse` gives a field with a default: `--no-clip` for a `bool` named `clip`
/// that `turns_off` when the flag is given, and `--sky-radius` for any other, `sky_radius`.
fn option_flag(name: &str, turns_off: bool) -> String {
    let prefix = if turns_off { "--no-" } else { "--" };
    format!("{prefix}{}", name.replace('_', "-"))
}

#[cfg(test)]
mod tests {
    use super::{FieldShape, field_reading};

    #[test]
    fn built_in_types_and_their_shapes_are_read() {
        let read = |text: &str| field_reading(text).map(|found| (found.scalar, found.shape));
        assert_eq!(read("str"), Some(("str", FieldShape::One)));
        assert_eq!(read("float"), Some(("f64", FieldShape::One)));
        assert_eq!(read("None | u8"), Some(("u8", FieldShape::Optional)));
        assert_eq!(read("list[ int ]"), Some(("i64", FieldShape::List)));
    }

    #[test]
    fn other_types_are_not_read() {
        for written in [
            "Angle",
            "list[list[str]]",
            "int | str",
            "list[int] | None",
            "Real",
        ] {
            assert_eq!(field_reading(written), None, "{written}");
        }
    }
}

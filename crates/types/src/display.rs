//! Writing a type the way a program spells it, for diagnostics and hovers.

use crate::{Mode, Type, TypeKind};
use database::{Db, File};
use std::fmt;
use syntax::NodeId;

impl<'db> Type<'db> {
    /// A value that writes the type as a program spells it: `Array[f64, 3]`,
    /// `Fixed[f64, (3, 3)]`, `f64 | None`, `Periodic | Dirichlet`, `Callable[[f64], f64]`, or a class's name.
    ///
    /// The database is needed to read class and type parameter names from their files.
    #[must_use]
    pub fn display(self, db: &'db dyn Db) -> Displayed<'db> {
        Displayed { db, ty: self }
    }
}

/// A type ready to write. Created by [`Type::display`].
#[derive(Clone, Copy)]
pub struct Displayed<'db> {
    /// The database the type and its names live in.
    db: &'db dyn Db,
    /// The type to write.
    ty: Type<'db>,
}

impl fmt::Debug for Displayed<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

impl fmt::Display for Displayed<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let db = self.db;
        let show = |ty: Type<'_>| ty.display(db).to_string();
        let list = |types: &[Type<'_>]| types.iter().map(|&ty| show(ty)).collect::<Vec<_>>();
        match self.ty.kind(db) {
            TypeKind::Primitive(primitive) => write!(formatter, "{primitive}"),
            TypeKind::Str => formatter.write_str("str"),
            TypeKind::None => formatter.write_str("None"),
            TypeKind::Tuple(items) => write!(formatter, "tuple[{}]", list(items).join(", ")),
            TypeKind::List(item) => write!(formatter, "list[{}]", show(*item)),
            TypeKind::Dict { key, .. } if self.ty.set_item(db).is_some() => {
                write!(formatter, "set[{}]", show(*key))
            }
            TypeKind::Dict { key, value } => {
                write!(formatter, "dict[{}, {}]", show(*key), show(*value))
            }
            // A generic's `T | None` with `T` fixed to a union is held apart from the union with
            // `None` (roadmap 1.9.314), so it is shown with the union in parentheses.
            TypeKind::Optional(value) if matches!(value.kind(db), TypeKind::Union(_)) => {
                write!(formatter, "({}) | None", show(*value))
            }
            TypeKind::Optional(value) => write!(formatter, "{} | None", show(*value)),
            TypeKind::Union(members) => formatter.write_str(&list(members).join(" | ")),
            TypeKind::Array { element, rank } => {
                write!(formatter, "Array[{}, {rank}]", show(*element))
            }
            TypeKind::DeviceArray { element, rank } => {
                write!(formatter, "DeviceArray[{}, {rank}]", show(*element))
            }
            TypeKind::TextArray => formatter.write_str("Array[str, 1]"),
            TypeKind::OptionalArray(element) => {
                write!(formatter, "Array[{} | None, 1]", show(*element))
            }
            TypeKind::Fixed { element, shape } => {
                write!(formatter, "Fixed[{}, {shape}]", show(*element))
            }
            TypeKind::DataFrame { row: Some(row), .. } => {
                write!(formatter, "DataFrame[{}]", show(*row))
            }
            TypeKind::DataFrame { columns, row: None } => {
                let columns: Vec<String> = columns
                    .iter()
                    .map(|column| format!("{}: {}", column.name, show(column.element)))
                    .collect();
                write!(formatter, "DataFrame[{}]", columns.join(", "))
            }
            TypeKind::Struct(nominal) | TypeKind::Enum(nominal) => {
                write!(formatter, "{}", name(db, nominal.file, nominal.name))?;
                // A unit is shown as a quantity shows its own, `Position[f64, km]`.
                let shown: Vec<String> = nominal
                    .arguments
                    .iter()
                    .map(|&argument| match argument.kind(db) {
                        TypeKind::Unit(unit) if unit.is_unscaled_number() => "one".to_owned(),
                        TypeKind::Unit(unit) => unit.to_string(),
                        _ => show(argument),
                    })
                    .collect();
                arguments(formatter, &shown)
            }
            TypeKind::Callable {
                parameters,
                modes,
                returns,
            } => {
                let parameters: Vec<String> = parameters
                    .iter()
                    .zip(modes)
                    .map(|(&parameter, mode)| match mode {
                        Mode::Borrow => show(parameter),
                        Mode::InOut => format!("InOut[{}]", show(parameter)),
                        Mode::Owned => format!("Owned[{}]", show(parameter)),
                    })
                    .collect();
                write!(
                    formatter,
                    "Callable[[{}], {}]",
                    parameters.join(", "),
                    show(*returns)
                )
            }
            TypeKind::Function { callable, .. } => write!(formatter, "{}", show(*callable)),
            TypeKind::Standard(standard) => formatter.write_str(standard.name()),
            TypeKind::Fallible { value, errors } => {
                write!(
                    formatter,
                    "Raises[{}, {}]",
                    show(*value),
                    list(errors).join(" | ")
                )
            }
            TypeKind::Parameter { file, name: node } => formatter.write_str(name(db, *file, *node)),
            TypeKind::Unpacked(pack) => write!(formatter, "*{}", pack.display(db)),
            TypeKind::Unit(unit) => write!(formatter, "Unit[{unit}]"),
            TypeKind::Quantity { value, unit } => {
                write!(formatter, "Quantity[{}, {unit}]", show(*value))
            }
            TypeKind::Unknown => formatter.write_str("unknown"),
        }
    }
}

/// Writes `[A, B]` after a generic class's name, or nothing when there are no arguments.
fn arguments(formatter: &mut fmt::Formatter<'_>, arguments: &[String]) -> fmt::Result {
    if arguments.is_empty() {
        Ok(())
    } else {
        write!(formatter, "[{}]", arguments.join(", "))
    }
}

/// The text of the `Name` node `node` in `file`.
fn name(db: &dyn Db, file: File, node: NodeId) -> &str {
    db.parse(file).tree().text(node, file.source(db).text())
}

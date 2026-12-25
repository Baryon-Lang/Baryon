//! Units a generic class or function leaves open (decision 0124, roadmap 3.35.12): the
//! `U` of `class Position[V, U: Unit]`, a type parameter that stands for a unit.
//!
//! ```text
//! class Position[V, U: Unit](Struct, Copy):
//!     x: Quantity[V, U]
//! ```
//!
//! The bound `Unit`, or `u.Unit`, marks it. Such a parameter is written only where a unit is:
//! the unit of a `Quantity`, alone or in a product such as `U ** 2`, and the type argument of
//! another class's unit parameter. Inside the definition it is an [`OpenUnit`] in the unit's
//! type; as a type argument it is the parameter itself, `Position[V, U]`, or a
//! [`TypeKind::Unit`] once it is known or part of a product, `Position[V, U ** 2]`.
//! [`as_argument`] keeps that one way, so that equal types stay equal.
//!
//! Units are erased before machine code is made (decision 0078), so one compiled
//! `Position[f64, ...]` serves every unit.

use crate::body::relations;
use crate::lower::Lowerer;
use crate::outline::outline;
use crate::traits::{self, Trait};
use crate::written_bounds::Bounds;
use database::File;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Item, OpenUnit, Type, TypeDb, TypeKind, Unit};

/// The module whose `Unit` marks a unit parameter.
const MODULE: &str = "astrobaryon.units";

/// Whether `bound`, written after a type parameter in `file`, is `Unit`: the built-in name, as
/// `Quantity` is one, or that of `astrobaryon.units`, `u.Unit`. A `Unit` the program declares or
/// imports from elsewhere, such as a trait of its own, is not.
///
/// This is read from the syntax alone, since whether a struct copies must not wait on the
/// resolution of names (the `copy_types` module).
///
/// Cost: one look at the file's top-level imports for a bound called `Unit`, and none for another.
pub(crate) fn is_unit_bound(db: &dyn TypeDb, file: File, bound: NodeId) -> bool {
    let tree = db.parse(file).tree();
    let text = file.source(db).text();
    match tree.kind(bound) {
        SyntaxKind::Name => {
            tree.text(bound, text) == "Unit"
                && outline(db, file)
                    .entries()
                    .iter()
                    .all(|entry| entry.class.is_some() || tree.text(entry.name, text) != "Unit")
                && imported(tree, text, "Unit").is_none_or(|path| path == "astrobaryon.units.Unit")
        }
        SyntaxKind::Attribute => {
            let (Some(value), Some(name)) = (
                tree.child(bound, Role::Value),
                tree.child(bound, Role::Attribute),
            ) else {
                return false;
            };
            tree.text(name, text) == "Unit"
                && (tree.text(value, text) == MODULE
                    || imported(tree, text, tree.text(value, text))
                        .is_some_and(|path| path == MODULE))
        }
        _ => false,
    }
}

/// The dotted path of what the last top-level import that binds `name` brings:
/// `astrobaryon.units` for `u` after `from astrobaryon import units as u`.
fn imported(tree: &SyntaxTree, text: &str, name: &str) -> Option<String> {
    let mut found = None;
    for statement in tree.children(tree.root()) {
        let module = match tree.kind(statement) {
            SyntaxKind::Import => None,
            SyntaxKind::ImportFrom => tree.child(statement, Role::Module),
            _ => continue,
        };
        for alias in tree.children_with(statement, Role::Item) {
            let Some(brought) = tree.child(alias, Role::Name) else {
                continue;
            };
            let bound = tree.child(alias, Role::Alias).unwrap_or(brought);
            if tree.text(bound, text) == name {
                let brought = tree.text(brought, text);
                found = Some(module.map_or_else(
                    || brought.to_owned(),
                    |module| format!("{}.{brought}", tree.text(module, text)),
                ));
            }
        }
    }
    found
}

/// The `Name` nodes of the type parameters of `definition`, in `file`, that stand for units.
pub(crate) fn unit_parameters(db: &dyn TypeDb, file: File, definition: NodeId) -> Vec<NodeId> {
    let tree = db.parse(file).tree();
    tree.child(definition, Role::TypeParameters)
        .into_iter()
        .flat_map(|parameters| tree.children_with(parameters, Role::Item))
        .filter(|&variable| {
            tree.child(variable, Role::Bound)
                .is_some_and(|bound| is_unit_bound(db, file, bound))
        })
        .filter_map(|variable| tree.child(variable, Role::Name))
        .collect()
}

/// `unit` as a type argument: the parameter itself when it is one unit parameter and nothing
/// else, as a class's own `U` is in its `Self`, and the unit otherwise.
pub(crate) fn as_argument(db: &dyn TypeDb, unit: Unit) -> Type<'_> {
    let kind = match unit.as_open() {
        Some(parameter) => TypeKind::Parameter {
            file: parameter.file(),
            name: parameter.name(),
        },
        None => TypeKind::Unit(unit),
    };
    Type::new(db, kind)
}

/// The unit the type argument `ty` of a unit parameter is: the inverse of [`as_argument`].
/// `None` for a type that is no unit, which only a type with an error already reported is.
pub(crate) fn of_argument<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> Option<Unit> {
    match ty.kind(db) {
        TypeKind::Unit(unit) => Some(unit.clone()),
        TypeKind::Parameter { file, name } => Some(open(db, *file, *name)),
        _ => None,
    }
}

/// The unit the parameter whose `Name` node is `name` in `file` stands for.
pub(crate) fn open(db: &dyn TypeDb, file: File, name: NodeId) -> Unit {
    let text = db.parse(file).tree().text(name, file.source(db).text());
    Unit::open(OpenUnit::new(file, name, text))
}

/// The unit parameters in `unit`, each as the type it is as a type argument.
pub(crate) fn open_in<'db>(db: &'db dyn TypeDb, unit: &Unit) -> impl Iterator<Item = Type<'db>> {
    unit.open_factors().iter().map(|(parameter, _)| {
        let (file, name) = (parameter.file(), parameter.name());
        Type::new(db, TypeKind::Parameter { file, name })
    })
}

/// `unit` with each of the type parameters `parameters`, declared in `file`, replaced by the unit
/// in `arguments`. `None` when one was given no unit, after an error, or when the result leaves
/// the range units are kept in.
pub(crate) fn substituted<'db>(
    db: &'db dyn TypeDb,
    unit: &Unit,
    file: File,
    parameters: &[NodeId],
    arguments: &[Type<'db>],
) -> Option<Unit> {
    if !unit.is_open() {
        return Some(unit.clone());
    }
    let given = |parameter: &OpenUnit| {
        let place = parameters
            .iter()
            .position(|&name| parameter.file() == file && parameter.name() == name)?;
        arguments.get(place).copied()
    };
    let unknown = unit.open_factors().iter().any(|(parameter, _)| {
        given(parameter).is_some_and(|argument| of_argument(db, argument).is_none())
    });
    if unknown {
        return None;
    }
    unit.with_open(|parameter| of_argument(db, given(parameter)?))
}

impl<'db> Lowerer<'db> {
    /// The unit the type parameter whose `Name` node is `binding` stands for, written at `node`
    /// where a unit is. One without the bound `Unit` is reported.
    pub(crate) fn parameter_unit(&mut self, node: NodeId, binding: NodeId) -> Option<Unit> {
        if !self.unit_parameters.contains(&binding) {
            let name = self.tree.text(binding, self.text);
            let message = format!("`{name}` stands for a type here, not for a unit");
            let hint = format!("mark it where it is declared: `{name}: Unit`");
            self.error(node, &message, "not a unit", Some(&hint));
            return None;
        }
        of_argument(self.db, self.type_parameter(binding))
    }

    /// The type arguments `arguments` of a class whose `statement`, in `file`, declares its type
    /// parameters: a unit where the parameter stands for one, and a type elsewhere.
    pub(crate) fn class_arguments(
        &mut self,
        file: File,
        statement: NodeId,
        parameters: &[NodeId],
        arguments: &[NodeId],
    ) -> Vec<Type<'db>> {
        let units = unit_parameters(self.db, file, statement);
        arguments
            .iter()
            .enumerate()
            .map(|(index, &argument)| {
                let stands_for_unit = parameters
                    .get(index)
                    .is_some_and(|parameter| units.contains(parameter));
                if !stands_for_unit {
                    return self.lower(argument);
                }
                self.written_unit(argument)
                    .map_or_else(|| self.unknown(), |unit| as_argument(self.db, unit))
            })
            .collect()
    }

    /// Reports the class `written` at `node`, declared at `class` in `file`, when a field of it
    /// cannot be a quantity with the type arguments `arguments` given for `parameters`: `V` in
    /// `Quantity[V, U]` is a `str`, or the power of a unit is out of range. Only a class with a unit
    /// parameter is looked at, and only where [`written_bounds`](Self::written_bounds) checks.
    pub(crate) fn quantity_fields(
        &mut self,
        node: NodeId,
        written: &str,
        (file, class): (File, NodeId),
        parameters: &[NodeId],
        arguments: &[Type<'db>],
    ) {
        let unknown = arguments
            .iter()
            .any(|&argument| relations::is_unknown(self.db, argument));
        let statement = outline(self.db, file)
            .get(class)
            .map(|entry| entry.statement);
        if matches!(self.bounds, Bounds::Unchecked)
            || unknown
            || statement.is_none_or(|at| unit_parameters(self.db, file, at).is_empty())
        {
            return;
        }
        let item = Item::new(self.db, self.package, file, class);
        let Declaration::Struct { fields, .. } = &self.db.declaration(item).declaration else {
            return;
        };
        for field in fields {
            if relations::is_unknown(self.db, field.ty) {
                continue;
            }
            let ty = relations::substitute(self.db, field.ty, file, parameters, arguments);
            let message = match ty.kind(self.db) {
                TypeKind::Quantity { value, .. }
                    if !crate::units::holds_floats(self.db, *value)
                        && !relations::is_open(self.db, *value) =>
                {
                    format!(
                        "the field `{}` of `{written}` is a quantity, whose values are floats, found \
                         `{}`",
                        field.name,
                        value.display(self.db)
                    )
                }
                _ if relations::is_unknown(self.db, ty) => format!(
                    "the unit of the field `{}` of `{written}` cannot be computed here",
                    field.name
                ),
                _ => continue,
            };
            self.error(
                node,
                &message,
                "not possible with these type arguments",
                None,
            );
            self.collect_bound();
            return;
        }
    }

    /// The unit written at `node`, where only a unit may stand. Anything else is reported.
    pub(crate) fn written_unit(&mut self, node: NodeId) -> Option<Unit> {
        let reported = self.diagnostics.len();
        let unit = self.unit(node);
        if unit.is_none() && self.diagnostics.len() == reported && !self.is_undefined(node) {
            self.error(
                node,
                "expected a unit",
                "not a unit",
                Some("a unit is a constant such as `u.km`, or a product such as `u.km / u.s`"),
            );
        }
        unit
    }

    /// Whether `node` is a name that resolves to nothing, which name resolution has reported.
    fn is_undefined(&self, node: NodeId) -> bool {
        matches!(
            self.tree.kind(node),
            SyntaxKind::Name | SyntaxKind::Attribute
        ) && self.definition(node).is_none()
    }

    /// Whether the type arguments of the struct `ty` name a unit parameter.
    pub(crate) fn names_unit_parameter(&self, ty: Type<'db>) -> bool {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return false;
        };
        nominal
            .arguments
            .iter()
            .any(|argument| match argument.kind(self.db) {
                TypeKind::Unit(unit) => unit.is_open(),
                TypeKind::Parameter { file, name } => {
                    traits::bound(self.db, self.package, *file, *name) == Some(Trait::Unit)
                }
                _ => false,
            })
    }

    /// Reports the unit parameter `name`, written at `node` where a type is.
    pub(crate) fn unit_as_type(&mut self, node: NodeId, name: &str) -> Type<'db> {
        let message = format!("`{name}` is a unit, not a type");
        let hint = format!("a number in that unit is a `Quantity[f64, {name}]`");
        self.error(node, &message, "expected a type", Some(&hint))
    }
}

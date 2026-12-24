//! `Quantity(value, unit)` and `def_unit(name, unit)` written in a function's body, `AstroPy`'s
//! `u.Quantity(5.0, u.km)` and `u.def_unit("kmph", u.km / u.h)` (roadmap 3.35.3).
//!
//! `Quantity(value, unit)` is `value * unit` for numbers, and `value.to(unit)` for a quantity, so
//! each is one [`UnitStep`](types::UnitStep) that lowering already builds. `def_unit` is a type
//! and no value, as `u.km / u.h` is.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::units::Side;
use database::Definition;
use syntax::{NodeId, SyntaxKind};
use types::{Type, TypeKind, Unit};

impl<'db> Body<'db> {
    /// The type of the call `node`, `Quantity(value, unit)` or `Quantity(value, unit=unit)`: the
    /// number, or a new array of the numbers, `value` with that unit, whole numbers made floats
    /// as `AstroPy` makes them; or the quantity `value` converted to it. With no unit, a number
    /// has the plain number one and a quantity keeps its own. Reports anything else.
    pub(in super::super) fn quantity_call(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
    ) -> Type<'db> {
        let unit = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            (&[value], &[]) => Some((value, None)),
            (&[value, unit], &[]) => Some((value, Some(unit))),
            (&[value], &[(keyword, unit)]) if self.tree.text(keyword, self.text) == "unit" => {
                Some((value, Some(unit)))
            }
            _ => None,
        };
        let Some((value, unit)) = unit else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`Quantity` takes a value and its unit",
                "wrong arguments",
                Some("for example `Quantity(5.0, u.km)`, which is `5.0 * u.km`"),
            );
        };
        let found = self.expression(value, None);
        let target = match unit {
            Some(unit) => match self.unit_argument(unit, "Quantity") {
                Some(unit) => Some(unit),
                None => return self.lowerer.unknown(),
            },
            None => None,
        };
        match self.side(found) {
            Side::Quantity(_, held) => {
                let target = target.unwrap_or_else(|| held.clone());
                if held.conversion_factor(&target).is_err() {
                    self.different_kinds(node, &held, &target);
                    return self.lowerer.unknown();
                }
                self.in_unit(node, (value, found), &held, target)
            }
            Side::Number => {
                let target = target.unwrap_or_else(Unit::number);
                let number = self.number_in(node, value, &target, &target, Some(found));
                if matches!(number.kind(self.db), TypeKind::Unknown) {
                    return number;
                }
                self.quantity(number, target)
            }
            _ if matches!(found.kind(self.db), TypeKind::Unknown) => found,
            _ => {
                let message = format!(
                    "`Quantity` takes a number, an array of numbers or a quantity, found `{}`",
                    self.show(found)
                );
                let hint = match found.kind(self.db) {
                    TypeKind::List(_) => "make the list an array: `Array([1.0, 2.0]) * u.km`",
                    TypeKind::Str => {
                        "units are known when the program is compiled: `15.0 * u.m / u.s`"
                    }
                    _ => "for example `Quantity(5.0, u.km)`, which is `5.0 * u.km`",
                };
                self.lowerer
                    .error(value, &message, "not a number", Some(hint))
            }
        }
    }

    /// The type of the call `node`, `def_unit(name, unit)` in a function's body: the unit it
    /// names, as at a module's top level. The unit may be made of constants and of the
    /// function's own variables that hold units.
    pub(in super::super) fn unit_defined_here(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
    ) -> Type<'db> {
        for &argument in &arguments.positional {
            self.units_named_in(argument);
        }
        let reported = self.lowerer.diagnostics.len();
        match self.lowerer.defined_unit(node) {
            Some(unit) => Type::new(self.db, TypeKind::Unit(unit)),
            None if self.lowerer.diagnostics.len() != reported => self.lowerer.unknown(),
            None => self.lowerer.error(
                node,
                "`def_unit` takes a name and the unit it stands for",
                "not a unit",
                Some("for example `def_unit(\"furlong\", 201.168 * u.m)`"),
            ),
        }
    }

    /// Tells the constant evaluator the unit each variable named in `node` holds.
    fn units_named_in(&mut self, node: NodeId) {
        if self.tree.kind(node) == SyntaxKind::Name
            && let Some(&Definition::Local(binding)) = self.lowerer.definition(node)
            && let Some(TypeKind::Unit(unit)) = self.locals.get(&binding).map(|ty| ty.kind(self.db))
        {
            self.lowerer.local_units.insert(binding, unit.clone());
        }
        for child in self.tree.children(node).collect::<Vec<_>>() {
            self.units_named_in(child);
        }
    }
}

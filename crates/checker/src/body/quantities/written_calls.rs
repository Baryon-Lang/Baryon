//! `Quantity(value, unit)` and `def_unit(name, unit)` written in a function's body, `AstroPy`'s
//! `u.Quantity(5.0, u.km)` and `u.def_unit("kmph", u.km / u.h)` (roadmap 3.35.3).
//!
//! `Quantity(value, unit)` is `value * unit` for numbers, and `value.to(unit)` for a quantity, so
//! each is one [`UnitStep`] that lowering already builds. `def_unit` is a type
//! and no value, as `u.km / u.h` is.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::operator_methods::Operand;
use super::super::units::Side;
use database::Definition;
use syntax::{NodeId, SyntaxKind};
use types::{Conversion, Key, Type, TypeKind, Unit, UnitStep};

/// Whether `name` is a built-in name whose call makes a quantity or a unit.
pub(in super::super) fn makes_unit(name: &str) -> bool {
    matches!(
        name,
        "Quantity" | "Unit" | "def_unit" | "Magnitude" | "Dex" | "Decibel" | "LogQuantity"
    )
}

impl<'db> Body<'db> {
    /// The type of the call `node` of `name`, one of the names [`makes_unit`] knows.
    pub(in super::super) fn unit_made(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        match name {
            "Quantity" => self.quantity_call(node, arguments),
            "Unit" => self.unit_called(node, arguments),
            "def_unit" => self.unit_defined_here(node, arguments),
            class => self.magnitude_call(node, class, arguments),
        }
    }

    /// The type of the call `node`, `Quantity(value, unit)` or `Quantity(value, unit=unit)`: the
    /// number, or a new array of the numbers, `value` with that unit, whole numbers made floats
    /// as `AstroPy` makes them; or the quantity `value` converted to it. A list is the array of its
    /// numbers, or of its quantities in the first one's unit. With no unit, a number
    /// has the plain number one and a quantity keeps its own. Reports anything else.
    fn quantity_call(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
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
        let found = self.listed_numbers(value);
        let text = self.tree.kind(value) == SyntaxKind::StringLiteral;
        let written = text.then(|| self.lowerer.quantity_in_text(value));
        let target = match unit {
            Some(unit) => match self.unit_argument(unit, "Quantity") {
                Some(unit) => Some(unit),
                None => return self.lowerer.unknown(),
            },
            None => None,
        };
        if let Some(read) = written {
            let Some((number, held)) = read else {
                return self.lowerer.unknown();
            };
            let target = target.unwrap_or_else(|| held.clone());
            return self.text_quantity(node, value, (number, &held), target);
        }
        if let Some((array, held)) = self.listed_quantities((value, found)) {
            // Numbers have no unit until they are given one, where quantities keep theirs.
            let plain = held == Unit::number();
            let target = target.unwrap_or_else(|| held.clone());
            let held = if plain { target.clone() } else { held };
            return self.list_in_unit(node, (value, array), &held, target);
        }
        match self.side(found) {
            Side::Quantity(_, held) => {
                let target = target.unwrap_or_else(|| held.clone());
                self.quantity_in(node, (value, found), &held, target)
            }
            Side::Number => {
                self.number_with_unit(node, value, target.unwrap_or_else(Unit::number), found)
            }
            _ if matches!(found.kind(self.db), TypeKind::Unknown) => found,
            _ => {
                let message = format!(
                    "`Quantity` takes a number, an array of numbers or a quantity, found `{}`",
                    self.show(found)
                );
                let hint = match found.kind(self.db) {
                    TypeKind::Str => {
                        "a unit is known when the program is compiled: write the text out here, \
                         `\"15 m / s\"`, or give the number a unit, `15.0 * u.m / u.s`"
                    }
                    _ => "for example `Quantity(5.0, u.km)`, which is `5.0 * u.km`",
                };
                self.lowerer
                    .error(value, &message, "not a number", Some(hint))
            }
        }
    }

    /// The type of the call `node`, the array `value` of the numbers or quantities a list holds, in
    /// `held`, converted to `target`.
    pub(super) fn list_in_unit(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        held: &Unit,
        target: Unit,
    ) -> Type<'db> {
        let Ok(conversion) = held.conversion(&target) else {
            self.different_kinds(node, held, &target);
            return self.lowerer.unknown();
        };
        self.unit_read(node, value.0, conversion);
        self.quantity_type(node, value.1, Some(target))
    }

    /// The type of the call `node`, the plain number or array `value` of type `found` with the unit
    /// `target`.
    pub(super) fn number_with_unit(
        &mut self,
        node: NodeId,
        value: NodeId,
        target: Unit,
        found: Type<'db>,
    ) -> Type<'db> {
        let number = self.number_in(node, value, &target, &target, Some(found));
        if matches!(number.kind(self.db), TypeKind::Unknown) {
            return number;
        }
        self.quantity(number, target)
    }

    /// The type of the unit argument `node`: a string literal is the unit it writes, as
    /// `u.Unit(text)` is, and any other text is reported. A literal's type is then the unit, so
    /// lowering reads it as it reads `u.km`.
    pub(in super::super) fn unit_or_text(&mut self, node: NodeId) -> Type<'db> {
        let found = self.expression(node, None);
        if !matches!(found.kind(self.db), TypeKind::Str) {
            return found;
        }
        if self.tree.kind(node) != SyntaxKind::StringLiteral {
            self.lowerer.unit_text_unknown(node);
            return self.lowerer.unknown();
        }
        let ty = match self.lowerer.text_unit(node) {
            Some(unit) => Type::new(self.db, TypeKind::Unit(unit)),
            None => self.lowerer.unknown(),
        };
        self.typed.expressions.insert(Key(node), ty);
        ty
    }

    /// The type of the call `node`, `Unit("km / s")`: the unit the text writes.
    fn unit_called(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        self.untyped(arguments);
        match self.lowerer.unit_from_text(node) {
            Some(unit) => Type::new(self.db, TypeKind::Unit(unit)),
            None => self.lowerer.unknown(),
        }
    }

    /// The type of the call `node`, `Quantity("3 km / s")`, whose text `value` is `number` in
    /// `held`: a quantity in `target`. The text becomes the number one, as a unit is, and the
    /// call's step multiplies it by the quantity's number.
    fn text_quantity(
        &mut self,
        node: NodeId,
        value: NodeId,
        (number, held): (f64, &Unit),
        target: Unit,
    ) -> Type<'db> {
        let Ok(conversion) = held.conversion(&target) else {
            self.different_kinds(node, held, &target);
            return self.lowerer.unknown();
        };
        let one = Type::new(self.db, TypeKind::Unit(held.clone()));
        self.typed.expressions.insert(Key(value), one);
        self.typed.units.insert(
            Key(node),
            UnitStep {
                inner: Some(Key(value)),
                conversion: Some(Conversion::scale(conversion.apply(number))),
            },
        );
        self.quantity(self.unit_number(), target)
    }

    /// The type of the call `node`, `def_unit(name, unit)` in a function's body: the unit it
    /// names, as at a module's top level. The unit may be made of constants and of the
    /// function's own variables that hold units.
    fn unit_defined_here(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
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

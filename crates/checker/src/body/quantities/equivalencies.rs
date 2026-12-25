//! `q.to(unit, equivalencies=e)` and `q.to_value(unit, equivalencies=e)`: a conversion
//! through `AstroPy`'s unit equivalencies, checked when the program runs (decision 0094).
//!
//! With `equivalencies=`, any target unit compiles: the kinds of the two units need not match,
//! since a pair of `e` may join them, as `u.spectral()` joins a wavelength and a frequency.
//! The checker checks that `unit` is a unit, that `e` is the library's `Equivalencies` and that
//! the quantity holds one `f64` or an `Array[f64, 1]`, and records the call as the built-in
//! `Quantity.equivalent` with the quantity, the unit and `e` as its arguments. Lowering calls
//! the library's `converted` or `converted_many` with both units' scales, irreducible units
//! and names, which it reads from the types. The call can fail with the library's
//! `UnitConversionError`, `AstroPy`'s error when no pair joins the units, so it needs a `try` or
//! a `Raises` that lists it, as any call that can fail does.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::operator_methods::Operand;
use syntax::NodeId;
use types::{BaseUnit, Call, Callee, Dimension, Float, Key, Primitive, Type, TypeKind, Unit};

/// The library file that defines `Equivalencies` and `UnitConversionError`.
const LIBRARY_FILE: &str = "astrobaryon_units_equivalencies";

impl<'db> Body<'db> {
    /// The type of the call `node`, `value.to(...)` or `value.to_value(...)` as `name` says, when
    /// `value` is a quantity of type `base`: a conversion through equivalencies when the call
    /// passes `equivalencies=`, by name or second, else a conversion checked here (decision 0078).
    /// `None` for any other method or receiver, which the caller types.
    pub(in super::super) fn quantity_to(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if self.quantity_parts(value.1).is_none() || !matches!(name, "to" | "to_value") {
            return None;
        }
        let through = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            // `q.to(unit, u.parallax())`, the second argument as `AstroPy` also takes it.
            (&[unit, given], &[]) => Some((unit, given)),
            (&[unit], &[(keyword, given)])
                if self.tree.text(keyword, self.text) == "equivalencies" =>
            {
                Some((unit, given))
            }
            _ => None,
        };
        if let Some((unit, given)) = through {
            return Some(self.equivalent_conversion(node, value, name, unit, given));
        }
        let target = if let (&[unit], true) = (
            arguments.positional.as_slice(),
            arguments.keywords.is_empty(),
        ) {
            Some((unit, self.unit_or_text(unit)))
        } else {
            self.untyped(arguments);
            None
        };
        self.quantity_conversion(node, value, name, target)
    }

    /// The type of the call `node`, `value.to(unit, equivalencies=given)` or
    /// `value.to_value(...)` as `name` says, on a quantity: the quantity in `unit`, or its
    /// number, in a `Raises` of `UnitConversionError` that the call's expression unwraps;
    /// unknown after an error.
    pub(in super::super) fn equivalent_conversion(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        name: &str,
        unit: NodeId,
        given: NodeId,
    ) -> Type<'db> {
        let Some((number, own_unit)) = self.quantity_parts(value.1) else {
            return self.lowerer.unknown();
        };
        let target = self.unit_or_text(unit);
        let expected = self.library_class_in(LIBRARY_FILE, "Equivalencies");
        let error = self.library_class_in(LIBRARY_FILE, "UnitConversionError");
        let found = self.expression(given, expected);
        let (Some(expected), Some(error)) = (expected, error) else {
            let message = "`Equivalencies` is missing from the standard library";
            return self.lowerer.error(node, message, "cannot be typed", None);
        };
        if matches!(target.kind(self.db), TypeKind::Unknown) {
            return target;
        }
        let TypeKind::Unit(target_unit) = target.kind(self.db) else {
            let message = format!("`{name}` takes the unit to convert to");
            let hint = format!("for example `frequency.{name}(u.nm, equivalencies=u.spectral())`");
            return self
                .lowerer
                .error(unit, &message, "not one unit", Some(&hint));
        };
        let target_unit = target_unit.clone();
        if own_unit.is_open() || target_unit.is_open() {
            self.different_kinds(node, &own_unit, &target_unit);
            return self.lowerer.unknown();
        }
        if own_unit.reference().is_some() || target_unit.reference().is_some() {
            return self.lowerer.error(
                node,
                "`equivalencies=` with a magnitude is not built yet",
                "not built yet",
                Some("convert the magnitude to its flux with `.to(...)` first"),
            );
        }
        if found != expected && !matches!(found.kind(self.db), TypeKind::Unknown) {
            let message = format!(
                "`equivalencies=` takes the `Equivalencies` that `u.spectral()` and its kin give, \
                 not `{}`",
                self.show(found)
            );
            return self
                .lowerer
                .error(given, &message, "not equivalencies", None);
        }
        if !self.converts_through_pairs(number) {
            let message = format!(
                "`{name}` with `equivalencies=` converts a quantity of one `f64` or of an \
                 `Array[f64, 1]`, not of `{}`",
                self.show(number)
            );
            return self.lowerer.error(node, &message, "not built yet", None);
        }
        let call = Call {
            callee: Callee::Builtin("Quantity.equivalent".to_owned()),
            type_arguments: Vec::new(),
            arguments: vec![Some(Key(value.0)), Some(Key(unit)), Some(Key(given))],
        };
        self.typed.calls.insert(Key(node), call);
        let result = if name == "to" {
            self.quantity(number, target_unit)
        } else {
            number
        };
        Type::new(
            self.db,
            TypeKind::Fallible {
                value: result,
                errors: vec![error],
            },
        )
    }

    /// Whether a quantity holding `number` converts through the library's pairs: one `f64`
    /// or an `Array[f64, 1]`. An array of `f32` does not: the library's function reads 8-byte
    /// elements, so passing it one would read past the array's end (issue #1770).
    fn converts_through_pairs(&self, number: Type<'db>) -> bool {
        let one = match number.kind(self.db) {
            TypeKind::Array { rank: 1, element } => *element,
            _ => number,
        };
        one == Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)))
    }
}

/// Whether `unit` measures a length, a frequency or an energy, the three that `u.spectral()` joins
/// for light.
pub(in crate::body) fn measures_light(unit: &Unit) -> bool {
    let [metre, second, kilogram] =
        [BaseUnit::Metre, BaseUnit::Second, BaseUnit::Kilogram].map(Dimension::base);
    let speed = metre.divide(&second);
    let frequency = speed.and_then(|speed| speed.divide(&metre));
    let energy = speed
        .and_then(|speed| speed.multiply(&speed))
        .and_then(|square| square.multiply(&kilogram));
    let found = Some(unit.decomposed().dimension());
    [Some(metre), frequency, energy].contains(&found)
}

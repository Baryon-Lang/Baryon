//! Magnitudes and the other logarithms with a reference, `20.0 * u.ABmag` (decision 0119, roadmap
//! 4.2.3.5): how they are made, added and scaled, and what they refuse.
//!
//! A value `x` in `mag(R)` stands for the flux `R * 10 ** (-0.4 * x)`, so adding two values
//! multiplies their references and scaling one by `k` raises its reference to `k`, as `AstroPy`
//! has it. What the numbers themselves do is plain arithmetic, so a magnitude plus an extinction
//! costs one addition. A plain magnitude, dex or decibel, which has no reference, follows the rules
//! of any other unit (the `units` module) but where it meets one with a reference.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::operator_methods::Operand;
use super::super::units::Side;
use syntax::{NodeId, Operator};
use types::{Exponent, Type, TypeKind, Unit, Value};

/// Why a magnitude times a number needs one the compiler knows.
const KNOWN_FACTOR: &str = "the reference is raised to the factor, so it must be a literal or a `Final`, whole or a \
     simple fraction; scale the number alone with `.value`";

/// What sets `unit` and `target` apart when one has a reference, `mag(AB)` and `mag(ST)`: what each
/// is counted from. `None` when neither has one.
pub(in super::super) fn references_apart(unit: &Unit, target: &Unit) -> Option<String> {
    unit.reference().or(target.reference())?;
    let shown = |unit: &Unit| match unit.reference() {
        Some(reference) => format!("`{unit}` is counted from `{reference}`"),
        None if unit.is_logarithmic() => format!("`{unit}` has no reference"),
        None => format!("`{unit}` reduces to `{}`", unit.decomposed()),
    };
    Some(format!("{}, and {}", shown(unit), shown(target)))
}

impl<'db> Body<'db> {
    /// The type of the call `node` of the unit `function`, `u.mag(u.ct / u.s)`: the logarithm with
    /// that reference, or the plain unit when it is given none.
    pub(in super::super) fn unit_with_reference(
        &mut self,
        node: NodeId,
        function: &Unit,
        arguments: &Arguments,
    ) -> Type<'db> {
        let reference = match (
            arguments.positional.as_slice(),
            arguments.keywords.is_empty(),
        ) {
            (&[], true) => Unit::number(),
            (&[reference], true) => match self.unit_argument(reference, "mag") {
                Some(reference) => reference,
                None => return self.lowerer.unknown(),
            },
            _ => {
                self.untyped(arguments);
                return self.lowerer.reference_refused(node, function, None);
            }
        };
        match function.logarithm_of(&reference) {
            Some(unit) => Type::new(self.db, TypeKind::Unit(unit)),
            None => self
                .lowerer
                .reference_refused(node, function, Some(&reference)),
        }
    }

    /// The type of the call `node` of `class`, `u.Magnitude(flux)`, `u.Dex(...)`,
    /// `u.Decibel(...)` or `u.LogQuantity(...)`: the logarithm of a quantity, counted from its own unit or in the unit
    /// given second, or a number in that unit.
    pub(super) fn magnitude_call(
        &mut self,
        node: NodeId,
        class: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let given = match (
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
        let plain = self.lowerer.logarithm_of_class(class);
        let (Some((value, unit)), Some(plain)) = (given, plain) else {
            self.untyped(arguments);
            let message = format!("`{class}` takes a value and its unit");
            let hint = format!("for example `u.{class}(flux)` or `20.0 * u.ABmag`");
            return self
                .lowerer
                .error(node, &message, "wrong arguments", Some(&hint));
        };
        let found = self.listed_numbers(value);
        let listed = self.listed_quantities((value, found));
        let held = match self.side(found) {
            _ if listed.is_some() => listed
                .as_ref()
                .map(|(_, held)| held.clone())
                .filter(|held| *held != Unit::number()),
            Side::Quantity(_, held) => Some(held),
            Side::Number => None,
            _ if matches!(found.kind(self.db), TypeKind::Unknown) => return found,
            _ => {
                let message = format!(
                    "`{class}` takes a quantity or a number, found `{}`",
                    self.show(found)
                );
                return self.lowerer.error(
                    value,
                    &message,
                    "not a quantity",
                    Some("for example `u.Magnitude(10.0 * u.ct / u.s)`"),
                );
            }
        };
        let target = match unit {
            Some(unit) => match self.unit_argument(unit, "Quantity") {
                Some(target)
                    if target.without_reference() == plain
                        || (class == "LogQuantity" && target.is_logarithmic()) =>
                {
                    target
                }
                Some(target) => {
                    let message = format!("`{class}` is in `{plain}`, not in `{target}`");
                    let hint = format!("write its reference in it, `u.{plain}(u.AB)`");
                    return self
                        .lowerer
                        .error(unit, &message, "another unit", Some(&hint));
                }
                None => return self.lowerer.unknown(),
            },
            None => match &held {
                Some(held) if held.is_logarithmic() => plain
                    .logarithm_of(held.reference().unwrap_or(&Unit::number()))
                    .unwrap_or(plain),
                Some(held) => match plain.logarithm_of(held) {
                    Some(target) => target,
                    None => return self.lowerer.reference_refused(node, &plain, Some(held)),
                },
                None => plain,
            },
        };
        if let Some((array, _)) = listed {
            let held = held.unwrap_or_else(|| target.clone());
            return self.list_in_unit(node, (value, array), &held, target);
        }
        match held {
            Some(held) => self.quantity_in(node, (value, found), &held, target),
            None => self.number_with_unit(node, value, target, found),
        }
    }

    /// The type of `left operator right` at `node` when a logarithm with a reference is among
    /// them; `None` when none is, or for an operation the rules of every unit cover.
    pub(in super::super) fn magnitude_binary(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<Type<'db>> {
        let sides = (self.side(left.1), self.side(right.1));
        let referred = |side: &Side<'db>| match side {
            Side::Unit(unit) | Side::Quantity(_, unit) => unit.reference().is_some(),
            Side::Number | Side::Other => false,
        };
        if !referred(&sides.0) && !referred(&sides.1) {
            return None;
        }
        let scaling = matches!(operator, Operator::Multiply | Operator::Divide);
        let adding = matches!(operator, Operator::Add | Operator::Subtract);
        Some(match sides {
            (Side::Quantity(value, unit), Side::Quantity(other_value, other)) if adding => {
                let values = (value, other_value);
                self.magnitudes_joined(node, operator, (left, right), values, (&unit, &other))
            }
            (Side::Quantity(value, unit), Side::Number) if scaling => {
                let Some(unit) = self.magnitude_scaled(right.0, operator, &unit) else {
                    return Some(self.lowerer.unknown());
                };
                let value = self.combine(node, operator, value, right.1);
                self.quantity_type(node, value, Some(unit))
            }
            (Side::Number, Side::Quantity(value, unit)) if operator == Operator::Multiply => {
                let Some(unit) = self.magnitude_scaled(left.0, operator, &unit) else {
                    return Some(self.lowerer.unknown());
                };
                let value = self.combine(node, operator, left.1, value);
                self.quantity_type(node, value, Some(unit))
            }
            // `20.0 * u.ABmag` and `u.ABmag * 20.0`, a sum with a plain number, which has its own
            // message, and an operand no unit rule knows.
            (Side::Number, Side::Unit(_)) | (Side::Unit(_), Side::Number)
                if operator == Operator::Multiply =>
            {
                return None;
            }
            (Side::Quantity(..), Side::Number) | (Side::Number, Side::Quantity(..)) if adding => {
                return None;
            }
            (Side::Other, _) | (_, Side::Other) => return None,
            _ => {
                let message = format!(
                    "`{}` does not combine `{}` and `{}`",
                    operator.symbol(),
                    self.show(left.1),
                    self.show(right.1)
                );
                self.lowerer.error(
                    node,
                    &message,
                    "a logarithm with a reference",
                    Some(
                        "a magnitude takes `+` and `-` of another, and `*` and `/` of a number; \
                         `.to(...)` makes it the flux it stands for, and `.value` its number",
                    ),
                )
            }
        })
    }

    /// The type of the sum or difference of two quantities, of which one is a logarithm with a
    /// reference: the references multiply or divide, and the right one is first converted to the
    /// logarithm of the left.
    fn magnitudes_joined(
        &mut self,
        node: NodeId,
        operator: Operator,
        (left, right): (Operand<'db>, Operand<'db>),
        values: (Type<'db>, Type<'db>),
        (unit, other): (&Unit, &Unit),
    ) -> Type<'db> {
        if !unit.is_logarithmic() || !other.is_logarithmic() {
            self.different_kinds(node, other, unit);
            return self.lowerer.unknown();
        }
        let joined = if operator == Operator::Add {
            unit.logarithms_added(other)
        } else {
            unit.logarithms_subtracted(other)
        };
        let Some(joined) = joined else {
            return self.unit_out_of_range(node);
        };
        let plain = joined.without_reference();
        let one = Unit::number();
        for (operand, own) in [(left, unit), (right, other)] {
            let target = plain
                .logarithm_of(own.reference().unwrap_or(&one))
                .unwrap_or_else(|| plain.clone());
            if !self.converts(node, operand, own, &target) {
                return self.lowerer.unknown();
            }
        }
        let value = self.combine(node, operator, values.0, values.1);
        self.quantity_type(node, value, Some(joined))
    }

    /// The unit of a value in `unit`, a logarithm with a reference, times or divided by the number
    /// `factor`; `None` after reporting one that the compiler does not know.
    fn magnitude_scaled(
        &mut self,
        factor: NodeId,
        operator: Operator,
        unit: &Unit,
    ) -> Option<Unit> {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a factor past 127 is refused, whatever its last digits"
        )]
        let number = match self.lowerer.evaluate_quietly(factor) {
            Some(Value::Integer(number)) => Some(number as f64),
            Some(Value::Float(bits)) => Some(f64::from_bits(bits)),
            None => None,
        };
        let power = number.and_then(|number| match operator {
            Operator::Divide if number == 0.0 => None,
            Operator::Divide => crate::units::fraction(1.0 / number),
            _ => crate::units::fraction(number),
        });
        let Some(power) = power else {
            let message = format!("a quantity in `{unit}` takes a factor the compiler knows");
            self.lowerer
                .error(factor, &message, "not such a factor", Some(KNOWN_FACTOR));
            return None;
        };
        let scaled = unit.logarithm_times(power);
        if scaled.is_none() {
            self.unit_out_of_range(factor);
        }
        scaled
    }

    /// Reports `name`, an operator, a function or a method, at `node` where it is given a
    /// logarithm with a reference, `unit`, and gives nothing `AstroPy` has a unit for. Returns the
    /// unknown type; `None` when `unit` has no reference.
    pub(in super::super) fn magnitude_refused(
        &mut self,
        node: NodeId,
        name: &str,
        unit: &Unit,
    ) -> Option<Type<'db>> {
        unit.reference()?;
        let message = format!("`{name}` does not take a quantity in `{unit}`");
        Some(self.lowerer.error(
            node,
            &message,
            "a logarithm with a reference",
            Some(
                "take its number with `.value`, the flux it stands for with `.to(...)`, or first a \
                 difference of two, which has no reference",
            ),
        ))
    }

    /// The unit a reduction `name` of an array in `unit`, a logarithm with a reference, gives:
    /// the mean and the extremes are in it, and the spread is a plain magnitude, as in `AstroPy`.
    /// `None` for a method that has none, such as `sum`.
    pub(super) fn magnitude_method_unit(name: &str, unit: &Unit) -> Option<Unit> {
        match name {
            "std" => Some(unit.without_reference()),
            "var" => unit.without_reference().power(Exponent::whole(2)?),
            "sum" | "cumsum" => None,
            _ => Some(unit.clone()),
        }
    }
}

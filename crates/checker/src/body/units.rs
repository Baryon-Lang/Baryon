//! Quantities in the body of a function (decision 0078, roadmap 3.35): a number or an array
//! with a unit in its type, `Quantity[f64, u.km]`, and the arithmetic of units.
//!
//! Units are checked here and leave nothing in the compiled program (point 5). A quantity is
//! stored as its number, and a unit read as a value is the number one, so `5.0 * u.km` is
//! compiled as `5.0 * 1.0` and `a + b` of two quantities as the plain sum. The one thing the
//! rules add to the program is the factor that changes a value's unit, a multiply by a
//! constant, recorded for lowering as a [`UnitStep`]:
//!
//! - `+`, `-` and the comparisons need one kind on both sides and convert the right operand
//!   to the left one's unit (point 3);
//! - `q.to(unit)` and `q.to_value(unit)` convert as written, and `q.value` is the number in
//!   its own unit (point 4);
//! - a quantity given where a type names another unit of its kind, in an annotation, a
//!   parameter, a return type or a struct's field, converts to it (point 4).
//!
//! `*` and `/` multiply and divide units, and `**` takes a power the compiler computes. A
//! plain number and a quantity combine only by `*` and `/`, except a quantity whose unit
//! reduces to a plain number, such as `km / m`: it adds to, subtracts from and compares with a
//! plain number as `AstroPy` does, by first becoming a plain number itself, so `5 km / m + 3`
//! is `5003.0` (roadmap 3.35.1).
//!
//! `%`, `//`, `@` and a power that is itself a quantity are `quantities/operators.rs`. Not built
//! yet, and reported where it is written: a unit divided by a number or a quantity.

use super::operator_methods::Operand;
use super::quantities::equivalencies::measures_light;
use super::quantities::magnitudes::references_apart;
use super::{Body, numbers};
use crate::units::{conversion_unasked, holds_floats};
use syntax::{NodeId, Operator, SyntaxKind};
use types::{Exponent, Float, Key, Primitive, Type, TypeKind, Unit, UnitStep, Value};

/// What an operand is to the unit rules.
pub(super) enum Side<'db> {
    /// A unit read as a value, such as `u.km`.
    Unit(Unit),
    /// A quantity: its value type and its unit.
    Quantity(Type<'db>, Unit),
    /// A plain number or an array of numbers.
    Number,
    /// Anything else, which the unit rules do not combine.
    Other,
}

impl<'db> Body<'db> {
    /// The value type and the unit of `ty` when it is a quantity.
    pub(super) fn quantity_parts(&self, ty: Type<'db>) -> Option<(Type<'db>, Unit)> {
        match ty.kind(self.db) {
            TypeKind::Quantity { value, unit } => Some((*value, unit.clone())),
            _ => None,
        }
    }

    /// A quantity type.
    pub(super) fn quantity(&self, value: Type<'db>, unit: Unit) -> Type<'db> {
        Type::new(self.db, TypeKind::Quantity { value, unit })
    }

    /// What `ty` is to the unit rules.
    pub(super) fn side(&self, ty: Type<'db>) -> Side<'db> {
        match ty.kind(self.db) {
            TypeKind::Unit(unit) => Side::Unit(unit.clone()),
            TypeKind::Quantity { value, unit } => Side::Quantity(*value, unit.clone()),
            TypeKind::Primitive(primitive) if numbers::is_number(*primitive) => Side::Number,
            TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. } => {
                match element.kind(self.db) {
                    TypeKind::Primitive(primitive) if numbers::is_number(*primitive) => {
                        Side::Number
                    }
                    _ => Side::Other,
                }
            }
            _ => Side::Other,
        }
    }

    /// `f64`, the type a unit has as a value in the compiled program.
    pub(super) fn unit_number(&self) -> Type<'db> {
        Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)))
    }

    /// The type of `left op right` at `node` when either operand is a unit or a quantity;
    /// `None` when neither is, so the other operators apply.
    pub(super) fn unit_binary(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<Type<'db>> {
        let own = self.listed_quantity(node, operator, left, right);
        own.or_else(|| self.shifted_into(node, operator, left, right))
            .or_else(|| self.magnitude_binary(node, operator, left, right))
            .or_else(|| self.units_combined(node, operator, left, right))
    }

    /// The type of `left << right` at `node` where `right` is a unit, `AstroPy`'s other spelling of
    /// two things: `q << u.km` is `q.to(u.km)`, and `2.5 << u.m` or an array beside a unit is the
    /// quantity `2.5 * u.m` (roadmap 3.35.19). `None` for any other operator or operands.
    fn shifted_into(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<Type<'db>> {
        let (Operator::LeftShift, Side::Unit(unit)) = (operator, self.side(right.1)) else {
            return None;
        };
        // `q <<= u.km` would give the variable another type.
        if self.tree.kind(node) != SyntaxKind::BinaryOperation {
            return None;
        }
        match self.side(left.1) {
            Side::Quantity(..) => self.quantity_conversion(node, left, "to", Some(right)),
            Side::Number => {
                let number = self.unit_number();
                let value = self.combine(node, Operator::Multiply, left.1, number);
                Some(self.quantity_type(node, value, Some(unit)))
            }
            _ => None,
        }
    }

    /// The type of `left operator right` at `node` by the rules of every unit, as
    /// [`unit_binary`](Self::unit_binary) gives it.
    fn units_combined(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<Type<'db>> {
        let sides = (self.side(left.1), self.side(right.1));
        if !matches!(sides.0, Side::Unit(_) | Side::Quantity(..))
            && !matches!(sides.1, Side::Unit(_) | Side::Quantity(..))
        {
            return None;
        }
        let scaling = matches!(operator, Operator::Multiply | Operator::Divide);
        let adding = matches!(operator, Operator::Add | Operator::Subtract);
        if let Some(ty) = self.quantity_operator(node, operator, left, right) {
            return Some(ty);
        }
        let number = self.unit_number();
        Some(match sides {
            (Side::Unit(left_unit), Side::Unit(right_unit)) if scaling => {
                let unit = combine_units(operator, &left_unit, &right_unit);
                self.unit_type(node, unit)
            }
            (Side::Unit(unit), Side::Number) if operator == Operator::Power => {
                let unit = self.raised(right.0, &unit);
                self.unit_type(node, unit)
            }
            // `5.0 * u.km`, `u.km * 5.0` and `5.0 / u.s`: a number gets a unit.
            (Side::Number, Side::Unit(unit)) if scaling => {
                let value = self.combine(node, operator, left.1, number);
                let unit = combine_units(operator, &Unit::number(), &unit);
                self.quantity_type(node, value, unit)
            }
            (Side::Unit(unit), Side::Number) if operator == Operator::Multiply => {
                let value = self.combine(node, operator, number, right.1);
                self.quantity_type(node, value, Some(unit))
            }
            (Side::Quantity(value, left_unit), Side::Unit(right_unit)) if scaling => {
                let unit = combine_units(operator, &left_unit, &right_unit);
                self.quantity_type(node, value, unit)
            }
            (Side::Unit(left_unit), Side::Quantity(value, right_unit))
                if operator == Operator::Multiply =>
            {
                let unit = left_unit.multiply(&right_unit);
                self.quantity_type(node, value, unit)
            }
            (Side::Quantity(left_value, left_unit), Side::Quantity(right_value, right_unit))
                if scaling =>
            {
                let value = self.combine(node, operator, left_value, right_value);
                let unit = combine_units(operator, &left_unit, &right_unit);
                self.quantity_type(node, value, unit)
            }
            (Side::Quantity(left_value, left_unit), Side::Quantity(right_value, right_unit))
                if adding =>
            {
                if !self.converts(node, right, &right_unit, &left_unit) {
                    return Some(self.lowerer.unknown());
                }
                let value = self.combine(node, operator, left_value, right_value);
                self.quantity_type(node, value, Some(left_unit))
            }
            (Side::Quantity(value, unit), Side::Number) if scaling => {
                let value = self.combine(node, operator, value, right.1);
                self.quantity_type(node, value, Some(unit))
            }
            (Side::Number, Side::Quantity(value, unit)) if scaling => {
                let value = self.combine(node, operator, left.1, value);
                let unit = combine_units(operator, &Unit::number(), &unit);
                self.quantity_type(node, value, unit)
            }
            (Side::Quantity(value, unit), Side::Number) if operator == Operator::Power => {
                let value = self.combine(node, operator, value, right.1);
                let unit = self.raised(right.0, &unit);
                self.quantity_type(node, value, unit)
            }
            (Side::Quantity(_, unit), Side::Number) | (Side::Number, Side::Quantity(_, unit))
                if adding =>
            {
                if unit.is_dimensionless() {
                    self.plain_number_mixed(node, operator, left, right)
                } else {
                    self.plain_number_added(node, operator, &unit)
                }
            }
            _ => self.units_not_combined(node, operator, left, right),
        })
    }

    /// Reports an operator that no unit has for these operands. A tuple of numbers where a list
    /// would make an array is told so.
    fn units_not_combined(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Type<'db> {
        let sides = (self.side(left.1), self.side(right.1));
        let message = format!(
            "`{}` does not combine `{}` and `{}`",
            operator.symbol(),
            self.show(left.1),
            self.show(right.1)
        );
        let advice = match (operator, sides) {
            (Operator::Multiply | Operator::Divide | Operator::LeftShift, (_, Side::Unit(_))) => {
                self.numbers_as_list(left)
            }
            (Operator::Multiply, (Side::Unit(_), _)) => self.numbers_as_list(right),
            _ => None,
        };
        let hint = advice.as_deref().unwrap_or(
            "units multiply and divide, and take a power the compiler knows; \
             quantities of one kind add, subtract and compare",
        );
        self.lowerer
            .error(node, &message, "not an operation on units", Some(hint))
    }

    /// The note for a tuple of numbers beside a unit, which `AstroPy` makes an array and decision
    /// 0112 leaves an error: the list to write in its place. `None` for any other operand.
    fn numbers_as_list(&self, (node, ty): Operand<'db>) -> Option<String> {
        let TypeKind::Tuple(items) = ty.kind(self.db) else {
            return None;
        };
        let numbers = items
            .iter()
            .all(|&item| matches!(self.side(item), Side::Number));
        if !numbers || items.is_empty() || self.tree.kind(node) != SyntaxKind::Tuple {
            return None;
        }
        let quoted = self.quoted(node);
        let inside = quoted.strip_prefix('(').unwrap_or(&quoted);
        let inside = inside.strip_suffix(')').unwrap_or(inside);
        let inside = inside.trim_end().trim_end_matches(',');
        Some(format!(
            "a list of numbers beside a unit makes an array: write `[{inside}]`"
        ))
    }

    /// The type of the unit `unit` read as a value, or an unknown type after reporting that
    /// it could not be computed.
    pub(super) fn unit_type(&mut self, node: NodeId, unit: Option<Unit>) -> Type<'db> {
        match unit {
            Some(unit) => Type::new(self.db, TypeKind::Unit(unit)),
            None => self.unit_out_of_range(node),
        }
    }

    /// The quantity type of `value` in `unit`. A value that is not a float or an array of
    /// floats, and a unit that could not be computed, are reported.
    pub(super) fn quantity_type(
        &mut self,
        node: NodeId,
        value: Type<'db>,
        unit: Option<Unit>,
    ) -> Type<'db> {
        let Some(unit) = unit else {
            return self.unit_out_of_range(node);
        };
        if matches!(value.kind(self.db), TypeKind::Unknown) {
            return value;
        }
        if !holds_floats(self.db, value) {
            let message = format!(
                "a quantity's values are floats, found `{}`",
                self.show(value)
            );
            return self.lowerer.error(
                node,
                &message,
                "not a float type",
                Some("convert the numbers first, such as `f64(n) * u.km`"),
            );
        }
        self.quantity(value, unit)
    }

    /// Reports a unit at `node` whose power or scale left the range units are kept in.
    pub(super) fn unit_out_of_range(&mut self, node: NodeId) -> Type<'db> {
        self.lowerer.error(
            node,
            "this unit cannot be computed",
            "out of range",
            Some(
                "a unit's scale is a finite number other than zero, and its powers stay below 128",
            ),
        )
    }

    /// `unit` raised to the power the expression `power` writes, which the compiler must be
    /// able to compute: a literal or a `Final`, whole or a simple fraction. `None` after
    /// reporting a power that is neither.
    pub(super) fn raised(&mut self, power: NodeId, unit: &Unit) -> Option<Unit> {
        let exponent = match self.lowerer.evaluate_quietly(power) {
            Some(Value::Integer(number)) => i32::try_from(number).ok().and_then(Exponent::whole),
            Some(Value::Float(bits)) => crate::units::fraction(f64::from_bits(bits)),
            None => None,
        };
        let Some(exponent) = exponent else {
            self.lowerer.error(
                power,
                "a unit's power is a number the compiler knows",
                "not such a power",
                Some("a literal or a `Final`, whole or a simple fraction: `2`, `-1`, `0.5`"),
            );
            return Some(unit.clone());
        };
        unit.power(exponent)
    }

    /// The type of `left op right`, `+` or `-`, where one side is a plain number and the other
    /// a quantity whose unit reduces to a plain number, `q + 3` or `3 - q`: the quantity is
    /// converted to the plain number one first, and so is the result, as `AstroPy` adds them.
    pub(super) fn plain_number_mixed(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Type<'db> {
        let number = Unit::number();
        let (quantity, value, unit) = match (self.side(left.1), self.side(right.1)) {
            (Side::Quantity(value, unit), _) => (left, value, unit),
            (_, Side::Quantity(value, unit)) => (right, value, unit),
            _ => return self.lowerer.unknown(),
        };
        if !self.converts(node, quantity, &unit, &number) {
            return self.lowerer.unknown();
        }
        let value = if quantity.0 == left.0 {
            self.combine(node, operator, value, right.1)
        } else {
            self.combine(node, operator, left.1, value)
        };
        self.quantity_type(node, value, Some(number))
    }

    /// Reports a plain number added to or subtracted from a quantity in `unit`, a unit that
    /// does not reduce to a plain number.
    fn plain_number_added(&mut self, node: NodeId, operator: Operator, unit: &Unit) -> Type<'db> {
        let symbol = operator.symbol();
        let message =
            format!("`{symbol}` cannot combine a plain number and a quantity in `{unit}`");
        self.lowerer.error(
            node,
            &message,
            "one side has no unit",
            Some(
                "multiply the number by a unit first, or take the quantity's number with `.value`",
            ),
        )
    }

    /// Makes the operand `from`, a quantity in `unit`, a quantity in `target`, by recording
    /// the factor lowering multiplies it by, and returns whether it could: `false` after
    /// reporting, at `node`, two units of different kinds.
    pub(super) fn converts(
        &mut self,
        node: NodeId,
        from: Operand<'db>,
        unit: &Unit,
        target: &Unit,
    ) -> bool {
        if unit == target {
            return true;
        }
        let Some(next) = conversion_unasked(unit, target) else {
            self.different_kinds(node, unit, target);
            return false;
        };
        // A value that already has a step from this check, such as `a.to(u.km)` given where
        // metres are named, keeps what it reads and multiplies the two factors, so it is still
        // read once (roadmap 1.9.452).
        let before = self.typed.units.get(&Key(from.0)).copied();
        let conversion = before
            .and_then(|step| step.conversion)
            .and_then(|earlier| earlier.then(&next))
            .unwrap_or(next);
        let conversion = (!conversion.is_identity()).then_some(conversion);
        let inner = before.and_then(|step| step.inner);
        if conversion.is_some() || inner.is_some() {
            self.typed
                .units
                .insert(Key(from.0), UnitStep { inner, conversion });
        } else {
            self.typed.units.remove(&Key(from.0));
        }
        if let Some((value, _)) = self.quantity_parts(from.1) {
            let converted = self.quantity(value, target.clone());
            self.typed.expressions.insert(Key(from.0), converted);
        }
        true
    }

    /// Reports two units of different kinds at `node`, naming both kinds.
    pub(super) fn different_kinds(&mut self, node: NodeId, unit: &Unit, target: &Unit) {
        let message = format!("`{unit}` and `{target}` are different kinds of unit");
        let hint = if unit.conversion(target).is_ok() {
            "one is the logarithm of the other: `.to(...)` converts them, at the cost of a \
             logarithm or a power, which never happens on its own"
                .to_owned()
        } else if let Some(references) = references_apart(unit, target) {
            references
        } else if measures_light(unit) && measures_light(target) {
            let name = target.to_string();
            let name = Some(name.as_str()).filter(|name| name.chars().all(char::is_alphabetic));
            format!(
                "a wavelength, a frequency and an energy of light convert with \
                 `.to(u.{}, equivalencies=u.spectral())`",
                name.unwrap_or("nm")
            )
        } else {
            format!(
                "`{unit}` reduces to `{}` and `{target}` to `{}`",
                unit.decomposed(),
                target.decomposed()
            )
        };
        self.lowerer
            .error(node, &message, "cannot be converted", Some(&hint));
    }

    /// The type of the comparison `node` of two units with `==` or `!=`, a `bool` that lowering
    /// writes from their types: whether one of either is one of the other, as `AstroPy` compares
    /// them, so `u.J == u.N * u.m`. `None` for any other operator or operands.
    pub(super) fn units_equal(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<Type<'db>> {
        let question = match operator {
            Operator::Equal => "Unit.equals",
            Operator::NotEqual => "Unit.differs",
            _ => return None,
        };
        let (Side::Unit(_), Side::Unit(_)) = (self.side(left.1), self.side(right.1)) else {
            return None;
        };
        let answer = TypeKind::Primitive(Primitive::Bool);
        Some(self.unit_answer(node, question, &[left.0, right.0], answer))
    }

    /// Checks the units of the comparison link `link` when either side is a quantity or a
    /// unit, and returns the types the link then compares, the two numbers, and the type its
    /// right side has for the next link of a chain: the right quantity in the left one's
    /// unit. `None` when neither side is one. After an error all three are unknown.
    pub(super) fn unit_comparison(
        &mut self,
        link: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<(Type<'db>, Type<'db>, Type<'db>)> {
        let sides = (self.side(left.1), self.side(right.1));
        let unknown = self.lowerer.unknown();
        match sides {
            (Side::Quantity(left_value, left_unit), Side::Quantity(right_value, right_unit)) => {
                if !self.converts(link, right, &right_unit, &left_unit) {
                    return Some((unknown, unknown, unknown));
                }
                let chained = self.quantity(right_value, left_unit);
                Some((left_value, right_value, chained))
            }
            // A quantity whose unit reduces to a plain number compares with a plain number as
            // `AstroPy` compares them: the quantity is made a plain number first.
            (Side::Quantity(left_value, unit), Side::Number) if unit.is_dimensionless() => {
                if !self.converts(link, left, &unit, &Unit::number()) {
                    return Some((unknown, unknown, unknown));
                }
                Some((left_value, right.1, right.1))
            }
            (Side::Number, Side::Quantity(right_value, unit)) if unit.is_dimensionless() => {
                if !self.converts(link, right, &unit, &Unit::number()) {
                    return Some((unknown, unknown, unknown));
                }
                let chained = self.quantity(right_value, Unit::number());
                Some((left.1, right_value, chained))
            }
            (Side::Quantity(..) | Side::Unit(_), _) | (_, Side::Quantity(..) | Side::Unit(_)) => {
                let message = format!(
                    "`{}` cannot compare `{}` and `{}`",
                    operator.symbol(),
                    self.show(left.1),
                    self.show(right.1)
                );
                self.lowerer.error(
                    link,
                    &message,
                    "not two quantities",
                    Some("two quantities of one kind compare, and two units with `==` or `!=`"),
                );
                Some((unknown, unknown, unknown))
            }
            _ => None,
        }
    }

    /// `ty`, the type of a variable given a new value, with every quantity in a tuple left unknown,
    /// so that the value's quantities keep their units: a variable never converts what it is
    /// given (decision 0078 point 4), and `bind` reports another unit.
    pub(super) fn without_units(&self, ty: Type<'db>) -> Type<'db> {
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => {
                let items = items
                    .iter()
                    .map(|&item| match item.kind(self.db) {
                        TypeKind::Quantity { .. } => self.lowerer.unknown(),
                        _ => self.without_units(item),
                    })
                    .collect();
                Type::new(self.db, TypeKind::Tuple(items))
            }
            _ => ty,
        }
    }

    /// Converts the quantity `found` at `node` to `expected`, a quantity type that names
    /// another unit of the same kind, and returns whether the pair was one for the unit rules:
    /// `true` after recording the conversion or reporting two different kinds.
    pub(super) fn unit_expected(
        &mut self,
        node: NodeId,
        expected: Type<'db>,
        found: Type<'db>,
    ) -> bool {
        // A parameter or a target that may be `None`, `Quantity[u.pc] | None`, converts a
        // quantity it is given as `Quantity[u.pc]` does.
        let expected = match expected.kind(self.db) {
            TypeKind::Optional(inner) if self.quantity_parts(*inner).is_some() => *inner,
            _ => expected,
        };
        let (Some((expected_value, target)), Some((found_value, unit))) =
            (self.quantity_parts(expected), self.quantity_parts(found))
        else {
            return false;
        };
        if expected_value != found_value {
            return false;
        }
        self.converts(node, (node, found), &unit, &target);
        true
    }
}

/// The product or the quotient of two units, for `*` and `/`.
fn combine_units(operator: Operator, left: &Unit, right: &Unit) -> Option<Unit> {
    if operator == Operator::Multiply {
        left.multiply(right)
    } else {
        left.divide(right)
    }
}

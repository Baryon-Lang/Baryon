//! `%`, `//`, `@` and a power that is itself a quantity (roadmap 3.35.1), `AstroPy`'s results in
//! its units:
//!
//! - `a % b` is in the unit of `a`, to which `b` converts, and `a // b` has none;
//! - `a @ b` multiplies the units, and a plain array on either side has none;
//! - `2.0 ** x` takes an `x` whose unit reduces to a plain number.
//!
//! `divmod(a, b)` and `pow(a, b)` are the operators written as calls.

use super::super::Body;
use super::super::operator_methods::Operand;
use super::super::units::Side;
use syntax::{NodeId, Operator};
use types::{Type, TypeKind, Unit};

impl<'db> Body<'db> {
    /// The type of `left operator right` at `node`, at least one of them a unit or a quantity,
    /// for the operators of this module; `None` for any other, and for operands these
    /// operators do not combine, which the caller reports.
    pub(in super::super) fn quantity_operator(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Operand<'db>,
        right: Operand<'db>,
    ) -> Option<Type<'db>> {
        let sides = (self.side(left.1), self.side(right.1));
        match operator {
            Operator::Modulo | Operator::FloorDivide => match sides {
                (Side::Quantity(value, unit), Side::Quantity(other_value, other)) => {
                    if !self.converts(node, right, &other, &unit) {
                        return Some(self.lowerer.unknown());
                    }
                    let value = self.combine(node, operator, value, other_value);
                    let unit = if operator == Operator::Modulo {
                        unit
                    } else {
                        Unit::number()
                    };
                    Some(self.quantity_type(node, value, Some(unit)))
                }
                (Side::Quantity(_, unit), Side::Number)
                | (Side::Number, Side::Quantity(_, unit))
                    if unit.is_dimensionless() =>
                {
                    Some(self.plain_number_mixed(node, operator, left, right))
                }
                _ => None,
            },
            Operator::MatrixMultiply => {
                let number = Unit::number;
                let (values, unit) = match sides {
                    (Side::Quantity(a, unit), Side::Quantity(b, other)) => {
                        ((a, b), unit.multiply(&other))
                    }
                    (Side::Quantity(a, unit), Side::Number) => ((a, right.1), Some(unit)),
                    (Side::Number, Side::Quantity(b, unit)) => {
                        ((left.1, b), number().multiply(&unit))
                    }
                    _ => return None,
                };
                let value = self.combine(node, operator, values.0, values.1);
                Some(self.quantity_type(node, value, unit))
            }
            Operator::Power => {
                let Side::Quantity(..) = sides.1 else {
                    return None;
                };
                if let Side::Unit(_) = sides.0 {
                    return None;
                }
                let mut types = [left.1, right.1];
                let arguments = [left.0, right.0];
                Some(match self.power_units(node, &arguments, &mut types) {
                    Ok(unit) => {
                        let value = self.combine(node, operator, types[0], types[1]);
                        self.quantity_type(node, value, Some(unit))
                    }
                    Err(error) => error,
                })
            }
            _ => None,
        }
    }

    /// The type of `divmod(left, right)` or `pow(left, right)`, the call `node` of `name`, when
    /// either is a quantity: what the operators give. `None` when neither is, or when the
    /// operators do not combine them, which the caller reports.
    pub(in super::super) fn quantity_operator_as_call(
        &mut self,
        node: NodeId,
        name: &str,
        (left, right): (Operand<'db>, Operand<'db>),
    ) -> Option<Type<'db>> {
        if name == "pow" {
            return self.unit_binary(node, Operator::Power, left, right);
        }
        let whole = self.quantity_operator(node, Operator::FloorDivide, left, right)?;
        let TypeKind::Quantity { value, .. } = *whole.kind(self.db) else {
            return Some(whole);
        };
        // The rest is in the unit of the left operand, which the conversion above has made a
        // plain number's when the other one is a plain number.
        let rest = match (self.side(left.1), self.side(right.1)) {
            (Side::Quantity(_, unit), Side::Quantity(..)) => unit,
            _ => Unit::number(),
        };
        if !matches!(
            value.kind(self.db),
            TypeKind::Primitive(_) | TypeKind::Parameter { .. }
        ) {
            return Some(self.lowerer.error(
                node,
                "`divmod` takes two single quantities, not arrays of them",
                "of arrays",
                Some("write `a // b` and `a % b`"),
            ));
        }
        let rest = self.quantity(value, rest);
        Some(Type::new(self.db, TypeKind::Tuple(vec![whole, rest])))
    }
}

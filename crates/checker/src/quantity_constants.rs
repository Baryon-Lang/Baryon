//! Quantities as module-level constants (decision 0078, roadmap 3.35.2): `G: Final =
//! 6.6743e-11 * u.m ** 3 / (u.kg * u.s ** 2)` or `c: Final = 299792.458 * u.km / u.s`, as
//! `astropy.constants` gives them.
//!
//! The compiler computes the constant as it computes a number constant, and its type is the
//! quantity type `Quantity[unit]`: a number and the unit it is in. Its value is computed in the
//! order Python computes the expression, left to right, so `299792.458 * u.km / u.s` is
//! `299792.458` in `km / s`, as `AstroPy` keeps it, and a body that reads the constant reads
//! that number. A constant annotated with a quantity type in another unit of the same kind,
//! `c: Final[Quantity[u.m / u.s]] = 299792.458 * u.km / u.s`, is converted to that unit.
//!
//! The expression is built from number literals and constants, unit constants, and other
//! quantity constants, with `*`, `/`, `**` by a number and `-`, and `Quantity(21.1, u.cm)` or
//! `Quantity("21.1 cm")` makes one (roadmap 3.35.9). A quantity is never a plain
//! number in a constant expression: `G + 1.0` or `def_unit("x", G * u.m)` is reported.

use crate::lower::Lowerer;
use crate::outline::{Kind, outline};
use database::Definition;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Declaration, Float, Item, Primitive, Type, TypeKind, Unit, Value};

/// What a part of a constant expression is, for computing a quantity constant.
enum Part {
    /// A plain number.
    Number(f64),
    /// A unit, as `u.km / u.s`.
    Unit(Unit),
    /// A number in a unit.
    Quantity(f64, Unit),
}

impl<'db> Lowerer<'db> {
    /// The declaration of a constant whose value `value` is a quantity, of the type `declared`
    /// when its annotation names one: a quantity type of the value's unit, or of `declared`'s
    /// unit with the value converted to it. `None` when `value` is not a quantity expression,
    /// so the caller reads it as a unit or a number.
    pub(crate) fn quantity_declaration(
        &mut self,
        value: NodeId,
        declared: Option<Type<'db>>,
    ) -> Option<Declaration<'db>> {
        let reported = self.diagnostics.len();
        let Some(Part::Quantity(number, unit)) = self.part(value) else {
            if self.diagnostics.len() == reported {
                return None;
            }
            return Some(Declaration::Constant {
                ty: declared.unwrap_or_else(|| self.unknown()),
                value: None,
            });
        };
        let f64 = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
        let (number, unit) = match declared.map(|declared| declared.kind(self.db).clone()) {
            None | Some(TypeKind::Unknown) => (number, unit),
            Some(TypeKind::Quantity {
                value: held,
                unit: target,
            }) if held == f64 => {
                let Some(conversion) = crate::units::conversion_unasked(&unit, &target) else {
                    let message = format!("`{unit}` and `{target}` are different kinds of unit");
                    self.error(value, &message, "cannot be converted", None);
                    return Some(Declaration::Constant {
                        ty: self.unknown(),
                        value: None,
                    });
                };
                (conversion.apply(number), target)
            }
            Some(_) => {
                let declared = declared.unwrap_or_else(|| self.unknown());
                let message = format!(
                    "this quantity is not of type `{}`",
                    declared.display(self.db)
                );
                self.error(value, &message, "wrong type for the constant", None);
                return Some(Declaration::Constant {
                    ty: declared,
                    value: None,
                });
            }
        };
        if !number.is_finite() {
            self.error(
                value,
                "this quantity cannot be computed",
                "not a finite number",
                None,
            );
        }
        Some(Declaration::Constant {
            ty: Type::new(self.db, TypeKind::Quantity { value: f64, unit }),
            value: number.is_finite().then(|| Value::Float(number.to_bits())),
        })
    }

    /// What the constant expression `node` is: a number, a unit or a quantity. `None` when it
    /// is none of them, or after reporting a part that goes wrong.
    fn part(&mut self, node: NodeId) -> Option<Part> {
        match self.tree.kind(node) {
            SyntaxKind::Name | SyntaxKind::Attribute => self.named_part(node),
            SyntaxKind::BinaryOperation => {
                let operator = self.tree.node(node).operator();
                let left = self.tree.child(node, Role::Left)?;
                let right = self.tree.child(node, Role::Right)?;
                match operator {
                    Operator::Multiply | Operator::Divide => {
                        let (left, right) = (self.part(left)?, self.part(right)?);
                        self.combined(node, operator, left, right)
                    }
                    Operator::Power => self.raised_part(node, left, right),
                    _ => self.number_part(node),
                }
            }
            SyntaxKind::UnaryOperation if self.tree.node(node).operator() == Operator::Negate => {
                match self.part(self.tree.child(node, Role::Value)?)? {
                    // A logarithm with a reference has no negative (decision 0119, rule 7).
                    Part::Quantity(_, unit) if unit.reference().is_some() => {
                        let message = format!("`-` does not take a quantity in `{unit}`");
                        let hint = "write the number itself negative, `-20.0 * u.ABmag`";
                        self.error(node, &message, "a logarithm with a reference", Some(hint));
                        None
                    }
                    Part::Quantity(number, unit) => Some(Part::Quantity(-number, unit)),
                    Part::Number(number) => Some(Part::Number(-number)),
                    Part::Unit(_) => None,
                }
            }
            SyntaxKind::Call if self.calls_quantity(node) => self.quantity_part(node),
            SyntaxKind::Call => self.unit(node).map(Part::Unit),
            _ => self.number_part(node),
        }
    }

    /// Whether the call `node` is one of `Quantity`.
    fn calls_quantity(&self, node: NodeId) -> bool {
        self.tree
            .child(node, Role::Function)
            .is_some_and(|function| {
                matches!(
                    self.definition(function),
                    Some(Definition::Builtin("Quantity"))
                )
            })
    }

    /// The quantity the call `node` gives, `Quantity("21.1 cm")` or `Quantity(21.1, u.cm)`, where
    /// the unit may be text too: the number, in the unit named second when there is one.
    fn quantity_part(&mut self, node: NodeId) -> Option<Part> {
        let arguments: Vec<NodeId> = self
            .tree
            .child(node, Role::Arguments)
            .map(|arguments| self.tree.children(arguments).collect())
            .unwrap_or_default();
        let (value, unit) = match *arguments.as_slice() {
            [value] => (value, None),
            [value, unit] => (value, Some(unit)),
            _ => return None,
        };
        let (number, held) = if self.tree.kind(value) == SyntaxKind::StringLiteral {
            let (number, unit) = self.quantity_in_text(value)?;
            (number, Some(unit))
        } else {
            match self.part(value)? {
                Part::Number(number) => (number, None),
                Part::Quantity(number, unit) => (number, Some(unit)),
                Part::Unit(_) => return None,
            }
        };
        let target = match unit {
            Some(unit) if self.tree.kind(unit) == SyntaxKind::StringLiteral => {
                Some(self.text_unit(unit)?)
            }
            Some(unit) => Some(self.unit(unit)?),
            None => None,
        };
        let Some(held) = held else {
            let unit = target.unwrap_or_else(Unit::number);
            return Some(Part::Quantity(number, unit));
        };
        let Some(target) = target else {
            return Some(Part::Quantity(number, held));
        };
        let Ok(conversion) = held.conversion(&target) else {
            let message = format!("`{held}` and `{target}` are different kinds of unit");
            self.error(node, &message, "cannot be converted", None);
            return None;
        };
        Some(Part::Quantity(conversion.apply(number), target))
    }

    /// A name or attribute in a constant expression: a unit or quantity constant, or a number
    /// constant.
    fn named_part(&mut self, node: NodeId) -> Option<Part> {
        if let Some(&Definition::Item(file, name)) = self.definition(node)
            && outline(self.db, file)
                .get(name)
                .is_some_and(|entry| entry.kind == Kind::Constant)
        {
            let item = Item::new(self.db, self.package, file, name);
            if let Declaration::Constant { ty, value } = &self.db.declaration(item).declaration {
                match (ty.kind(self.db), value) {
                    (TypeKind::Unit(unit), _) => return Some(Part::Unit(unit.clone())),
                    (TypeKind::Quantity { unit, .. }, Some(Value::Float(bits))) => {
                        return Some(Part::Quantity(f64::from_bits(*bits), unit.clone()));
                    }
                    (TypeKind::Quantity { .. }, _) => return None,
                    _ => {}
                }
            }
        }
        self.number_part(node)
    }

    /// `node` as a plain number constant, or `None` when it is not one. Nothing is reported
    /// for an expression that is no constant, so the caller can go on to read it another way.
    fn number_part(&mut self, node: NodeId) -> Option<Part> {
        match self.evaluate_quietly(node)? {
            Value::Integer(number) => Some(Part::Number(crate::constant::to_float(number))),
            Value::Float(bits) => Some(Part::Number(f64::from_bits(bits))),
        }
    }

    /// `left op right` at `node`, a product or a quotient, where either side may have a unit.
    /// Two units make a unit, two numbers a number, and anything else with a unit a quantity.
    fn combined(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Part,
        right: Part,
    ) -> Option<Part> {
        let multiply = operator == Operator::Multiply;
        let split = |part: Part| match part {
            Part::Number(number) => (number, Unit::number()),
            Part::Unit(unit) => (1.0, unit),
            Part::Quantity(number, unit) => (number, unit),
        };
        let units = matches!((&left, &right), (Part::Unit(_), Part::Unit(_)));
        if matches!((&left, &right), (Part::Number(_), Part::Number(_))) {
            return self.number_part(node);
        }
        // The number that scales a logarithm with a reference, which it raises to that power.
        let scaled = match (&left, &right) {
            (Part::Quantity(_, unit), &Part::Number(factor)) if unit.reference().is_some() => {
                let factor = if multiply { factor } else { 1.0 / factor };
                Some(crate::units::fraction(factor).and_then(|power| unit.logarithm_times(power)))
            }
            (&Part::Number(factor), Part::Quantity(_, unit))
                if multiply && unit.reference().is_some() =>
            {
                Some(crate::units::fraction(factor).and_then(|power| unit.logarithm_times(power)))
            }
            _ => None,
        };
        let ((left_number, left_unit), (right_number, right_unit)) = (split(left), split(right));
        let (number, unit) = if multiply {
            (left_number * right_number, left_unit.multiply(&right_unit))
        } else {
            (left_number / right_number, left_unit.divide(&right_unit))
        };
        let unit = scaled.unwrap_or(unit);
        let Some(unit) = unit else {
            self.error(
                node,
                "this unit cannot be computed",
                "out of range",
                Some("a unit's scale is a finite number other than zero, and its powers stay below 128"),
            );
            return None;
        };
        Some(if units {
            Part::Unit(unit)
        } else {
            Part::Quantity(number, unit)
        })
    }

    /// `left ** right` at `node`: a quantity raised to a number the compiler computes, both
    /// its number and its unit.
    fn raised_part(&mut self, node: NodeId, left: NodeId, right: NodeId) -> Option<Part> {
        match self.part(left)? {
            Part::Quantity(number, unit) => {
                let power = self.evaluate(right)?;
                let power = match power {
                    Value::Integer(power) => crate::constant::to_float(power),
                    Value::Float(bits) => f64::from_bits(bits),
                };
                let Some(exponent) = crate::units::fraction(power) else {
                    self.error(
                        right,
                        "a unit's power is a whole number or a simple fraction",
                        "not such a power",
                        Some("for example `u.m ** 2` or `u.Hz ** 0.5`"),
                    );
                    return None;
                };
                let Some(unit) = unit.power(exponent) else {
                    self.error(node, "this unit cannot be computed", "out of range", None);
                    return None;
                };
                Some(Part::Quantity(number.powf(power), unit))
            }
            Part::Unit(_) => self.unit(node).map(Part::Unit),
            Part::Number(_) => self.number_part(node),
        }
    }
}

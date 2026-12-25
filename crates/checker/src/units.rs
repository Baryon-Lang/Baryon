//! Units written in a program (decision 0078, roadmap 3.35): the unit a constant expression
//! such as `u.km / u.s` or `def_unit("furlong", 201.168 * u.m)` stands for, and the type form
//! `Quantity[u.km / u.s]`.
//!
//! A unit is a module-level `Final` constant the compiler computes, so that a type can name
//! it. Its expression is built from other unit constants with `*`, `/` and `**`, numbers that
//! scale it, and `def_unit`, which gives a unit a name:
//!
//! - `def_unit("m")` is a base unit, one of the kinds `AstroPy` treats as irreducible
//!   ([`types::BaseUnit`]);
//! - `def_unit("km", 1000.0 * m)` is a named unit that stands for another.
//!
//! Units in the bodies of functions are checked with the bodies (the `body::units` module);
//! this module serves declarations and annotations, where only constants appear.

use crate::lower::Lowerer;
use crate::outline::{Kind, outline};
use database::Definition;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{
    BaseUnit, Conversion, Declaration, Exponent, Float, Item, Primitive, Type, TypeKind, Unit,
    Value,
};

/// The largest denominator a fractional power is matched against, as `AstroPy` matches a float
/// power to a fraction: `0.5` is `1/2` and `0.3333333333333333` is `1/3`.
const LARGEST_DENOMINATOR: i32 = 10;

impl<'db> Lowerer<'db> {
    /// The unit the constant expression `node` stands for, or `None` when it is not a unit
    /// expression. Nothing is reported for an expression that is no unit at all, such as
    /// `64`, so a caller can go on to read it as a number; a unit expression that goes wrong,
    /// such as a power the compiler cannot compute, is reported.
    pub(crate) fn unit(&mut self, node: NodeId) -> Option<Unit> {
        self.unit_expression(node, false)
    }

    /// The declaration of a constant whose value `value` is a unit expression, such as
    /// `km: Final = def_unit("km", 1000.0 * m)`: the unit is the constant's type, and its
    /// value is the number one, so `5.0 * u.km` is compiled as `5.0 * 1.0`. A unit expression
    /// that went wrong, already reported, is a constant of unknown type. `None` when `value`
    /// is not a unit expression at all.
    pub(crate) fn unit_declaration(&mut self, value: NodeId) -> Option<Declaration<'db>> {
        let reported = self.diagnostics.len();
        if let Some(unit) = self.unit(value) {
            return Some(Declaration::Constant {
                ty: Type::new(self.db, TypeKind::Unit(unit)),
                value: Some(Value::Float(1.0_f64.to_bits())),
            });
        }
        (self.diagnostics.len() != reported).then(|| Declaration::Constant {
            ty: self.unknown(),
            value: None,
        })
    }

    /// [`unit`](Self::unit), where `scaled` says whether a number may scale a unit, as in
    /// `1000.0 * m`. That is so only inside `def_unit`, which gives the scaled unit a name:
    /// anywhere else a number times a unit is a quantity, a value and not a unit.
    fn unit_expression(&mut self, node: NodeId, scaled: bool) -> Option<Unit> {
        match self.tree.kind(node) {
            SyntaxKind::Name | SyntaxKind::Attribute => self.unit_constant(node),
            SyntaxKind::Call => self
                .defined_unit(node)
                .or_else(|| self.unit_from_text(node))
                .or_else(|| self.logarithm_with_reference(node)),
            SyntaxKind::BinaryOperation => {
                let left = self.tree.child(node, Role::Left)?;
                let right = self.tree.child(node, Role::Right)?;
                self.unit_operation(node, left, right, scaled)
            }
            _ => None,
        }
    }

    /// The unit a name refers to: a constant whose type is a unit, or a variable that holds one,
    /// for a `def_unit` inside a function.
    fn unit_constant(&mut self, node: NodeId) -> Option<Unit> {
        let (file, name) = match self.definition(node) {
            Some(&Definition::Item(file, name)) => (file, name),
            Some(&Definition::Local(binding)) if self.is_type_parameter(binding) => {
                return self.parameter_unit(node, binding);
            }
            Some(Definition::Local(binding)) => return self.local_units.get(binding).cloned(),
            _ => return None,
        };
        let is_constant = outline(self.db, file)
            .get(name)
            .is_some_and(|entry| entry.kind == Kind::Constant);
        if !is_constant {
            return None;
        }
        let item = Item::new(self.db, self.package, file, name);
        match &self.db.declaration(item).declaration {
            Declaration::Constant { ty, .. } => match ty.kind(self.db) {
                TypeKind::Unit(unit) => Some(unit.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    /// `left op right` at `node` where one side is a unit: a product, a quotient, a unit
    /// scaled by a number, or a unit raised to a power the compiler computes.
    fn unit_operation(
        &mut self,
        node: NodeId,
        left: NodeId,
        right: NodeId,
        scaled: bool,
    ) -> Option<Unit> {
        let operator = self.tree.node(node).operator();
        if operator == Operator::Power {
            let base = self.unit_expression(left, scaled)?;
            let power = self.unit_power(right)?;
            return self.unit_result(node, base.power(power));
        }
        if !matches!(operator, Operator::Multiply | Operator::Divide) {
            return None;
        }
        let sides = (
            self.unit_expression(left, scaled),
            self.unit_expression(right, scaled),
        );
        if !scaled && sides.0.is_some() != sides.1.is_some() {
            self.error(
                node,
                "a number times a unit is a quantity, not a unit",
                "not a unit",
                Some("name a scaled unit with `def_unit(\"furlong\", 201.168 * u.m)`"),
            );
            return None;
        }
        match sides {
            (Some(left), Some(right)) => {
                let result = if operator == Operator::Multiply {
                    left.multiply(&right)
                } else {
                    left.divide(&right)
                };
                self.unit_result(node, result)
            }
            (Some(unit), None) => {
                let factor = self.unit_scale(right)?;
                let factor = if operator == Operator::Multiply {
                    factor
                } else {
                    1.0 / factor
                };
                self.unit_result(node, unit.scaled(factor))
            }
            (None, Some(unit)) => {
                let factor = self.unit_scale(left)?;
                let unit = if operator == Operator::Multiply {
                    Some(unit)
                } else {
                    Unit::number().divide(&unit)
                };
                let scaled = unit.and_then(|unit| unit.scaled(factor));
                self.unit_result(node, scaled)
            }
            (None, None) => None,
        }
    }

    /// The unit of the call `node` of another, `u.mag(u.ct / u.s)`: the logarithm with that
    /// reference (decision 0119), or the plain unit when it is given none. `None` when it calls
    /// something else, or after reporting a reference it does not take.
    fn logarithm_with_reference(&mut self, node: NodeId) -> Option<Unit> {
        let function = self.tree.child(node, Role::Function)?;
        let function = self.unit_constant(function)?;
        let arguments: Vec<NodeId> = self
            .tree
            .child(node, Role::Arguments)
            .map(|arguments| self.tree.children(arguments).collect())
            .unwrap_or_default();
        let reference = match *arguments.as_slice() {
            [] => Unit::number(),
            [reference] if self.tree.kind(reference) == SyntaxKind::StringLiteral => {
                self.text_unit(reference)?
            }
            [reference] => self.unit_expression(reference, false)?,
            _ => {
                self.reference_refused(node, &function, None);
                return None;
            }
        };
        let unit = function.logarithm_of(&reference);
        if unit.is_none() {
            self.reference_refused(node, &function, Some(&reference));
        }
        unit
    }

    /// Reports the call `node` of the unit `function`, which is no logarithm, or which does not
    /// take `reference`; without one, the call's arguments are wrong. Returns the unknown type.
    pub(crate) fn reference_refused(
        &mut self,
        node: NodeId,
        function: &Unit,
        reference: Option<&Unit>,
    ) -> Type<'db> {
        let message = match reference {
            _ if !function.takes_reference() => {
                format!("`{function}` is a unit that takes no reference")
            }
            Some(reference) => format!("`{function}` cannot be counted from `{reference}`"),
            None => format!("`{function}` takes one unit, what it is counted from"),
        };
        self.error(
            node,
            &message,
            "not a logarithm's reference",
            Some(
                "`u.mag`, `u.dex` and `u.dB` take a unit that is no logarithm: \
                 `u.mag(u.ct / u.s)`",
            ),
        )
    }

    /// The number `node` scales a unit by, as `1000.0` in `1000.0 * u.m`.
    fn unit_scale(&mut self, node: NodeId) -> Option<f64> {
        match self.evaluate(node)? {
            Value::Integer(number) => Some(crate::constant::to_float(number)),
            Value::Float(bits) => Some(f64::from_bits(bits)),
        }
    }

    /// The power `node` raises a unit to: a whole number, or a float that is a fraction with
    /// a small denominator, such as `0.5`. Any other power is reported.
    fn unit_power(&mut self, node: NodeId) -> Option<Exponent> {
        let power = match self.evaluate(node)? {
            Value::Integer(number) => i32::try_from(number).ok().and_then(Exponent::whole),
            Value::Float(bits) => fraction(f64::from_bits(bits)),
        };
        if power.is_none() {
            self.error(
                node,
                "a unit's power is a whole number or a simple fraction",
                "not such a power",
                Some("for example `u.m ** 2` or `u.Hz ** 0.5`"),
            );
        }
        power
    }

    /// `result`, or `None` after reporting that the unit at `node` leaves the range units
    /// are kept in: a power past 127 or a scale that is zero or not finite.
    fn unit_result(&mut self, node: NodeId, result: Option<Unit>) -> Option<Unit> {
        if result.is_none() {
            self.error(
                node,
                "this unit cannot be computed",
                "out of range",
                Some("a unit's scale is a finite number other than zero, and its powers stay below 128"),
            );
        }
        result
    }

    /// `def_unit("name")`, a base unit, or `def_unit("name", unit)`, a name for `unit`.
    pub(crate) fn defined_unit(&mut self, node: NodeId) -> Option<Unit> {
        let function = self.tree.child(node, Role::Function)?;
        if !matches!(
            self.definition(function),
            Some(Definition::Builtin("def_unit"))
        ) {
            return None;
        }
        let arguments: Vec<NodeId> = self
            .tree
            .child(node, Role::Arguments)
            .map(|arguments| self.tree.children_with(arguments, Role::Item).collect())
            .unwrap_or_default();
        let name = arguments
            .first()
            .filter(|&&name| self.tree.kind(name) == SyntaxKind::StringLiteral)
            .map(|&name| {
                let written = self.tree.text(name, self.text);
                written.trim_matches(['"', '\'']).to_owned()
            });
        let Some(name) = name else {
            self.error(
                node,
                "`def_unit` takes the unit's name first, as a string",
                "no name",
                Some("for example `def_unit(\"furlong\", 201.168 * u.m)`"),
            );
            return None;
        };
        match arguments.as_slice() {
            [_] => {
                let base = BaseUnit::from_symbol(&name).map(Unit::base);
                if base.is_none() {
                    self.error(
                        node,
                        "a unit of a new kind is not built yet",
                        "not built yet",
                        Some("say what it stands for: `def_unit(\"furlong\", 201.168 * u.m)`"),
                    );
                }
                base
            }
            [_, represents] => {
                let Some(unit) = self.unit_expression(*represents, true) else {
                    self.error(
                        *represents,
                        "`def_unit` takes the unit the name stands for",
                        "not a unit",
                        Some("for example `def_unit(\"furlong\", 201.168 * u.m)`"),
                    );
                    return None;
                };
                if unit.reference().is_some() {
                    self.error(
                        *represents,
                        "a logarithm with a reference takes no other name",
                        "not a unit to name",
                        Some("name its reference, `def_unit(\"zero\", 3631.0 * u.Jy)`, and write `u.mag(zero)`"),
                    );
                    return None;
                }
                Some(Unit::named(&name, unit.decomposed()))
            }
            _ => {
                self.error(
                    node,
                    "`def_unit` takes a name and the unit it stands for",
                    "wrong arguments",
                    None,
                );
                None
            }
        }
    }

    /// `Quantity[unit]` or `Quantity[T, unit]`, written at `node` with the type arguments of
    /// `subscript`: a number or an array of numbers with a unit (decision 0078, point 1). `class`
    /// is the unit of `AstroPy`'s class where one is written in place of `Quantity`, `mag` for
    /// `u.Magnitude[u.ABmag]`.
    pub(crate) fn quantity(
        &mut self,
        node: NodeId,
        subscript: Option<NodeId>,
        class: Option<Unit>,
    ) -> Type<'db> {
        let arguments = subscript.map(|subscript| self.arguments(subscript));
        let (value, unit) = match arguments.as_deref() {
            Some(&[unit]) => (None, unit),
            Some(&[value, unit]) => (Some(value), unit),
            _ => {
                return self.error(
                    node,
                    "`Quantity` takes a unit, or a number type and a unit",
                    "wrong type arguments",
                    Some("for example `Quantity[u.km / u.s]` or `Quantity[f32, u.km]`"),
                );
            }
        };
        let value = match value {
            Some(value) => self.lower(value),
            None => Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64))),
        };
        // `Quantity[V, U]` in a generic class: a value's own type says what `V` is, and a written
        // argument is checked with the class's fields (the `written_bounds` module).
        let open = matches!(value.kind(self.db), TypeKind::Parameter { .. });
        if !open && !holds_floats(self.db, value) {
            if matches!(value.kind(self.db), TypeKind::Unknown) {
                return value;
            }
            let message = format!(
                "a quantity's values are floats, found `{}`",
                value.display(self.db)
            );
            return self.error(
                node,
                &message,
                "not a float type",
                Some("`f64`, `f32`, or an `Array` or `Fixed` of either"),
            );
        }
        match self.written_unit(unit) {
            Some(unit) if class.is_some_and(|class| unit.without_reference() != class) => {
                let message = format!("this class of logarithms is not in `{unit}`");
                let hint = "`u.Magnitude` is in `u.mag`, `u.Dex` in `u.dex` and `u.Decibel` in \
                            `u.dB`, each with its reference: `u.Magnitude[u.ABmag]`";
                self.error(node, &message, "another unit", Some(hint))
            }
            Some(unit) => Type::new(self.db, TypeKind::Quantity { value, unit }),
            None => self.unknown(),
        }
    }
}

/// Whether `ty` is what a quantity's values may be: `f64`, `f32`, or an array of either.
pub(crate) fn holds_floats<'db>(db: &'db dyn types::TypeDb, ty: Type<'db>) -> bool {
    match ty.kind(db) {
        TypeKind::Primitive(Primitive::Float(_)) => true,
        TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. } => {
            matches!(element.kind(db), TypeKind::Primitive(Primitive::Float(_)))
        }
        _ => false,
    }
}

/// What turns a value in `unit` into one in `target` where the program only names the unit: at most
/// a multiplication and an addition. `None` for two units of different kinds, and for a magnitude
/// and a flux, which `.to()` alone converts (decision 0119, rule 6).
pub(crate) fn conversion_unasked(unit: &Unit, target: &Unit) -> Option<Conversion> {
    unit.conversion(target).ok().filter(Conversion::is_straight)
}

/// `power` as a fraction with a denominator up to [`LARGEST_DENOMINATOR`], or `None` when it
/// is not within rounding of one.
pub(crate) fn fraction(power: f64) -> Option<Exponent> {
    (1..=LARGEST_DENOMINATOR).find_map(|denominator| {
        let scaled = power * f64::from(denominator);
        let rounded = scaled.round();
        if (scaled - rounded).abs() > 1e-12 || rounded.abs() > 127.0 {
            return None;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the value was checked to be a whole number within 127"
        )]
        Exponent::new(rounded as i32, denominator)
    })
}

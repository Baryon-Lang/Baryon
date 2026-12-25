//! The functions of `math` and the built-in functions given quantities (decision 0078, roadmap
//! 3.35.1): `sqrt(area)`, `sin(30.0 * u.deg)`, `min(a, b)`, `float(ratio)`.
//!
//! Each converts its quantities to the unit the function computes in, by the step an operand of
//! `a + b` gets, and is then the call of the plain numbers it always was, so lowering knows
//! nothing of units. What is left here is the unit of the result, `AstroPy`'s for each function:
//!
//! - `sin` and its kin take an angle in any unit; `asin` and its kin give one, in radians;
//! - `exp` and `log` take a quantity whose unit reduces to a plain number, such as `h ν / (k T)`;
//! - `sqrt` and `cbrt` take the root of the unit too;
//! - `hypot`, `min`, `max` and `sum` give the first quantity's unit, to which the others convert,
//!   as `a + b` does;
//! - `floor`, `ceil`, `trunc` and `round` keep the unit and give a quantity, whose number is a
//!   float, where a plain number gives an `int`;
//! - `isnan`, `isinf` and `isfinite` ask about the number, whatever the unit;
//! - `float` and `int` take only a quantity whose unit reduces to a plain number.

use super::super::Body;
use super::super::units::Side;
use crate::units::conversion_unasked;
use syntax::NodeId;
use types::{
    BaseUnit, Conversion, Dimension, Exponent, Key, Primitive, Type, TypeKind, Unit, UnitStep,
};

/// What a function of `math` does with its arguments' units.
#[derive(Clone, Copy)]
enum Rule {
    /// Takes an angle, converted to radians, and gives a dimensionless quantity, as `sin`.
    OfAngle,
    /// Takes plain numbers and gives an angle in radians, as `asin`.
    ToAngle,
    /// Takes plain numbers and gives one, as `exp`.
    Plain,
    /// The root of this degree, of the number and of its unit, as `sqrt`.
    Root(i32),
    /// Takes quantities of one kind and gives the first one's unit, as `hypot`.
    OneKind,
    /// Takes two quantities of one kind and gives an angle in radians, as `atan2`.
    Direction,
    /// Reads the second argument's sign alone, whatever its unit: `copysign`.
    Sign,
    /// Asks about the number and gives a `bool`, as `isnan`.
    Test,
    /// `base ** exponent`: `pow`.
    Power,
}

/// What `member` of `math` does with units, or `None` for a function that takes none, such as
/// `fma`.
fn rule(member: &str) -> Option<Rule> {
    Some(match member {
        "sin" | "cos" | "tan" | "sinh" | "cosh" | "tanh" => Rule::OfAngle,
        "asin" | "acos" | "atan" | "asinh" | "acosh" | "atanh" => Rule::ToAngle,
        "exp" | "exp2" | "expm1" | "log" | "log2" | "log10" | "log1p" | "erf" | "erfc"
        | "gamma" | "lgamma" => Rule::Plain,
        "sqrt" => Rule::Root(2),
        "cbrt" => Rule::Root(3),
        "fabs" | "floor" | "ceil" | "trunc" | "hypot" | "fmod" => Rule::OneKind,
        "atan2" => Rule::Direction,
        "copysign" => Rule::Sign,
        "isnan" | "isinf" | "isfinite" => Rule::Test,
        "pow" => Rule::Power,
        _ => return None,
    })
}

impl<'db> Body<'db> {
    /// Makes the quantities among `types`, the types of `arguments` of the call `node` of
    /// `math.<member>`, the plain numbers the function computes with, and returns the unit of its
    /// result, the plain number one for `sin`: `None` for a `bool`, or when no argument is a
    /// quantity.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting an argument whose unit the function cannot take,
    /// such as `sin` of a length.
    pub(in super::super) fn math_units(
        &mut self,
        (node, member): (NodeId, &str),
        arguments: &[NodeId],
        types: &mut [Type<'db>],
    ) -> Result<Option<Unit>, Type<'db>> {
        if !self.any_unit(types) {
            return Ok(None);
        }
        let Some(rule) = rule(member) else {
            let message = format!("`{member}` of a quantity is not built yet");
            let hint = "call it on the numbers, `.value` or `.to_value(...)`";
            return Err(self
                .lowerer
                .error(node, &message, "a value with a unit", Some(hint)));
        };
        // Rounded, a magnitude is one still, as with `round`.
        if !matches!(rule, Rule::Test) && !matches!(member, "floor" | "ceil" | "trunc") {
            self.no_reference(member, arguments, types)?;
        }
        let number = Unit::number();
        let radian = Unit::base(BaseUnit::Radian);
        let first = self.first_unit(types);
        let one_kind = if types
            .iter()
            .any(|&ty| matches!(self.side(ty), Side::Number))
        {
            number.clone()
        } else {
            first.clone()
        };
        let (target, result) = match rule {
            Rule::OfAngle => (radian, number),
            Rule::ToAngle => (number, radian),
            Rule::Plain => (number.clone(), number),
            Rule::Root(degree) => {
                let root = Exponent::new(1, degree).and_then(|power| first.power(power));
                let Some(root) = root else {
                    return Err(self.unit_out_of_range(node));
                };
                (first, root)
            }
            Rule::OneKind => (one_kind.clone(), one_kind),
            Rule::Direction => (one_kind, radian),
            Rule::Sign => {
                let result = self.quantity_parts(types[0]).map(|(_, unit)| unit);
                self.take_numbers(types);
                return Ok(result);
            }
            Rule::Test => {
                self.take_numbers(types);
                return Ok(None);
            }
            Rule::Power => return self.power_units(node, arguments, types).map(Some),
        };
        self.numbers_in(node, member, (arguments, types), &target)?;
        Ok(Some(result))
    }

    /// The unit of `pow(base, exponent)` at `node`, or of `base ** exponent`, whose `types` become
    /// the plain numbers it computes with: the base's unit raised to the exponent when the compiler
    /// knows it, and a plain number when only the exponent has a unit.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting an exponent that does not reduce to a plain
    /// number, or a unit out of range.
    pub(in super::super) fn power_units(
        &mut self,
        node: NodeId,
        arguments: &[NodeId],
        types: &mut [Type<'db>],
    ) -> Result<Unit, Type<'db>> {
        let number = Unit::number();
        let raised = match self.quantity_parts(types[0]) {
            Some((_, unit)) if self.quantity_parts(types[1]).is_none() => {
                self.raised(arguments[1], &unit)
            }
            // Between two quantities both reduce to plain numbers, since a power with a unit is
            // not one the compiler can apply to a unit.
            Some(_) => {
                self.numbers_in(
                    node,
                    "**",
                    (&arguments[..1], &mut types[..1]),
                    &Unit::number(),
                )?;
                Some(number.clone())
            }
            None => Some(number.clone()),
        };
        self.numbers_in(node, "**", (&arguments[1..], &mut types[1..]), &number)?;
        self.take_numbers(types);
        raised.ok_or_else(|| self.unit_out_of_range(node))
    }

    /// The type of `degrees(angle)` and `radians(angle)` at `node`, whose one argument has the
    /// type `ty`: the angle in that unit, one conversion, as `NumPy`'s give for a quantity. `None`
    /// for a plain number and any other function.
    pub(in super::super) fn angle_in(
        &mut self,
        (node, member): (NodeId, &str),
        argument: NodeId,
        ty: Type<'db>,
    ) -> Option<Type<'db>> {
        let (value, unit) = self.quantity_parts(ty)?;
        let radian = Unit::base(BaseUnit::Radian);
        let target = match member {
            "radians" => radian,
            "degrees" => {
                let scale = std::f64::consts::PI / 180.0;
                let degree = types::Decomposed::new(scale, Dimension::base(BaseUnit::Radian))?;
                Unit::named("deg", degree)
            }
            _ => return None,
        };
        let Ok(conversion) = unit.conversion(&target) else {
            return Some(self.wrong_unit(argument, member, &unit, &target));
        };
        self.unit_read(node, argument, conversion);
        Some(self.quantity(value, target))
    }

    /// Records that the value of `node` is that of `inner` through `conversion`, for lowering.
    pub(super) fn unit_read(&mut self, node: NodeId, inner: NodeId, conversion: Conversion) {
        self.typed.units.insert(
            Key(node),
            UnitStep {
                inner: Some(Key(inner)),
                conversion: (!conversion.is_identity()).then_some(conversion),
            },
        );
    }

    /// Checks that no quantity among `types`, the types of `arguments` of the function `name`, is
    /// a logarithm with a reference, of which the function has no unit to give.
    ///
    /// # Errors
    ///
    /// The unknown type, after reporting one that is.
    fn no_reference(
        &mut self,
        name: &str,
        arguments: &[NodeId],
        types: &[Type<'db>],
    ) -> Result<(), Type<'db>> {
        for (&argument, &ty) in arguments.iter().zip(types) {
            if let Some((_, unit)) = self.held_unit(ty)
                && let Some(error) = self.magnitude_refused(argument, name, &unit)
            {
                return Err(error);
            }
        }
        Ok(())
    }

    /// The unit of the first quantity among `types`, or the plain number one when there is none.
    fn first_unit(&self, types: &[Type<'db>]) -> Unit {
        types
            .iter()
            .find_map(|&ty| self.quantity_parts(ty).map(|(_, unit)| unit))
            .unwrap_or_else(Unit::number)
    }

    /// Whether any of `types` is a unit or a quantity.
    fn any_unit(&self, types: &[Type<'db>]) -> bool {
        types
            .iter()
            .any(|&ty| matches!(self.side(ty), Side::Quantity(..) | Side::Unit(_)))
    }

    /// Makes each quantity among `types` the type of its number, in its own unit.
    fn take_numbers(&self, types: &mut [Type<'db>]) {
        for ty in types {
            if let Some((value, _)) = self.quantity_parts(*ty) {
                *ty = value;
            }
        }
    }

    /// Converts each quantity among `arguments`, of types `types`, to `target` and makes its type
    /// that of its number, for the call `node` of `name`.
    ///
    /// # Errors
    ///
    /// The unknown type, after reporting a quantity of another kind, or a unit given alone.
    fn numbers_in(
        &mut self,
        node: NodeId,
        name: &str,
        (arguments, types): (&[NodeId], &mut [Type<'db>]),
        target: &Unit,
    ) -> Result<(), Type<'db>> {
        for (&argument, ty) in arguments.iter().zip(types) {
            match self.side(*ty) {
                Side::Quantity(value, unit) => {
                    if conversion_unasked(&unit, target).is_none() {
                        return Err(self.wrong_unit(argument, name, &unit, target));
                    }
                    self.converts(node, (argument, *ty), &unit, target);
                    *ty = value;
                }
                Side::Unit(_) => return Err(self.unit_alone(argument, name)),
                Side::Number | Side::Other => {}
            }
        }
        Ok(())
    }

    /// Reports the argument `argument` of `name`, a unit with no number.
    fn unit_alone(&mut self, argument: NodeId, name: &str) -> Type<'db> {
        let message = format!("`{name}` takes a number or a quantity, and this is a unit alone");
        self.lowerer.error(
            argument,
            &message,
            "a unit",
            Some("give it a number, such as `1.0 * u.km`"),
        )
    }

    /// Reports the argument `argument` of `name`, a quantity in `unit` where `name` takes one of
    /// the kind of `target`.
    fn wrong_unit(
        &mut self,
        argument: NodeId,
        name: &str,
        unit: &Unit,
        target: &Unit,
    ) -> Type<'db> {
        let angle = Dimension::base(BaseUnit::Radian);
        let wanted = if target.is_dimensionless() {
            "a plain number".to_owned()
        } else if target.decomposed().dimension() == angle {
            "an angle".to_owned()
        } else {
            format!("a quantity of the kind of `{target}`")
        };
        let message = format!("`{name}` takes {wanted}, not a quantity in `{unit}`");
        let mut hint = if unit.is_open() {
            format!("nothing is known of the unit parameter in `{unit}`")
        } else {
            format!("`{unit}` reduces to `{}`", unit.decomposed())
        };
        if target.is_dimensionless() {
            hint.push_str("; its number is `.value`, or `.to_value(...)` in a unit you name");
        }
        self.lowerer
            .error(argument, &message, "another kind of unit", Some(&hint))
    }

    /// `ty` with the quantities a sequence or a tuple holds made their numbers, and the unit of the
    /// first: `list[Quantity[u.km]]` is `list[f64]` and `km`. `None` when it holds none, or units
    /// that differ, as the parts of a tuple may.
    fn held_unit(&self, ty: Type<'db>) -> Option<(Type<'db>, Unit)> {
        match ty.kind(self.db) {
            TypeKind::Quantity { value, unit } => Some((*value, unit.clone())),
            TypeKind::List(item) => {
                let (value, unit) = self.quantity_parts(*item)?;
                Some((Type::new(self.db, TypeKind::List(value)), unit))
            }
            _ => None,
        }
    }

    /// Makes the quantities among `types`, the types of `arguments`, the plain numbers the
    /// built-in `name` computes with, and returns the unit of its result, none for a number
    /// conversion, which gives a plain number. `None` when no argument has a unit or the built-in
    /// is not one this module knows.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting an argument whose unit the built-in cannot take.
    pub(in super::super) fn builtin_units(
        &mut self,
        (node, name): (NodeId, &str),
        arguments: &[NodeId],
        types: &mut [Type<'db>],
    ) -> Option<Result<Option<Unit>, Type<'db>>> {
        let conversion = Primitive::from_name(name).is_some();
        if !conversion && !matches!(name, "min" | "max" | "sum" | "round") {
            return None;
        }
        let held = types.iter().find_map(|&ty| self.held_unit(ty));
        if held.is_none() && !self.any_unit(types) {
            return None;
        }
        if name == "sum"
            && let Err(error) = self.no_reference(name, arguments, types)
        {
            return Some(Err(error));
        }
        let plain = types
            .iter()
            .any(|&ty| matches!(self.side(ty), Side::Number));
        let target = match held {
            // `round(q, 2)` and `min(ratio, 1.0)`: the count of digits is a number beside any unit,
            // and any other needs the unit to be a plain number.
            Some((_, unit)) if !conversion && (!plain || name == "round") => unit,
            _ => Unit::number(),
        };
        for position in 0..types.len() {
            if let TypeKind::List(_) = types[position].kind(self.db)
                && let Some((value, unit)) = self.held_unit(types[position])
            {
                if unit != target {
                    let (argument, name) = (arguments[position], name.to_owned());
                    return Some(Err(self.wrong_unit(argument, &name, &unit, &target)));
                }
                types[position] = value;
            }
        }
        if let Err(error) = self.numbers_in(node, name, (arguments, types), &target) {
            return Some(Err(error));
        }
        Some(Ok((!conversion).then_some(target)))
    }
}

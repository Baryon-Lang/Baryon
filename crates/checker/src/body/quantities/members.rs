//! The attributes and methods that need only the unit: `q.si`, `q.cgs` and `q.decompose()` of a
//! quantity or a unit, and a unit's own `to`, `is_equivalent`, `to_string` and
//! `physical_type` (decision 0078, roadmap 3.35.1).
//!
//! Each is worked out here from the type. What changes a value is recorded as the unit step it
//! is; a text or a `bool` is a constant that lowering writes from the type.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::operator_methods::Operand;
use super::super::units::Side;
use super::systems;
use database::File;
use syntax::{NodeId, Role, SyntaxKind};
use types::{BaseUnit, Call, Callee, Conversion, Dimension, Key, Primitive, Type, TypeKind, Unit};

/// The library file that defines `PhysicalType`, what `unit.physical_type` gives.
const KIND_FILE: &str = "astrobaryon_units_shown";

/// The library file that defines `EquivalentUnits`, what `unit.find_equivalent_units()` gives.
const ALIKE_FILE: &str = "astrobaryon_units_alike";

/// The unit `simplify` makes of `unit`; of a logarithm with a reference, `mag(AB)`, the logarithm
/// whose reference is what it makes of that one, `mag(kg / s2)`, as `AstroPy` has it.
fn in_simplest(unit: &Unit, simplify: impl Fn(&Unit) -> Option<Unit>) -> Option<Unit> {
    match unit.reference() {
        Some(reference) => unit.without_reference().logarithm_of(&simplify(reference)?),
        None => simplify(unit),
    }
}

impl<'db> Body<'db> {
    /// The type of `value.si`, `value.cgs` or `value.physical_type` at `node`, on a quantity or a
    /// unit, or of `value.physical`, the flux a magnitude stands for in the unit it is counted
    /// from; `None` for any other name or value.
    pub(in super::super) fn unit_attribute(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        name: &str,
    ) -> Option<Type<'db>> {
        let unit = match self.side(value.1) {
            Side::Unit(unit) | Side::Quantity(_, unit) => unit,
            Side::Number | Side::Other => return None,
        };
        if name == "physical" && unit.is_logarithmic() {
            let flux = unit.reference().cloned().unwrap_or_else(Unit::number);
            return matches!(self.side(value.1), Side::Quantity(..))
                .then(|| self.quantity_in(node, value, &unit, flux));
        }
        let Some(system) = systems::system(name) else {
            if name != "physical_type" || !matches!(self.side(value.1), Side::Unit(_)) {
                return None;
            }
            let kind = self.library_class_in(KIND_FILE, "PhysicalType")?;
            let kind = kind.kind(self.db).clone();
            return Some(self.unit_answer(node, "Unit.physical_type", &[value.0], kind));
        };
        let target = in_simplest(&unit, |unit| system.simplest(unit));
        if let Some(target) = target {
            return Some(self.in_unit(node, value, &unit, target));
        }
        let message = format!(
            "`{unit}` has no {} form: it reduces to `{}`",
            name.to_uppercase(),
            unit.decomposed()
        );
        Some(
            self.lowerer
                .error(node, &message, "no such unit in the system", None),
        )
    }

    /// The type of the call `node` of `u.get_physical_type(value)`, the item `item`, for a unit or
    /// a quantity: `value.unit.physical_type`. `None` for any other item or argument, which the
    /// library's own function takes.
    pub(in super::super) fn physical_type_called(
        &mut self,
        node: NodeId,
        item: (File, NodeId),
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let value = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            (&[value], []) => value,
            (&[], &[(keyword, value)]) if self.tree.text(keyword, self.text) == "obj" => value,
            _ => return None,
        };
        if self.library_function(KIND_FILE, "get_physical_type") != Some(item) {
            return None;
        }
        let found = self.expression(value, None);
        if !matches!(self.side(found), Side::Unit(_) | Side::Quantity(..)) {
            return None;
        }
        let kind = self.library_class_in(KIND_FILE, "PhysicalType")?;
        let kind = kind.kind(self.db).clone();
        Some(self.unit_answer(node, "Unit.physical_type", &[value], kind))
    }

    /// Whether `node` is `unit.physical_type`, a text made where it is read.
    pub(in super::super) fn is_physical_type(&self, node: NodeId) -> bool {
        self.typed.calls.get(&Key(node)).is_some_and(
            |call| matches!(&call.callee, Callee::Builtin(name) if name == "Unit.physical_type"),
        )
    }

    /// The type of the call `node` of `value.name(arguments)` for the methods this module knows,
    /// on a quantity or a unit; `None` for any other.
    pub(in super::super) fn unit_method(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let (unit, alone) = match self.side(value.1) {
            Side::Unit(unit) => (unit, true),
            Side::Quantity(_, unit) => (unit, false),
            Side::Number | Side::Other => return None,
        };
        let positional = arguments.positional.as_slice();
        let plain = arguments.keywords.is_empty();
        match (name, positional) {
            ("decompose", []) if plain => {
                let target = in_simplest(&unit, systems::decomposed);
                Some(match target {
                    Some(target) => self.in_unit(node, value, &unit, target),
                    None => self.unit_out_of_range(node),
                })
            }
            ("decompose", _) => Some(self.decomposed_into(node, value, &unit, arguments)),
            ("to", &[target]) if alone && plain => {
                let Some(target) = self.unit_argument(target, "to") else {
                    return Some(self.lowerer.unknown());
                };
                Some(self.number_in(node, value.0, &unit, &target, None))
            }
            ("to", &[target, number]) if alone && plain => {
                let Some(target) = self.unit_argument(target, "to") else {
                    return Some(self.lowerer.unknown());
                };
                let found = if self.tree.kind(number) == SyntaxKind::List {
                    self.listed_numbers(number)
                } else {
                    let float = self.unit_number();
                    self.expression(number, Some(float))
                };
                let found = match found.kind(self.db) {
                    TypeKind::List(_) => self.listed_array((number, found)).unwrap_or(found),
                    _ => found,
                };
                Some(self.number_in(node, number, &unit, &target, Some(found)))
            }
            ("is_equivalent", &[target]) if plain => {
                if self.unit_argument(target, "is_equivalent").is_none() {
                    return Some(self.lowerer.unknown());
                }
                let answer = TypeKind::Primitive(Primitive::Bool);
                Some(self.unit_answer(node, "Unit.is_equivalent", &[value.0, target], answer))
            }
            ("to_string", _) => Some(self.unit_to_string(node, value, arguments)),
            ("find_equivalent_units", _) if alone && unit.reference().is_none() => {
                Some(self.units_alike(node, value.0, arguments))
            }
            _ => None,
        }
    }

    /// The type of the call `node` of `unit.find_equivalent_units(include_prefix_units=True)`, the
    /// list of the units of the kind of `unit` (roadmap 3.35.16). Reports any other argument, and
    /// one that is not written out.
    fn units_alike(&mut self, node: NodeId, unit: NodeId, arguments: &Arguments) -> Type<'db> {
        let written = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            ([], []) => Some("False"),
            ([], &[(keyword, prefixed)])
                if self.tree.text(keyword, self.text) == "include_prefix_units" =>
            {
                Some(self.tree.text(prefixed, self.text))
            }
            _ => None,
        };
        let question = match written {
            Some("False") => "Unit.alike",
            Some("True") => "Unit.alike/prefixed",
            _ => {
                self.untyped(arguments);
                return self.lowerer.error(
                    node,
                    "`find_equivalent_units` takes only `include_prefix_units`, `True` or `False`",
                    "wrong arguments",
                    Some("for example `u.m.find_equivalent_units(include_prefix_units=True)`"),
                );
            }
        };
        let Some(alike) = self.library_class_in(ALIKE_FILE, "EquivalentUnits") else {
            return self.lowerer.unknown();
        };
        let alike = alike.kind(self.db).clone();
        self.unit_answer(node, question, &[unit], alike)
    }

    /// The type of the call `node` of `value.decompose(bases=[u.cm, u.g])`, where `value` is a
    /// quantity or a unit in `unit`: it in powers of those units, or of a system's base units,
    /// `bases=u.cgs.bases` (roadmap 3.35.14). Reports any other argument, and a base unit that is
    /// not among them.
    fn decomposed_into(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        unit: &Unit,
        arguments: &Arguments,
    ) -> Type<'db> {
        let given = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            (&[bases], &[]) => Some(bases),
            (&[], &[(keyword, bases)]) if self.tree.text(keyword, self.text) == "bases" => {
                Some(bases)
            }
            _ => None,
        };
        let Some(given) = given else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`decompose` takes the units to write a value in, `bases`",
                "wrong arguments",
                Some("for example `q.decompose(bases=[u.cm, u.g, u.s])`"),
            );
        };
        let Some(bases) = self.base_units(given) else {
            return self.lowerer.unknown();
        };
        match systems::decomposed_into(unit.reference().unwrap_or(unit), &bases) {
            Ok((target, factor)) => {
                // A magnitude keeps its logarithm and has its reference in those units.
                match unit.without_reference().logarithm_of(&target) {
                    Some(target) if unit.reference().is_some() => {
                        self.in_unit(node, value, unit, target)
                    }
                    _ => self.in_unit_by(node, value, factor, target),
                }
            }
            Err(None) => self.unit_out_of_range(node),
            Err(Some(base)) => {
                let message = format!(
                    "`{unit}` has `{}` in it, which none of `bases` measures",
                    base.symbol()
                );
                let hint = format!("add a unit of its kind, such as `u.{}`", base.symbol());
                self.lowerer
                    .error(given, &message, "a base unit is missing", Some(&hint))
            }
        }
    }

    /// The units that `bases` lists, each of one base kind such as `u.cm`: a list or a tuple
    /// written out, or `u.cgs.bases`. `None` after reporting anything else.
    fn base_units(&mut self, bases: NodeId) -> Option<Vec<Unit>> {
        let system = (self.tree.kind(bases) == SyntaxKind::Attribute)
            .then(|| self.tree.text(bases, self.text))
            .and_then(|text| text.strip_suffix(".bases"))
            .and_then(|text| systems::system(text.rsplit('.').next()?));
        if let Some(system) = system {
            return Some(system.base_units());
        }
        if !matches!(self.tree.kind(bases), SyntaxKind::List | SyntaxKind::Tuple) {
            self.expression(bases, None);
            self.lowerer.error(
                bases,
                "`bases` is a list of units, written out",
                "not such a list",
                Some("for example `bases=[u.cm, u.g, u.s]` or `bases=u.cgs.bases`"),
            );
            return None;
        }
        let items: Vec<NodeId> = self.tree.children_with(bases, Role::Item).collect();
        let mut units = Vec::new();
        for item in items {
            let unit = self.unit_argument(item, "decompose")?;
            let kind = unit.decomposed().dimension();
            if !BaseUnit::ALL
                .into_iter()
                .any(|base| kind == Dimension::base(base))
            {
                let message = format!("`{unit}` is not a unit of one base kind");
                let hint = "each of `bases` is a unit of length, mass, time, current, temperature, \
                            amount, light or angle, such as `u.cm`";
                self.lowerer
                    .error(item, &message, "made of several", Some(hint));
                return None;
            }
            units.push(unit);
        }
        Some(units)
    }

    /// The type of `node`, which is `value` in `target`, a unit of the kind of `unit`, its own:
    /// the quantity converted, or for a unit alone `target` with the scale it has, `1000 m / s`.
    pub(super) fn in_unit(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        unit: &Unit,
        target: Unit,
    ) -> Type<'db> {
        if matches!(self.side(value.1), Side::Quantity(..)) {
            return self.quantity_in(node, value, unit, target);
        }
        let scaled = in_simplest(unit, |unit| {
            let target = target.reference().unwrap_or(&target);
            target.scaled(unit.conversion_factor(target).ok()?)
        });
        self.unit_type(node, scaled)
    }

    /// The type of `node`, which is the quantity `value` converted from `unit` to `target`, or
    /// the unknown type after reporting two units of different kinds.
    pub(super) fn quantity_in(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        unit: &Unit,
        target: Unit,
    ) -> Type<'db> {
        let (Side::Quantity(number, _), Ok(conversion)) =
            (self.side(value.1), unit.conversion(&target))
        else {
            self.different_kinds(node, unit, &target);
            return self.lowerer.unknown();
        };
        self.unit_read(node, value.0, conversion);
        self.quantity(number, target)
    }

    /// The type of `node`, which is `value` converted to `target` by a multiplication by `factor`.
    fn in_unit_by(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        factor: f64,
        target: Unit,
    ) -> Type<'db> {
        let Side::Quantity(number, _) = self.side(value.1) else {
            return self.unit_type(node, target.scaled(factor));
        };
        self.unit_read(node, value.0, Conversion::scale(factor));
        self.quantity(number, target)
    }

    /// The type of `unit.to(target, number)`, the call `node`: the number, or the array of
    /// them, at `inner`, times the factor between the units. With no number it is one, which is
    /// what a unit is as a value, so `inner` is the unit.
    pub(super) fn number_in(
        &mut self,
        node: NodeId,
        inner: NodeId,
        unit: &Unit,
        target: &Unit,
        found: Option<Type<'db>>,
    ) -> Type<'db> {
        let Ok(conversion) = unit.conversion(target) else {
            self.different_kinds(node, unit, target);
            return self.lowerer.unknown();
        };
        let ty = found.map_or_else(|| self.unit_number(), |ty| self.floats_of(ty));
        if !crate::units::holds_floats(self.db, ty) {
            if matches!(ty.kind(self.db), TypeKind::Unknown) {
                return ty;
            }
            let message = format!(
                "`to` converts a float or an array of floats, found `{}`",
                self.show(ty)
            );
            let hint = "convert the numbers first, such as `f64(n)`";
            return self
                .lowerer
                .error(inner, &message, "not a float type", Some(hint));
        }
        self.unit_read(node, inner, conversion);
        // Whole numbers become floats by the multiplication, so they have one by 1 too.
        if found.is_some_and(|found| found != ty)
            && let Some(step) = self.typed.units.get_mut(&Key(node))
        {
            step.conversion = Some(conversion);
        }
        ty
    }

    /// The type of the whole numbers `ty` once they are floats, as `AstroPy` converts them:
    /// `Array[f64, 1]` for an `Array[int, 1]`. Any other type is itself.
    fn floats_of(&self, ty: Type<'db>) -> Type<'db> {
        let whole =
            |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Integer(_)));
        match *ty.kind(self.db) {
            _ if whole(ty) => self.unit_number(),
            TypeKind::Array { element, rank } if whole(element) => {
                let element = self.unit_number();
                Type::new(self.db, TypeKind::Array { element, rank })
            }
            _ => ty,
        }
    }

    /// The unit the argument `node` of the method `name` is; `None` after reporting any other
    /// value.
    pub(super) fn unit_argument(&mut self, node: NodeId, name: &str) -> Option<Unit> {
        let found = self.unit_or_text(node);
        match self.side(found) {
            Side::Unit(unit) => Some(unit),
            _ if matches!(found.kind(self.db), TypeKind::Unknown) => None,
            _ => {
                let message = format!("`{name}` takes a unit, found `{}`", self.show(found));
                let hint = match name {
                    "Quantity" => "for example `Quantity(5.0, u.km)`".to_owned(),
                    "mag" => "for example `u.mag(u.ct / u.s)`".to_owned(),
                    _ => format!("for example `u.km.{name}(u.m)`"),
                };
                self.lowerer
                    .error(node, &message, "not a unit", Some(&hint));
                None
            }
        }
    }

    /// Records `node` as the built-in `name` of `arguments`, which lowering answers from their
    /// types alone, and returns its type, of kind `kind`.
    pub(in super::super) fn unit_answer(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &[NodeId],
        kind: TypeKind<'db>,
    ) -> Type<'db> {
        let call = Call {
            callee: Callee::Builtin(name.to_owned()),
            type_arguments: Vec::new(),
            arguments: arguments.iter().map(|&node| Some(Key(node))).collect(),
        };
        self.typed.calls.insert(Key(node), call);
        Type::new(self.db, kind)
    }
}

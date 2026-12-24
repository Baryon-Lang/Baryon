//! What a quantity offers besides arithmetic (decision 0078, roadmap 3.35): its `value` and
//! `unit`, `to` and `to_value`, and, for a quantity that stores an array, the array's own
//! indexing, length, loop and the methods whose result's unit is known.
//!
//! The array rules never see a unit. Where a quantity's array is indexed or reduced, the
//! checker looks at the array it stores ([`Body::unit_view`]) and puts the unit back on the
//! result ([`Body::with_unit`]). Anything whose unit is not built yet is reported rather than
//! computed without one: a built-in such as `f64(distance)`, or a method such as `var`.

mod closeness;
mod equivalencies;
mod standing;

use super::Body;
use super::operator_methods::Operand;
use super::units::Side;
use crate::units::holds_floats;
use syntax::{NodeId, Operator, Role};
use types::{Declaration, Integer, Item, Key, Primitive, Type, TypeKind, Unit, UnitStep};

/// The array methods whose result is in the array's own unit.
const KEEPS_UNIT: [&str; 10] = [
    "sum",
    "mean",
    "min",
    "max",
    "std",
    "cumsum",
    "copy",
    "reshape",
    "transpose",
    "flatten",
];

/// The array methods whose result has no unit.
const NO_UNIT: [&str; 2] = ["argmin", "argmax"];

impl<'db> Body<'db> {
    /// Whether the item `name` of `file` is a constant that is a unit, such as `km`, or a
    /// quantity, such as `c` (roadmap 3.35.2), whose attributes are a unit's or a quantity's
    /// and not a class's.
    pub(super) fn is_unit_constant(&self, file: database::File, name: NodeId) -> bool {
        let item = Item::new(self.db, self.lowerer.package, file, name);
        matches!(
            &self.db.declaration(item).declaration,
            Declaration::Constant { ty, .. }
                if matches!(ty.kind(self.db), TypeKind::Unit(_) | TypeKind::Quantity { .. })
        )
    }

    /// `ty` as the unit rules let the array rules see it: the array a quantity stores, with
    /// its unit, or `ty` itself and no unit. Indexing, `len`, a loop and the methods in
    /// [`KEEPS_UNIT`] work on the array, and [`with_unit`](Self::with_unit) puts the unit
    /// back on what they give.
    pub(super) fn unit_view(&self, ty: Type<'db>) -> (Type<'db>, Option<Unit>) {
        match self.quantity_parts(ty) {
            Some((value, unit))
                if matches!(
                    value.kind(self.db),
                    TypeKind::Array { .. } | TypeKind::Fixed { .. }
                ) =>
            {
                (value, Some(unit))
            }
            _ => (ty, None),
        }
    }

    /// Whether `node` is `q.value` on a quantity: its number, stored where `q` is, so the
    /// same place as `q` (roadmap 1.9.1106). As a field step it overlapped nothing, and a call
    /// given `q.value` and `q[0]` got two `noalias` pointers to one element.
    pub(super) fn is_quantity_value(&self, node: NodeId) -> bool {
        self.tree
            .child(node, Role::Attribute)
            .is_some_and(|name| self.tree.text(name, self.text) == "value")
            && self
                .tree
                .child(node, Role::Value)
                .and_then(|value| self.typed.expression(value))
                .is_some_and(|ty| self.quantity_parts(ty).is_some())
    }

    /// `result` in `unit` when it is a float or an array of floats, as an element or a sum
    /// of a quantity's array is; `result` itself with no unit or for any other type.
    pub(super) fn with_unit(&self, result: Type<'db>, unit: Option<Unit>) -> Type<'db> {
        match unit {
            Some(unit) if holds_floats(self.db, result) => self.quantity(result, unit),
            _ => result,
        }
    }

    /// The array a method `name` is looked up on when `base` is an array quantity, with the
    /// unit its result takes; `None` after reporting a method whose result's unit is not
    /// built yet, such as `var`, whose unit is the square.
    pub(super) fn unit_method_view(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
    ) -> Option<(Type<'db>, Option<Unit>)> {
        let (value, unit) = self.unit_view(base);
        if unit.is_none() || KEEPS_UNIT.contains(&name) {
            return Some((value, unit));
        }
        if NO_UNIT.contains(&name) {
            return Some((value, None));
        }
        let message = format!("`{name}` on a quantity is not built yet");
        let hint =
            format!("call it on the numbers, `.value.{name}(...)`, and give the result its unit");
        self.lowerer
            .error(node, &message, "not built yet", Some(&hint));
        None
    }

    /// Reports the target `target`, of type `held`, when it is a quantity's `value` or
    /// `unit`, as in `distance.value = 3.0`, and returns whether it did. Both are read from
    /// the quantity; a new quantity is built with `*`.
    pub(super) fn unit_part_changed(&mut self, target: NodeId, held: Type<'db>) -> bool {
        let part = self.typed.units.contains_key(&Key(target))
            || matches!(held.kind(self.db), TypeKind::Unit(_));
        if part {
            self.lowerer.error(
                target,
                "a quantity's `value` and `unit` cannot be assigned",
                "read from the quantity",
                Some("build a new quantity, such as `3.0 * u.km`, and assign that"),
            );
        }
        part
    }

    /// The type of the built-in `name` called with `arguments` of `types`, when
    /// one of them is a quantity or a unit and the unit rules decide the call: `len` of a
    /// quantity's array, `abs`, which keeps the unit, and an error for a built-in whose
    /// result's unit is not built yet, such as `f64(distance)`, which would drop the unit
    /// without a word. `None` leaves `print` and `str` to their own rules.
    pub(super) fn unit_builtin(
        &mut self,
        name: &str,
        arguments: &[NodeId],
        types: &[Type<'db>],
    ) -> Option<Type<'db>> {
        let position = types
            .iter()
            .position(|&ty| !matches!(self.side(ty), Side::Number | Side::Other))?;
        match (name, types) {
            ("print" | "str" | "repr", _) => None,
            // `abs` of a quantity is a quantity in the same unit, before the check of built-ins
            // given a kind they never take, which knows no units (roadmap 1.9.425).
            ("abs", &[ty]) => Some(ty),
            ("len", &[ty]) => {
                let int = Type::new(
                    self.db,
                    TypeKind::Primitive(Primitive::Integer(Integer::I64)),
                );
                let (array, _) = self.unit_view(ty);
                Some(self.length_of(arguments[0], array, int))
            }
            _ => {
                let message = format!(
                    "`{name}` does not take `{}` yet",
                    self.show(types[position])
                );
                Some(self.lowerer.error(
                    arguments[position],
                    &message,
                    "a value with a unit",
                    Some(
                        "pass its number, `.value` or `.to_value(...)`, and give the result \
                         its unit",
                    ),
                ))
            }
        }
    }

    /// The type of `-value` or `+value` at `node` when `value` is a quantity, which keeps its
    /// unit; `None` when it is not one. Any other operator on a quantity or a unit is reported.
    pub(super) fn unit_unary(
        &mut self,
        node: NodeId,
        operator: Operator,
        operand: Type<'db>,
    ) -> Option<Type<'db>> {
        match self.side(operand) {
            Side::Quantity(..) if matches!(operator, Operator::Negate | Operator::Plus) => {
                Some(operand)
            }
            Side::Quantity(..) | Side::Unit(_) => {
                let message = format!(
                    "`{}` does not apply to `{}`",
                    operator.symbol(),
                    self.show(operand)
                );
                Some(self.lowerer.error(
                    node,
                    &message,
                    "not an operation on units",
                    Some("a quantity takes `-` and `+`; a unit's own value takes neither"),
                ))
            }
            _ => None,
        }
    }

    /// Reports, at `node`, a variable that holds a quantity in one unit given a quantity in
    /// another, and returns whether the two types were that. A variable keeps its unit, as
    /// it keeps its type: only a place whose type the program wrote converts what it is given
    /// (decision 0078, point 4), so the change of unit is written out.
    pub(super) fn other_unit(&mut self, node: NodeId, held: Type<'db>, found: Type<'db>) -> bool {
        let (Some((_, unit)), Some((_, other))) =
            (self.quantity_parts(held), self.quantity_parts(found))
        else {
            return false;
        };
        if unit == other {
            return false;
        }
        if unit.conversion_factor(&other).is_err() {
            self.different_kinds(node, &other, &unit);
            return true;
        }
        let message =
            format!("this variable is in `{unit}`, so it cannot hold a value in `{other}`");
        let label = format!("in `{other}`");
        self.lowerer.error(
            node,
            &message,
            &label,
            Some(
                "a variable keeps the unit it first held; convert the value with `.to(...)`, \
                 or declare the variable with its unit, as in `span: Quantity[u.m] = ...`",
            ),
        );
        true
    }

    /// Reports, at the field or element `target`, which holds `held`, a quantity `found` in
    /// another unit that has no node of its own, one part of an unpacked value or a loop's
    /// next one, and returns whether it was that. A conversion is recorded on the value's node,
    /// so there is nowhere to record this one: it was recorded on the target, which kept its
    /// old value (issue #2093, roadmap 1.9.2100).
    pub(super) fn other_unit_unpacked(
        &mut self,
        target: NodeId,
        held: Type<'db>,
        found: Type<'db>,
    ) -> bool {
        let held = match held.kind(self.db) {
            TypeKind::Optional(inner) => *inner,
            _ => held,
        };
        let (Some((_, unit)), Some((_, other))) =
            (self.quantity_parts(held), self.quantity_parts(found))
        else {
            return false;
        };
        // Two spellings of one unit, `u.Hz` and `1.0 / u.s`, need no conversion, and two kinds
        // of unit are another error.
        let same = 1.0_f64.to_bits();
        if other
            .conversion_factor(&unit)
            .map_or(true, |factor| factor.to_bits() == same)
        {
            return false;
        }
        let message = format!("this target is in `{unit}`, so it cannot take a value in `{other}`");
        let label = format!("given a value in `{other}`");
        let hint = format!(
            "unpacking and a loop's target do not convert a unit: convert the value first with \
             `.to(...)`, or give it a name and assign that to this target on its own line, which \
             converts it to `{unit}`"
        );
        self.lowerer.error(target, &message, &label, Some(&hint));
        true
    }

    /// `found`, the type of a value with no node of its own, in the spelling of the unit of
    /// `held`, its target's type, when both spell one unit, such as `u.N * u.m` and `u.J`;
    /// any other type as it is. The number is the same, but changing the unit is recorded on
    /// the value's node, here the target, and gave a target that may be `None` the type of one
    /// that may not, which did not compile (issue #2095, roadmap 1.9.2101).
    pub(super) fn respelled(&self, held: Type<'db>, found: Type<'db>) -> Type<'db> {
        let held = match held.kind(self.db) {
            TypeKind::Optional(inner) => *inner,
            _ => held,
        };
        let (Some((_, unit)), Some((value, other))) =
            (self.quantity_parts(held), self.quantity_parts(found))
        else {
            return found;
        };
        match other.conversion_factor(&unit) {
            Ok(factor) if factor.to_bits() == 1.0_f64.to_bits() => self.quantity(value, unit),
            _ => found,
        }
    }

    /// The type of `value.name` at `node` when `value` is a quantity: `value`, its number in
    /// its own unit, or `unit`. `None` for any other name.
    pub(super) fn quantity_attribute(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        name: &str,
    ) -> Option<Type<'db>> {
        let (number, unit) = self.quantity_parts(value.1)?;
        match name {
            "value" => {
                self.typed.units.insert(
                    Key(node),
                    UnitStep {
                        inner: Some(Key(value.0)),
                        factor: None,
                    },
                );
                Some(number)
            }
            "unit" => Some(Type::new(self.db, TypeKind::Unit(unit))),
            _ => None,
        }
    }

    /// The type of the call `node`, `value.to(unit)` or `value.to_value(unit)`, on a
    /// quantity, with `target` the type of its one argument. `None` when `name` is neither
    /// method.
    pub(super) fn quantity_conversion(
        &mut self,
        node: NodeId,
        value: Operand<'db>,
        name: &str,
        target: Option<Operand<'db>>,
    ) -> Option<Type<'db>> {
        if !matches!(name, "to" | "to_value") {
            return None;
        }
        let (number, unit) = self.quantity_parts(value.1)?;
        let target_unit = target.and_then(|(_, ty)| match ty.kind(self.db) {
            TypeKind::Unit(unit) => Some(unit.clone()),
            _ => None,
        });
        let Some(target_unit) = target_unit else {
            let message = format!("`{name}` takes the unit to convert to");
            let hint = format!("for example `distance.{name}(u.m)`");
            return Some(
                self.lowerer
                    .error(node, &message, "not one unit", Some(&hint)),
            );
        };
        let Ok(factor) = unit.conversion_factor(&target_unit) else {
            self.different_kinds(node, &unit, &target_unit);
            return Some(self.lowerer.unknown());
        };
        let changes = factor.to_bits() != 1.0_f64.to_bits();
        self.typed.units.insert(
            Key(node),
            UnitStep {
                inner: Some(Key(value.0)),
                factor: changes.then(|| factor.to_bits()),
            },
        );
        Some(if name == "to" {
            self.quantity(number, target_unit)
        } else {
            number
        })
    }
}

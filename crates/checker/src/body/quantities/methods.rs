//! The methods of a quantity's array (decision 0078, roadmap 3.35 and 3.35.1): each is the
//! array's own method on the plain numbers, and this module says which unit its result has, and
//! converts an argument that has a unit, `flux.clip(0.0 * u.Jy, 5.0 * u.mJy)`, to the array's.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::units::Side;
use syntax::{NodeId, SyntaxKind};
use types::{Exponent, Type, TypeKind, Unit};

/// The array methods whose result is in the array's own unit.
const KEEPS_UNIT: [&str; 16] = [
    "sum",
    "mean",
    "min",
    "max",
    "std",
    "cumsum",
    "copy",
    "reshape",
    "round",
    "clip",
    "unique",
    "fill",
    "transpose",
    "flatten",
    "dropna",
    "fillna",
];

/// The array methods whose result has no unit.
const NO_UNIT: [&str; 6] = ["argmin", "argmax", "argsort", "nunique", "isna", "notna"];

impl<'db> Body<'db> {
    /// The array a method `name` is looked up on when `base` is an array quantity, with the
    /// unit its result takes; `None` after reporting a method whose result has no unit the
    /// compiler can know, such as `prod`, whose unit depends on how many elements there are.
    pub(in super::super) fn unit_method_view(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
    ) -> Option<(Type<'db>, Option<Unit>)> {
        let (value, unit) = self.unit_view(base);
        let Some(unit) = unit else {
            return Some((value, None));
        };
        if unit.reference().is_some() && (KEEPS_UNIT.contains(&name) || name == "var") {
            if let Some(kept) = Self::magnitude_method_unit(name, &unit) {
                return Some((value, Some(kept)));
            }
            self.magnitude_refused(node, name, &unit);
            return None;
        }
        if KEEPS_UNIT.contains(&name) {
            return Some((value, Some(unit)));
        }
        if NO_UNIT.contains(&name) {
            return Some((value, None));
        }
        // The mean of the squares, so in the square of the unit.
        if name == "var" {
            let square = Exponent::whole(2).and_then(|two| unit.power(two));
            if square.is_none() {
                self.unit_out_of_range(node);
                return None;
            }
            return Some((value, square));
        }
        let message = format!("`{name}` on a quantity is not built yet");
        let hint =
            format!("call it on the numbers, `.value.{name}(...)`, and give the result its unit");
        self.lowerer
            .error(node, &message, "not built yet", Some(&hint));
        None
    }

    /// Checks the arguments of `base.name(arguments)`, the call `node`, that carry a unit where
    /// `base` is a quantity's array, and gives them to the array's own method as plain numbers in
    /// the array's unit: the bounds of `clip` and the values of `fill` and `fillna`. A plain
    /// number there has no unit and is reported, unless the array's own is a plain number. Returns
    /// the arguments checked, for [`forget_early`](Self::forget_early) once the method is.
    pub(in super::super) fn method_units(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Vec<NodeId> {
        let (array, Some(unit)) = self.unit_view(base) else {
            return Vec::new();
        };
        if !matches!(name, "clip" | "fill" | "fillna") {
            return Vec::new();
        }
        let (TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. }) =
            *array.kind(self.db)
        else {
            return Vec::new();
        };
        let given: Vec<NodeId> = (arguments.positional.iter().copied())
            .chain(arguments.keywords.iter().map(|&(_, value)| value))
            .filter(|&argument| self.tree.kind(argument) != SyntaxKind::None)
            .collect();
        for &argument in &given {
            let found = self.expression(argument, Some(element));
            if name == "fillna" && self.unit_view(found).1.is_some() {
                let message = "`fillna` takes one quantity, not an array of them";
                let hint = "for a value at each place, write `Array.where(a.isna(), other, a)`";
                let error = self
                    .lowerer
                    .unbuilt(argument, message, "an array", Some(hint));
                self.checked_early.insert(argument, error);
                continue;
            }
            let number = match self.side(found) {
                Side::Quantity(value, other) => {
                    if self.converts(node, (argument, found), &other, &unit) {
                        value
                    } else {
                        self.lowerer.unknown()
                    }
                }
                Side::Number if !unit.is_unscaled_number() => {
                    let message = format!("`{name}` of a quantity in `{unit}` takes quantities");
                    let hint = "multiply the number by a unit first";
                    self.lowerer
                        .error(argument, &message, "a plain number", Some(hint))
                }
                _ => found,
            };
            self.checked_early.insert(argument, number);
        }
        given
    }

    /// The type of `base.dot(other)`, the call `node`, where either is a quantity's array: the
    /// arrays' own, in the product of the two units. `None` for any other method, and when
    /// neither has a unit.
    pub(in super::super) fn quantity_dot(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let (array, unit) = self.unit_view(base);
        let (&[other], true) = (arguments.positional.as_slice(), name == "dot") else {
            return None;
        };
        if !self.is_any_array(array) {
            return None;
        }
        let found = self.check_early(other, Some(base));
        let (value, other_unit) = self.unit_view(found);
        for unit in [&unit, &other_unit].into_iter().flatten() {
            if let Some(refused) = self.magnitude_refused(node, name, unit) {
                self.forget_early(&[other]);
                return Some(refused);
            }
        }
        let result = if unit.is_none() && other_unit.is_none() {
            None
        } else {
            self.checked_early.insert(other, value);
            let result = self.container_method(node, array, name, arguments);
            let left = unit.unwrap_or_else(Unit::number);
            let right = other_unit.unwrap_or_else(Unit::number);
            match (result, left.multiply(&right)) {
                (Some(result), Some(unit)) => Some(self.with_unit(result, Some(unit))),
                (result, _) => result.map(|_| self.unit_out_of_range(node)),
            }
        };
        self.forget_early(&[other]);
        result
    }
}

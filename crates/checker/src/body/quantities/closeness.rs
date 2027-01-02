//! `u.allclose(a, b)` and `u.isclose(a, b)`: whether quantities agree within a tolerance
//! (roadmap 4.2.18.13).
//!
//! `AstroPy` compares the numbers of all its arguments in the first one's unit. The library's
//! functions compare plain numbers, and here the checker makes a call's quantities those
//! numbers: `b` and `atol` are converted to the unit of `a`, and `rtol`, which has no kind, to a
//! plain number, each by the step an operand of `a + b` gets (decision 0078). Two units of
//! different kinds, which `AstroPy` refuses when the program runs, are refused here. The call is
//! then an ordinary one of an overloaded library function, so lowering knows nothing of it.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::units::Side;
use database::File;
use syntax::NodeId;
use types::{Key, Type, Unit};

/// The library file that defines the two functions.
const LIBRARY_FILE: &str = "astrobaryon_units_close";

/// The names of the two functions.
const FUNCTIONS: [&str; 2] = ["allclose", "isclose"];

/// Their parameters that take a quantity, in order: the first gives the unit, and `rtol` is a
/// plain number.
const PARAMETERS: [&str; 4] = ["a", "b", "rtol", "atol"];

impl<'db> Body<'db> {
    /// The type of the call `node`, written as `callee`, of the item `name` of `file`, its
    /// quantities made numbers in one unit first when the item is `allclose` or `isclose`, and in
    /// their own when it is `integrate.trapezoid` (`integrals.rs`) or a function of samples such
    /// as `stats.median` (`samples.rs`).
    pub(in super::super) fn call_in_one_unit(
        &mut self,
        node: NodeId,
        callee: &str,
        (file, name): (File, NodeId),
        arguments: &Arguments,
    ) -> Type<'db> {
        if let Some(ty) = self.quantity_integral(node, callee, (file, name), arguments) {
            return ty;
        }
        if let Some(ty) = self.quantity_samples(node, callee, (file, name), arguments) {
            return ty;
        }
        let numbers = match self.close_arguments((file, name), arguments) {
            Ok(numbers) => numbers,
            Err(error) => return error,
        };
        let ty = self.call_item(node, callee, file, name, arguments);
        self.forget_early(&numbers);
        ty
    }

    /// Checks the quantities among `arguments` ahead of a call of the item `name` of `file`,
    /// as numbers in one unit, when the item is `allclose` or `isclose`; does nothing for any
    /// other item, or when no argument has a unit. Returns the arguments so checked, which the
    /// caller gives to [`forget_early`](Self::forget_early) after the call.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting each argument whose unit is of another kind, or
    /// that has a unit where the first has none or the other way round, so the call reports
    /// nothing else.
    fn close_arguments(
        &mut self,
        (file, name): (File, NodeId),
        arguments: &Arguments,
    ) -> Result<Vec<NodeId>, Type<'db>> {
        let called = FUNCTIONS
            .iter()
            .any(|function| self.library_function(LIBRARY_FILE, function) == Some((file, name)));
        if !called {
            return Ok(Vec::new());
        }
        let (types, failed) = self.given(arguments);
        let values = arguments.positional.iter().copied();
        let values = values.chain(arguments.keywords.iter().map(|&(_, value)| value));
        // Each argument by its parameter's place, its node and what the unit rules see in it.
        let given: Vec<(usize, NodeId, Side<'db>)> = types
            .iter()
            .zip(values)
            .enumerate()
            .filter_map(|(position, ((keyword, given), node))| {
                let position = keyword.as_ref().map_or(Some(position), |keyword| {
                    PARAMETERS.iter().position(|name| name == keyword)
                })?;
                (position < PARAMETERS.len()).then(|| (position, node, self.side(given.ty)))
            })
            .collect();
        let first = given.iter().find(|&&(position, ..)| position == 0);
        let measured =
            |(_, _, side): &(usize, NodeId, Side<'db>)| matches!(side, Side::Quantity(..));
        let (Some((_, _, first)), false, true) = (first, failed, given.iter().any(measured)) else {
            return Ok(Vec::new());
        };
        let unit = match first {
            Side::Quantity(_, unit) if !unit.is_dimensionless() => unit.clone(),
            _ => Unit::number(),
        };
        let before = self.lowerer.diagnostics.len();
        let mut checked = Vec::new();
        for (position, node, side) in given {
            let name = PARAMETERS[position];
            let target = if name == "rtol" {
                Unit::number()
            } else {
                unit.clone()
            };
            match side {
                Side::Quantity(_, from)
                    if target.is_dimensionless() && !from.is_dimensionless() =>
                {
                    self.unit_beside_number(node, name, &from);
                }
                Side::Quantity(number, from) => {
                    let ty = self.check_early(node, None);
                    checked.push(node);
                    if self.converts(node, (node, ty), &from, &target) {
                        self.typed.expressions.insert(Key(node), number);
                        self.checked_early.insert(node, number);
                    }
                }
                Side::Number if !target.is_dimensionless() => {
                    self.number_beside_unit(node, name, &target);
                }
                _ => {}
            }
        }
        if self.lowerer.diagnostics.len() > before {
            let unknown = self.untyped(arguments);
            self.forget_early(&checked);
            return Err(unknown);
        }
        Ok(checked)
    }

    /// Reports the argument `node`, given for the parameter `name`: a plain number where the
    /// first argument is a quantity in `unit`.
    fn number_beside_unit(&mut self, node: NodeId, name: &str, unit: &Unit) {
        let message = format!("`{name}` has no unit, and is compared with a quantity in `{unit}`");
        self.lowerer.error(
            node,
            &message,
            "a plain number",
            Some("multiply it by a unit of the same kind, as in `0.1 * u.arcsec`"),
        );
    }

    /// Reports the argument `node`, given for the parameter `name`: a quantity in `unit` where a
    /// plain number is needed, for `rtol` or beside a first argument with no unit.
    fn unit_beside_number(&mut self, node: NodeId, name: &str, unit: &Unit) {
        let (message, hint) = if name == "rtol" {
            (
                format!("`rtol` is a plain number, not a quantity in `{unit}`"),
                "a tolerance with a unit is `atol`",
            )
        } else {
            (
                format!("`{name}` is in `{unit}`, and `a` has no unit"),
                "multiply `a` by a unit of the same kind",
            )
        };
        self.lowerer
            .error(node, &message, "a value with a unit", Some(hint));
    }
}

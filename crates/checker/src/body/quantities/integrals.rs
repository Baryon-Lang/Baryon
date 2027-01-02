//! `integrate.trapezoid(y, x)` of quantities (roadmap 4.2.19.24): the integral of samples with a
//! unit, over points with one.
//!
//! `NumPy`'s `trapezoid` of two `AstroPy` quantities gives one in the product of their units.
//! The library's function integrates plain numbers, and here the checker makes the call's
//! quantities those numbers, each in its own unit, and puts the product on the result
//! (decision 0078). The call is then an ordinary one of a library function, so lowering knows
//! nothing of it.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::units::Side;
use database::File;
use syntax::NodeId;
use types::{Key, Type, TypeKind, Unit};

/// The parameters of `trapezoid` in order: the samples, then the points or the distance between
/// them.
const PARAMETERS: [&str; 3] = ["y", "x", "dx"];

impl<'db> Body<'db> {
    /// The type of the call `node`, written as `callee`, of the item `name` of `file` when that is
    /// `integrate.trapezoid` and an argument is a quantity: a quantity in the unit of `x`, or of
    /// `dx` without one, times that of `y`. `None` for any other call, which is checked as usual.
    pub(super) fn quantity_integral(
        &mut self,
        node: NodeId,
        callee: &str,
        (file, name): (File, NodeId),
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if self.library_function("integrate_samples", "trapezoid") != Some((file, name)) {
            return None;
        }
        let (types, failed) = self.given(arguments);
        let values = arguments.positional.iter().copied();
        let values = values.chain(arguments.keywords.iter().map(|&(_, value)| value));
        // The unit of each parameter, the plain number one for a number, and the quantities given.
        let mut units: [Option<Unit>; 3] = [None, None, None];
        let mut quantities = Vec::new();
        for (position, ((keyword, given), value)) in types.iter().zip(values).enumerate() {
            let position = keyword.as_ref().map_or(Some(position), |keyword| {
                PARAMETERS.iter().position(|name| name == keyword)
            });
            let Some(place) = position.and_then(|position| units.get_mut(position)) else {
                continue;
            };
            match self.side(given.ty) {
                Side::Quantity(number, unit) => {
                    *place = Some(unit);
                    quantities.push((value, number));
                }
                Side::Number => *place = Some(Unit::number()),
                Side::Unit(_) | Side::Other => {}
            }
        }
        if failed || quantities.is_empty() {
            return None;
        }
        for &(value, number) in &quantities {
            self.check_early(value, None);
            self.typed.expressions.insert(Key(value), number);
            self.checked_early.insert(value, number);
        }
        let result = self.call_item(node, callee, file, name, arguments);
        let checked: Vec<NodeId> = quantities.iter().map(|&(value, _)| value).collect();
        self.forget_early(&checked);
        if matches!(result.kind(self.db), TypeKind::Unknown) {
            return Some(result);
        }
        let [y, x, dx] = units;
        let along = x.or(dx).unwrap_or_else(Unit::number);
        let unit = along.multiply(&y.unwrap_or_else(Unit::number));
        Some(match unit {
            Some(unit) => self.quantity(result, unit),
            None => self.unit_out_of_range(node),
        })
    }
}

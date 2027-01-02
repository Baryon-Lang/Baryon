//! `Array.meshgrid(x, y)` of quantities (roadmap 3.35.22): the grid of points whose coordinates
//! have units.
//!
//! As `NumPy`'s `meshgrid` of `AstroPy` quantities, each of the two arrays keeps the unit of its
//! own argument, so a distance and a speed make a grid too. The library's function copies plain
//! numbers; the checker makes the call's quantities those numbers and puts the units back on the
//! tuple it gives (decision 0078), so lowering knows nothing of it.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::units::Side;
use syntax::NodeId;
use types::{Key, Type, TypeKind, Unit};

impl<'db> Body<'db> {
    /// The type of the call `node` of `Array.meshgrid`, whose arguments may be quantities.
    pub(in super::super) fn meshgrid(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let (types, failed) = self.given(arguments);
        let values = arguments.positional.iter().copied();
        let values = values.chain(arguments.keywords.iter().map(|&(_, value)| value));
        let mut units: [Option<Unit>; 2] = [None, None];
        let mut quantities = Vec::new();
        for (position, ((keyword, given), value)) in types.iter().zip(values).enumerate() {
            let position = match keyword.as_deref() {
                None => position,
                Some("x") => 0,
                Some("y") => 1,
                Some(_) => continue,
            };
            if let (Some(unit), Side::Quantity(number, own)) =
                (units.get_mut(position), self.side(given.ty))
            {
                *unit = Some(own);
                quantities.push((value, number));
            }
        }
        if failed || quantities.is_empty() {
            return self.array_library(node, "arrays_grids", "meshgrid", arguments);
        }
        for &(value, number) in &quantities {
            self.check_early(value, None);
            self.typed.expressions.insert(Key(value), number);
            self.checked_early.insert(value, number);
        }
        let result = self.array_library(node, "arrays_grids", "meshgrid", arguments);
        let checked: Vec<NodeId> = quantities.iter().map(|&(value, _)| value).collect();
        self.forget_early(&checked);
        let TypeKind::Tuple(grids) = result.kind(self.db) else {
            return result;
        };
        let grids = grids
            .iter()
            .zip(units)
            .map(|(&grid, unit)| match unit {
                Some(unit) => self.quantity(grid, unit),
                None => grid,
            })
            .collect();
        Type::new(self.db, TypeKind::Tuple(grids))
    }
}

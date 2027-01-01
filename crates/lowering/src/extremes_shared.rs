//! `a.min()` and `a.max()` of a large array of floats on every core (roadmap 3.10.41).
//!
//! The loops that [`extremes`](crate::extremes) writes stand where the call stands and run on one
//! core, which suits an array that fits the memory near it. When the program meets an `Array` of
//! one or two dimensions and [`LEAST`] elements or more, it calls the library's `smallest` or
//! `largest` instead (`<std>/arrays_pieces.byn`), which finds the extreme of one piece after
//! another with those loops, the pieces on every core.
//!
//! The bits are those of the loops, on any number of cores: the first of equal zeros wins among the
//! pieces as within them, and a NaN anywhere gives NaN.

use crate::builder::Builder;
use mir::{Argument, BinaryOperator, Callee, Constant, Operand, Place, Rvalue, TerminatorKind};
use syntax::NodeId;
use types::{Type, TypeKind};

/// The elements from which the cores share the work: 2 MB of `f64`, which no longer fit the memory
/// of one core and take it 0.08 ms.
const LEAST: i128 = 1 << 18;

impl<'db> Builder<'db> {
    /// The `smallest` or largest element of the array at `source`, of type `ty` and with at least
    /// one element, into `place`: of a large one by the library's function, of any other by loops.
    /// `false`, having lowered nothing, when the loops are the only way: for a list, a `Fixed`
    /// array, other elements than floats, more than two dimensions, and within the library's file.
    pub(crate) fn shared_extreme(
        &mut self,
        place: &Place,
        smallest: bool,
        (source, ty): (&Place, Type<'db>),
        node: NodeId,
    ) -> bool {
        let &TypeKind::Array { element, rank } = ty.kind(self.db) else {
            return false;
        };
        let name = match (smallest, rank) {
            (true, 1) => "smallest",
            (true, 2) => "smallest_of_rows",
            (false, 1) => "largest",
            (false, 2) => "largest_of_rows",
            _ => return false,
        };
        if !self.is_float(element) && !self.is_float_parameter(element) {
            return false;
        }
        let Some(item) = self.library_function("arrays_pieces", name) else {
            return false;
        };
        if item.file(self.db) == self.file {
            return false;
        }
        let large = Place::from(self.temporary(self.boolean_type(), node));
        let count = Operand::Copy(Place::from(self.element_count(source, ty, node)));
        let least = Operand::Constant(Constant::integer(self.int_type(), LEAST));
        let test = Rvalue::Binary(BinaryOperator::GreaterEqual, count, least);
        self.assign(large.clone(), test, node);
        let best = Place::from(self.temporary(element, node));
        self.choose(Operand::Copy(large), node, |builder, call| {
            if !call {
                return builder.extreme_in_loops(best.clone(), smallest, (source, ty), node);
            }
            builder.then(node, |target| TerminatorKind::Call {
                callee: Callee::Function {
                    item,
                    type_arguments: vec![element],
                },
                arguments: vec![Argument::Borrow(source.clone())],
                destination: best.clone(),
                target,
                error: None,
            });
        });
        self.assign(place.clone(), Rvalue::Use(Operand::Copy(best)), node);
        true
    }
}

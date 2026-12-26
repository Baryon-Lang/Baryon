//! Reductions of a large array of floats along one axis on every core (roadmap 3.10.32):
//! `a.sum(axis=k)`, `a.mean(axis=k)`, `a.var(axis=k)`, `a.std(axis=k)`, `a.min(axis=k)` and
//! `a.max(axis=k)` of an `Array` of `f32` or `f64`.
//!
//! The loops that [`axes`](crate::axes) and [`axis_squares`](crate::axis_squares) write stand where
//! the reduction stands, which suits a small array, and run on one core. When the program meets an
//! array of [`LEAST_ELEMENTS`] or more, it calls the runtime instead
//! ([`Builtin::ReduceLines`]), which keeps the results near the core while the array goes by and
//! shares a large array among the cores, with the bits of the loops. Along the last axis, where the
//! loops keep each result near the core too, it does so from [`LEAST_SHARED`] on, when the cores
//! share the work. The loops stay for rows of fewer than [`LEAST_ROW`] elements, which the runtime
//! would call a function for each of.

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Constant, LineReduction, Local, Operand, Place,
    Rvalue, TerminatorKind,
};
use syntax::NodeId;
use types::{Type, TypeKind};

/// The elements of an array from which a call of the runtime takes less time than the loops.
const LEAST_ELEMENTS: i128 = 16_384;

/// The elements of an array from which the runtime shares the lines along the last axis among the
/// cores, which it does for a sum from twice as many (`SHARED` in the runtime's `along` module).
const LEAST_SHARED: i128 = 1 << 18;

/// The fewest elements in a row along the last axis for that.
const LEAST_ROW: i128 = 16;

impl<'db> Builder<'db> {
    /// The reduction of the runtime for the method `method`, as
    /// [`axis_reduction`](Self::axis_reduction) names it, of an array of type `ty` along `axes`,
    /// and the axis; `None` when only loops reduce it: along several axes, for another method, and
    /// for a `Fixed` array or other elements than floats.
    pub(crate) fn line_reduction(
        &self,
        method: &str,
        ty: Type<'db>,
        axes: &[u32],
    ) -> Option<(LineReduction, u32)> {
        let reduction = match method {
            "min" => LineReduction::Min,
            "max" => LineReduction::Max,
            "sum" | "mean" => LineReduction::Sum,
            "var" => LineReduction::Squares,
            "std" => LineReduction::Root,
            _ => return None,
        };
        let array = matches!(ty.kind(self.db), TypeKind::Array { .. });
        match axes {
            &[only] if array && self.is_float(self.element(ty)) => Some((reduction, only)),
            _ => None,
        }
    }

    /// Whether the array at `source`, of type `ty`, is large enough for the runtime to make the
    /// `reduction` of its lines along `axis`.
    pub(crate) fn has_many_lines(
        &mut self,
        (source, ty): (&Place, Type<'db>),
        (reduction, axis): (LineReduction, u32),
        node: NodeId,
    ) -> Operand<'db> {
        let int = self.int_type();
        let innermost = self.rank(ty) - 1;
        let enough = match reduction {
            _ if axis != innermost => LEAST_ELEMENTS,
            LineReduction::Sum => 2 * LEAST_SHARED,
            _ => LEAST_SHARED,
        };
        let elements = self.element_count(source, ty, node);
        let row = self.length(source, ty, innermost, node);
        let boolean = self.boolean_type();
        let [many, long] = [
            (Operand::Copy(Place::from(elements)), enough),
            (row, LEAST_ROW),
        ]
        .map(|(count, least)| {
            let holds = self.temporary(boolean, node);
            let least = Operand::Constant(Constant::integer(int, least));
            let test = Rvalue::Binary(BinaryOperator::GreaterEqual, count, least);
            self.assign(Place::from(holds), test, node);
            holds
        });
        let [first, second] = [many, long].map(|holds| Operand::Copy(Place::from(holds)));
        let both = Rvalue::Binary(BinaryOperator::BitAnd, first, second);
        self.assign(Place::from(many), both, node);
        Operand::Copy(Place::from(many))
    }

    /// The `reduction` of each line along `axis` of the array at `source`, of type `ty`, into
    /// `place` as `result_type`, the array's type without the axis: a call of
    /// [`Builtin::ReduceLines`], which divides sums by the float `divisor`, or by 1 when it is
    /// `None`.
    pub(crate) fn reduce_lines(
        &mut self,
        place: Place,
        (reduction, axis): (LineReduction, u32),
        (source, ty, result_type): (&Place, Type<'db>, Type<'db>),
        divisor: Option<Local>,
        node: NodeId,
    ) {
        let kept: Vec<Operand<'db>> = (0..self.rank(ty))
            .filter(|dimension| *dimension != axis)
            .map(|dimension| self.length(source, ty, dimension, node))
            .collect();
        let Some(result): Option<Local> = self.new_result(result_type, &kept, node) else {
            return;
        };
        let divisor = match divisor {
            Some(divisor) => Operand::Copy(Place::from(divisor)),
            None => Operand::Constant(self.number_constant(self.element(ty), 1)),
        };
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        self.then(node, |target| TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::ReduceLines { reduction, axis }),
            arguments: vec![
                Argument::Borrow(source.clone()),
                Argument::Owned(divisor),
                Argument::InOut(Place::from(result)),
            ],
            destination: Place::from(nothing),
            target,
            error: None,
        });
        let moved = self.take(Place::from(result), result_type);
        self.assign(place, Rvalue::Use(moved), node);
    }
}

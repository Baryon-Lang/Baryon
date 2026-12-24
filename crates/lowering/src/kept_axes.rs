//! `keepdims=True` on an array reduction (roadmap 1.14.19): `a.sum(axis=0, keepdims=True)` and
//! the same on `prod` (roadmap 1.14.21), `min`, `max`, `mean`, `var` and `std`, with `NumPy`'s
//! results.
//!
//! The reduction is built first exactly as it is without `keepdims`, so its values, and the
//! order of a float sum's additions, are the same. Its result is then given the lengths `NumPy`
//! gives it: a reduction along an axis, or a tuple of some of the axes, is copied through a view
//! with a new dimension of length 1 at each of them, and a reduction of the whole array is
//! stored as the one element of a new array with every length 1. `keepdims=False` builds the
//! reduction alone.
//!
//! Cost: the reduction, plus one copy of its result.

use crate::builder::Builder;
use mir::{Constant, Elementwise, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// The method `method` of an `Array` or `Fixed` array, called with `arguments`, the
    /// receiver first, into `place`: [`array_method`](Self::array_method), after taking a
    /// `keepdims` argument of a reduction out of `arguments`.
    pub(crate) fn array_call(
        &mut self,
        place: Place,
        method: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let keepdims = matches!(
            method,
            "sum" | "prod" | "min" | "max" | "mean" | "var" | "std" | "any" | "all"
        )
        .then(|| self.call_arguments(node).1)
        .and_then(|keywords| keywords.into_iter().find(|(name, _)| *name == "keepdims"));
        let Some((_, keepdims)) = keepdims else {
            return self.array_method(place, method, arguments, node);
        };
        let rest: Vec<NodeId> = arguments
            .iter()
            .copied()
            .filter(|argument| *argument != keepdims)
            .collect();
        if self.tree.kind(keepdims) == SyntaxKind::True {
            self.kept_reduction(place, method, &rest, node);
        } else {
            self.array_method(place, method, &rest, node);
        }
    }

    /// The reduction `method` called with `keepdims=True` and `arguments`, the receiver first
    /// and `keepdims` left out, into `place`, an `Array` of the receiver's rank.
    fn kept_reduction(&mut self, place: Place, method: &str, arguments: &[NodeId], node: NodeId) {
        let kept = self.ty(node);
        if arguments.is_empty() {
            return self.unsupported(node, &format!("`{method}` without an array"));
        }
        let (positional, keywords) = self.call_arguments(node);
        let axis = positional.first().copied().or_else(|| {
            keywords
                .iter()
                .find(|(name, _)| *name == "axis")
                .map(|&(_, value)| value)
        });
        let (rank, element) = (self.rank(kept), self.element(kept));
        let along = match axis {
            Some(axis) => match self.axis_positions(axis, rank) {
                Some(positions) => positions,
                None => return,
            },
            None => Vec::new(),
        };
        let along = Some(along).filter(|axes| (1..rank as usize).contains(&axes.len()));
        let left = (0..rank)
            .filter(|axis| along.as_ref().is_some_and(|axes| !axes.contains(axis)))
            .count();
        let reduced_type = self.reduced_type(element, u32::try_from(left).unwrap_or(0));
        let reduced = self.temporary(reduced_type, node);
        self.retyped = Some((node, reduced_type));
        self.array_method(Place::from(reduced), method, arguments, node);
        self.retyped = None;
        if let Some(axes) = along {
            self.drop_later(reduced);
            let view = self.with_new_axes(Place::from(reduced), reduced_type, &axes, node);
            let copy = Elementwise::Leaf(Operand::Copy(view));
            return self.assign(place, Rvalue::Elementwise(Box::new(copy)), node);
        }
        let int = self.int_type();
        let one = Operand::Constant(Constant::integer(int, 1));
        let lengths = vec![one; rank as usize];
        let stored = self.temporary(kept, node);
        self.assign(Place::from(stored), Rvalue::NewArray(kept, lengths), node);
        let first = (0..rank).map(|_| self.zero_index(node)).collect();
        let only = Place::from(stored).project(Projection::Index(first));
        let value = Rvalue::Use(Operand::Copy(Place::from(reduced)));
        self.assign(only, value, node);
        let moved = self.take(Place::from(stored), kept);
        self.assign(place, Rvalue::Use(moved), node);
    }

    /// The type of a reduction that leaves `rank` of an array's dimensions, with elements of
    /// type `element`: an `Array` of that rank, or one `element` when it leaves none.
    fn reduced_type(&self, element: Type<'db>, rank: u32) -> Type<'db> {
        if rank == 0 {
            element
        } else {
            Type::new(self.db, TypeKind::Array { element, rank })
        }
    }
}

//! `a.argmax()` and `a.argmin()` of an `Array` of rank 2 or more, and of any rank along an axis
//! (roadmap 4.2.18.21), with `NumPy`'s results. An array of rank 1 taken whole calls the function
//! in `<std>/arrays.byn` instead.
//!
//! The position is counted in row-major order over the dimensions searched: over the whole array,
//! so `Array.unravel_index` gives the row and the column, or along the one axis, for each place
//! of the others. The first of several equal elements wins, and the first NaN beats every number.
//!
//! Cost: one pass over the array, which allocates only the result. Along an axis each line is
//! read to its end before the next, so a line that is not the last axis steps through memory.

use crate::builder::Builder;
use mir::{BinaryOperator, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

/// What one search holds while it runs.
#[derive(Clone, Copy)]
struct Search {
    /// The best element so far.
    best: Local,
    /// Where it is.
    found: Local,
    /// The position of the element being read.
    position: Local,
    /// The element being read.
    value: Local,
    /// Whether it replaces the best.
    better: Local,
}

impl<'db> Builder<'db> {
    /// `a.argmax(…)` or `a.argmin(…)`, the method `method`, of the first of `arguments`, along the
    /// axis that follows it or over the whole array when there is none, into `place`.
    pub(crate) fn extreme_position(
        &mut self,
        place: Place,
        method: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let Some((&array, given)) = arguments.split_first() else {
            return;
        };
        let ty = self.ty(array);
        let rank = self.rank(ty);
        let axes = match given.first() {
            None => (0..rank).collect(),
            Some(&axis) => {
                let Some(searched) = self.axis_positions(axis, rank) else {
                    return;
                };
                searched
            }
        };
        if rank == 1
            && let Some(dated) = self.dated(self.element(ty))
        {
            let source = self.borrow(array);
            if let Some(row) = self.dated_extreme_row(method == "argmin", (source, ty, dated), node)
            {
                self.assign(place, Rvalue::Use(Operand::Copy(Place::from(row))), node);
            }
            return;
        }
        if axes.len() == 1 && rank == 1 {
            return self.array_walk(place, method, array, node);
        }
        let element = self.element(ty);
        if !matches!(element.kind(self.db), TypeKind::Primitive(_)) {
            return self.unsupported(
                node,
                &format!("`{method}` of an array whose elements are not numbers"),
            );
        }
        let source = self.borrow(array);
        let lengths: Vec<Operand<'db>> = (0..rank)
            .map(|dimension| self.length(&source, ty, dimension, node))
            .collect();
        let (mut kept, mut along) = (Vec::new(), Vec::new());
        for (dimension, length) in (0..).zip(&lengths) {
            if axes.contains(&dimension) {
                along.push(length.clone());
            } else {
                kept.push(length.clone());
            }
        }
        self.not_empty(&along, false, node);
        let returns = self.ty(node);
        let result = self.temporary(returns, node);
        if !kept.is_empty() {
            let made = Rvalue::NewArray(returns, kept.clone());
            self.assign(Place::from(result), made, node);
        }
        let test = if method == "argmin" {
            BinaryOperator::Less
        } else {
            BinaryOperator::Greater
        };
        self.loop_nest(&kept, &mut Vec::new(), node, &mut |builder, outer| {
            let found = builder.searched((&source, element), (outer, &axes, &along), test, node);
            let mut into = Place::from(result);
            if !outer.is_empty() {
                into = into.project(Projection::Index(outer.to_vec()));
            }
            let position = Rvalue::Use(Operand::Copy(Place::from(found)));
            builder.assign(into, position, node);
        });
        let moved = self.take(Place::from(result), returns);
        self.assign(place, Rvalue::Use(moved), node);
    }

    /// The position of the element of `source` that `test` puts first, among those at the
    /// indices `outer` of the dimensions that are not in `axes`, whose lengths are `along`. An
    /// array of `bool`s compares as 0 and 1.
    fn searched(
        &mut self,
        (source, element): (&Place, Type<'db>),
        (outer, axes, along): (&[Local], &[u32], &[Operand<'db>]),
        test: BinaryOperator,
        node: NodeId,
    ) -> Local {
        let flag = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool));
        let compared = if flag { self.int_type() } else { element };
        let search = Search {
            best: self.temporary(compared, node),
            found: self.zero_index(node),
            position: self.zero_index(node),
            value: self.temporary(compared, node),
            better: self.temporary(self.boolean_type(), node),
        };
        let read = |builder: &mut Self, into: Local, inner: &[Local]| {
            let mut indices = outer.to_vec();
            for (&axis, &index) in axes.iter().zip(inner) {
                indices.insert(axis as usize, index);
            }
            let at = Operand::Copy(source.clone().project(Projection::Index(indices)));
            let value = if flag {
                Rvalue::Convert(at, compared)
            } else {
                Rvalue::Use(at)
            };
            builder.assign(Place::from(into), value, node);
        };
        let first: Vec<Local> = axes.iter().map(|_| self.zero_index(node)).collect();
        read(self, search.best, &first);
        let float = self.is_float(element);
        self.loop_nest(along, &mut Vec::new(), node, &mut |builder, inner| {
            read(builder, search.value, inner);
            builder.keep_position(search, test, float, node);
            builder.increment(search.position, node);
        });
        search.found
    }

    /// Keeps the element just read, and its position, when `test` puts it before the best, or
    /// when it is the first NaN, which only a `float` can be.
    fn keep_position(&mut self, search: Search, test: BinaryOperator, float: bool, node: NodeId) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let mut keep = |builder: &mut Self| {
            let (value, position) = (copy(search.value), copy(search.position));
            builder.assign(Place::from(search.best), Rvalue::Use(value), node);
            builder.assign(Place::from(search.found), Rvalue::Use(position), node);
        };
        let better = Place::from(search.better);
        let first = Rvalue::Binary(test, copy(search.value), copy(search.best));
        self.assign(better.clone(), first, node);
        self.when(search.better, node, &mut keep);
        if !float {
            return;
        }
        // `x != x` holds only for NaN.
        let missing = Rvalue::Binary(
            BinaryOperator::NotEqual,
            copy(search.value),
            copy(search.value),
        );
        self.assign(better.clone(), missing, node);
        self.when(search.better, node, &mut |builder| {
            let number =
                Rvalue::Binary(BinaryOperator::Equal, copy(search.best), copy(search.best));
            builder.assign(better.clone(), number, node);
            builder.when(search.better, node, &mut keep);
        });
    }
}

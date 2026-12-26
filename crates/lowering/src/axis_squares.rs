//! The sums `a.var(axis=k)` and `a.std(axis=k)` divide: the squared distances of the elements
//! from the means of their lines, added along `k` (roadmap 3.16), with the digits of storing the
//! squares in a new array and summing that.
//!
//! Cost: one pass over the array. Along the last axis the squares are stored first, in an array as
//! large as the elements'.

use crate::axes::Reduced;
use crate::builder::Builder;
use mir::{
    BinaryOperator, Constant, Elementwise, Local, Operand, Place, Projection, Rvalue,
    TerminatorKind,
};
use syntax::NodeId;
use types::Type;

impl<'db> Builder<'db> {
    /// The sums of the squared distances of the elements of `source`, of type `ty`, from the means
    /// of their lines along `axes`, which hold `along` elements each, into `place`, an array of type
    /// `result`.
    pub(crate) fn squares_from_means(
        &mut self,
        place: Place,
        (source, ty, result): (&Place, Type<'db>, Type<'db>),
        (axes, along): (&[u32], Local),
        node: NodeId,
    ) {
        self.enter();
        let means = self.temporary(result, node);
        self.reduce_in_loops(Place::from(means), "sum", (source, ty, result), axes, node);
        let divisor = self.as_float(along, self.element(result), node);
        self.divide_each(means, divisor, result, node);
        self.drop_later(means);
        self.squares_along(place, (source, means, ty, result), axes, node);
        self.leave(node);
    }

    /// The sums of the squared distances of the elements of `source`, of type `ty`, from `means`,
    /// along `axes`, into `place`; `means` and the sums are arrays of type `result`. The order is
    /// that of `a.sum(axis=k)` of a new array of the squares.
    ///
    /// Where that adds one square at a time, in row-major order, the squares are not stored. The
    /// pairwise tree, along the last axis or one that only axes of length 1 follow, reads them from
    /// an array, whose rows it adds faster than it would work the squares out.
    fn squares_along(
        &mut self,
        place: Place,
        (source, means, ty, result): (&Place, Local, Type<'db>, Type<'db>),
        axes: &[u32],
        node: NodeId,
    ) {
        let rank = self.rank(ty);
        let deviations = (source, means, ty, result);
        if axes.contains(&(rank - 1)) {
            return self.stored_squares_along(place, deviations, axes, node);
        }
        let &[only] = axes else {
            return self.unstored_squares_along(place, deviations, axes, node);
        };
        let int = self.int_type();
        let one = Operand::Constant(Constant::integer(int, 1));
        let beyond = self.temporary(int, node);
        self.assign(Place::from(beyond), Rvalue::Use(one.clone()), node);
        for dimension in only + 1..rank {
            let length = self.length(source, ty, dimension, node);
            let so_far = Operand::Copy(Place::from(beyond));
            let longer = Rvalue::Binary(BinaryOperator::Multiply, so_far, length);
            self.assign(Place::from(beyond), longer, node);
        }
        let (stored, unstored, end) = (self.new_block(), self.new_block(), self.new_block());
        let beyond = Operand::Copy(Place::from(beyond));
        self.branch_if(
            (BinaryOperator::Equal, beyond, &one),
            (stored, unstored),
            node,
        );
        self.start(stored);
        self.stored_squares_along(place.clone(), deviations, axes, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(unstored);
        self.unstored_squares_along(place, deviations, axes, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
    }

    /// [`squares_along`](Self::squares_along) by way of a new array of the squares.
    fn stored_squares_along(
        &mut self,
        place: Place,
        (source, means, ty, result): (&Place, Local, Type<'db>, Type<'db>),
        axes: &[u32],
        node: NodeId,
    ) {
        let spread = self.with_new_axes(Place::from(means), result, axes, node);
        let deviation = Elementwise::Binary(
            BinaryOperator::Subtract,
            Box::new(Elementwise::Leaf(Operand::Copy(source.clone()))),
            Box::new(Elementwise::Leaf(Operand::Copy(spread))),
        );
        let squares = Elementwise::Binary(
            BinaryOperator::Multiply,
            Box::new(deviation.clone()),
            Box::new(deviation),
        );
        let stored = self.temporary(ty, node);
        let squares = Rvalue::Elementwise(Box::new(squares));
        self.assign(Place::from(stored), squares, node);
        let summed = (&Place::from(stored), ty, result);
        self.reduce_in_loops(place, "sum", summed, axes, node);
        self.drop_now(stored, node);
    }

    /// [`squares_along`](Self::squares_along) adding each square into its place as it is worked
    /// out.
    fn unstored_squares_along(
        &mut self,
        place: Place,
        (source, means, ty, result): (&Place, Local, Type<'db>, Type<'db>),
        axes: &[u32],
        node: NodeId,
    ) {
        let lengths: Vec<Operand<'db>> = (0..self.rank(ty))
            .map(|dimension| self.length(source, ty, dimension, node))
            .collect();
        let kept: Vec<Operand<'db>> = (0..)
            .zip(&lengths)
            .filter(|(dimension, _)| !axes.contains(dimension))
            .map(|(_, length)| length.clone())
            .collect();
        let Some(sums) = self.new_result(result, &kept, node) else {
            return;
        };
        let reduced = Reduced {
            source: source.clone(),
            result: Place::from(sums),
            lengths: &lengths,
            kept: &kept,
            axes,
        };
        let float = self.element(ty);
        self.zero_each(&reduced, float, 0, node);
        let distance = self.temporary(float, node);
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, indices| {
            let line = reduced.without_axes(indices);
            let value = source.clone().project(Projection::Index(indices.to_vec()));
            let mean = Place::from(means).project(Projection::Index(line.clone()));
            let from_mean = (Operand::Copy(value), Operand::Copy(mean));
            let apart = Rvalue::Binary(BinaryOperator::Subtract, from_mean.0, from_mean.1);
            builder.assign(Place::from(distance), apart, node);
            let copy = || Operand::Copy(Place::from(distance));
            let square = Rvalue::Binary(BinaryOperator::Multiply, copy(), copy());
            builder.assign(Place::from(distance), square, node);
            let sum = reduced.at(&line);
            let total = Rvalue::Binary(BinaryOperator::Add, Operand::Copy(sum.clone()), copy());
            builder.assign(sum, total, node);
        });
        let moved = self.take(Place::from(sums), result);
        self.assign(place, Rvalue::Use(moved), node);
    }
}

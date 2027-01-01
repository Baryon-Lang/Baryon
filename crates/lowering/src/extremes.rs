//! The smallest and largest element of an array or a list of numbers: `a.min()`, `a.max()`,
//! `min(a)` and `max(a)` (language reference, "Methods" in the arrays chapter). Along one axis
//! they are in the `axis_extremes` module, which shares the scan of a row.
//!
//! The scan keeps the best element so far. For floats, one that decides at each element whether
//! to replace it cannot take several elements at a time: a NaN and the sign of a zero make the
//! answer depend on the order. The plain scan of 64-bit integers has no such trouble but is slower
//! too. So a row of either is taken a stretch of [`STRETCH`] elements at a time (roadmap 1.14.28),
//! in up to three steps:
//!
//! 1. A loop without a branch, which becomes vector instructions, asks whether any element would
//!    replace the best so far. Mostly none does, and the stretch is done.
//! 2. Otherwise [`LANES`] running bests share the elements, and the best of them is the answer.
//! 3. Where the order matters, after a NaN or when the answer is a zero, the elements are scanned
//!    one by one, so the result has the bits of the plain scan.
//!
//! After a NaN the rest of the row is not read, since the answer is NaN whatever it holds.
//!
//! A row shorter than a stretch starts at step 2, and one shorter than [`SHORT`], or a `Fixed`
//! array, is only scanned.
//!
//! A large line or picture of floats is shared among the cores, which
//! [`extremes_shared`](crate::extremes_shared) decides when the program runs.
//!
//! The extreme of a whole-array expression, `abs(a - b).max()`, is left to array expansion, which
//! finds it without storing the expression (roadmap 3.9.2).

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, BlockId, Builtin, Callee, Constant, ConstantValue, Local, Operand,
    Place, Projection, Rvalue, TerminatorKind,
};
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

/// How many elements of a row are asked about at once. Measured from 64 to 1,024: an array of a
/// few hundred elements gains most from short stretches, since fewer of its elements are searched,
/// and one of millions loses nothing by them.
const STRETCH: i128 = 64;

/// How many running bests a search of a stretch keeps: a power of two.
const LANES: i128 = 4;

/// The length below which a row is only scanned one by one, the quickest for so few.
pub(crate) const SHORT: i128 = 8;

/// A scan in progress: the array, the best element so far, the comparison that replaces it with
/// whether the elements are floats, and the locals [`Builder::keep_extreme`] works in.
pub(crate) type Scan<'a, 'db> = (
    &'a Place,
    Local,
    (BinaryOperator, bool),
    (Local, Local, Local),
);

impl<'db> Builder<'db> {
    /// `a.min()` (`smallest`) or `a.max()` on an `Array` or `Fixed` array of numbers, and
    /// `min(a)` or `max(a)` of one too or of a list of numbers (roadmap 1.13.13), into `place`:
    /// the smallest or largest element, scanning in row-major order. An empty array or list
    /// panics, through a [`NotEmpty`](mir::Check::NotEmpty) check, since it has no smallest
    /// element. A float NaN anywhere gives NaN, as `numpy.min` does: a NaN element replaces the
    /// best so far, and nothing compares smaller or larger than a NaN to replace it. A list
    /// follows the same rule rather than Python's, whose answer depends on where the NaN is
    /// (chief designer, 2026-11-10).
    ///
    /// Cost: one pass, and for floats and 64-bit integers a second one over each stretch that
    /// changes the result (the module documentation).
    pub(crate) fn array_extreme(
        &mut self,
        place: Place,
        smallest: bool,
        array: NodeId,
        node: NodeId,
    ) {
        let ty = self.ty(array);
        let source = self.borrow(array);
        self.extreme_in(place, smallest, (source, ty), node);
    }

    /// [`array_extreme`](Self::array_extreme) of the array or list at `source`, of type `ty`.
    pub(crate) fn extreme_in(
        &mut self,
        place: Place,
        smallest: bool,
        (source, ty): (Place, Type<'db>),
        node: NodeId,
    ) {
        let (element, rank, list) = match ty.kind(self.db) {
            TypeKind::List(element) => (*element, 1, true),
            _ => (self.element(ty), self.rank(ty), false),
        };
        if let Some(dated) = self.dated(element)
            && rank == 1
            && !list
        {
            return self.dated_extreme(place, smallest, (source, ty, dated), node);
        }
        let float = self.is_float(element) || self.is_float_parameter(element);
        if !float && !matches!(element.kind(self.db), TypeKind::Primitive(_)) {
            let name = if smallest { "min" } else { "max" };
            let sequence = if list { "a list" } else { "an array" };
            return self.unsupported(
                node,
                &format!("`{name}` of {sequence} whose elements are not numbers"),
            );
        }
        let number = matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Float(_) | Primitive::Integer(_))
        );
        if number && self.just_assigned_expression(&source) {
            return self.expression_extreme(place, (&source, element, smallest), node);
        }
        if list || self.may_be_empty(ty) {
            let lengths: Vec<Operand<'db>> = (0..rank)
                .map(|dimension| self.length(&source, ty, dimension, node))
                .collect();
            self.not_empty(&lengths, list, node);
        }
        if self.shared_extreme(&place, smallest, (&source, ty), node) {
            return;
        }
        self.extreme_in_loops(place, smallest, (&source, ty), node);
    }

    /// [`extreme_in`](Self::extreme_in) of numbers, of which there is at least one, by loops where
    /// the call stands, on one core.
    pub(crate) fn extreme_in_loops(
        &mut self,
        place: Place,
        smallest: bool,
        (source, ty): (&Place, Type<'db>),
        node: NodeId,
    ) {
        let (element, rank) = match ty.kind(self.db) {
            TypeKind::List(element) => (*element, 1),
            _ => (self.element(ty), self.rank(ty)),
        };
        let float = self.is_float(element) || self.is_float_parameter(element);
        let lengths: Vec<Operand<'db>> = (0..rank)
            .map(|dimension| self.length(source, ty, dimension, node))
            .collect();
        let first: Vec<Local> = lengths.iter().map(|_| self.zero_index(node)).collect();
        let best = self.temporary(element, node);
        let start = Operand::Copy(source.clone().project(Projection::Index(first)));
        self.assign(Place::from(best), Rvalue::Use(start), node);
        let test = if smallest {
            BinaryOperator::Less
        } else {
            BinaryOperator::Greater
        };
        let scratch = (
            self.temporary(element, node),
            self.temporary(self.boolean_type(), node),
            self.temporary(self.boolean_type(), node),
        );
        let scan = (source, best, (test, float), scratch);
        let stretches = self.has_stretches(ty, element);
        match lengths.split_last() {
            Some((row, outer)) if stretches => {
                self.loop_nest(outer, &mut Vec::new(), node, &mut |builder, indices| {
                    builder.extreme_of_row(scan, indices, row, node);
                });
            }
            _ => self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, indices| {
                let at = source.clone().project(Projection::Index(indices.to_vec()));
                builder.keep_extreme(Place::from(best), at, (test, float), scratch, node);
            }),
        }
        self.assign(place, Rvalue::Use(Operand::Copy(Place::from(best))), node);
    }

    /// Whether a row of an array of type `ty`, with elements of type `element`, is scanned a
    /// stretch at a time: one of floats, a type parameter that stands for a float type among
    /// them, or of 64-bit integers, unless the array is `Fixed`.
    pub(crate) fn has_stretches(&self, ty: Type<'db>, element: Type<'db>) -> bool {
        let fixed = matches!(ty.kind(self.db), TypeKind::Fixed { .. });
        let float = self.is_float(element) || self.is_float_parameter(element);
        (float || self.is_wide_integer(element)) && !fixed
    }

    /// The `smallest` or largest element of a whole-array expression that has just been computed
    /// into the temporary `source`, with elements of type `element`, into `place`: a call of
    /// [`Builtin::Min`] or [`Builtin::Max`] and a drop of `source` right after it, the shape array
    /// expansion scans without storing the expression (decision 0041, amended). An empty one
    /// panics at the call.
    fn expression_extreme(
        &mut self,
        place: Place,
        (source, element, smallest): (&Place, Type<'db>, bool),
        node: NodeId,
    ) {
        let best = self.temporary(element, node);
        let next = self.new_block();
        let builtin = if smallest { Builtin::Min } else { Builtin::Max };
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Builtin(builtin),
                arguments: vec![Argument::Borrow(source.clone())],
                destination: Place::from(best),
                target: next,
                error: None,
            },
            node,
        );
        self.start(next);
        self.drop_now(source.local, node);
        self.assign(place, Rvalue::Use(Operand::Copy(Place::from(best))), node);
    }

    /// Replaces `best` with the element at `at` when the element is smaller, for `test`
    /// [`Less`](BinaryOperator::Less), or larger, for [`Greater`](BinaryOperator::Greater), or,
    /// when `float`, a NaN, so a NaN anywhere wins as in `numpy.min`. `scratch` is a local of
    /// the element type and two `bool` locals the comparison is worked out in.
    pub(crate) fn keep_extreme(
        &mut self,
        best: Place,
        at: Place,
        (test, float): (BinaryOperator, bool),
        (value, better, missing): (Local, Local, Local),
        node: NodeId,
    ) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        self.assign(Place::from(value), Rvalue::Use(Operand::Copy(at)), node);
        self.assign(
            Place::from(better),
            Rvalue::Binary(test, copy(value), Operand::Copy(best.clone())),
            node,
        );
        if float {
            // `x != x` holds only for NaN.
            self.assign(
                Place::from(missing),
                Rvalue::Binary(BinaryOperator::NotEqual, copy(value), copy(value)),
                node,
            );
            self.assign(
                Place::from(better),
                Rvalue::Binary(BinaryOperator::BitOr, copy(better), copy(missing)),
                node,
            );
        }
        let (replace, join) = (self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Branch {
                condition: copy(better),
                then: replace,
                otherwise: join,
            },
            node,
        );
        self.start(replace);
        self.assign(best, Rvalue::Use(copy(value)), node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
    }

    /// Takes the row of `length` elements at the `outer` indices into the best element of `scan`,
    /// a stretch at a time (the module documentation).
    pub(crate) fn extreme_of_row(
        &mut self,
        (source, best, (test, float), scratch): Scan<'_, 'db>,
        outer: &[Local],
        length: &Operand<'db>,
        node: NodeId,
    ) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let element = |index: Local| {
            let mut indices = outer.to_vec();
            indices.push(index);
            source.clone().project(Projection::Index(indices))
        };
        let int = self.int_type();
        let first = self.zero_index(node);
        let (short, long, end) = (self.new_block(), self.new_block(), self.new_block());
        let few = Operand::Constant(Constant::integer(int, SHORT));
        self.branch_if(
            (BinaryOperator::Less, length.clone(), &few),
            (short, long),
            node,
        );
        self.start(short);
        let last = self.temporary(int, node);
        self.assign(Place::from(last), Rvalue::Use(length.clone()), node);
        self.stretch_loop((first, last, 1), node, &mut |builder, index| {
            let at = element(index);
            builder.keep_extreme(Place::from(best), at, (test, float), scratch, node);
        });
        self.terminate(TerminatorKind::Goto(end), node);

        self.start(long);
        let (header, stretch) = (self.new_block(), self.new_block());
        let (search, next) = (self.new_block(), self.new_block());
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(header);
        self.branch_if(
            (BinaryOperator::Less, copy(first), length),
            (stretch, end),
            node,
        );

        self.start(stretch);
        let stop = self.temporary(int, node);
        let size = Operand::Constant(Constant::integer(int, STRETCH));
        let sum = Rvalue::Binary(BinaryOperator::Add, copy(first), size);
        self.assign(Place::from(stop), sum, node);
        let (shorten, ask) = (self.new_block(), self.new_block());
        self.branch_if(
            (BinaryOperator::Greater, copy(stop), length),
            (shorten, ask),
            node,
        );
        self.start(shorten);
        self.assign(Place::from(stop), Rvalue::Use(length.clone()), node);
        // A row shorter than a stretch is quicker to search than to ask about first.
        let zero = Operand::Constant(Constant::integer(int, 0));
        self.branch_if(
            (BinaryOperator::Equal, copy(first), &zero),
            (search, ask),
            node,
        );

        self.start(ask);
        let within = self.none_better((&element, best, test), (first, stop), node);
        self.branch(copy(within), (next, search), node);

        self.start(search);
        let row = (&element as &dyn Fn(Local) -> Place, best, (test, float));
        self.search_stretch(row, scratch, (first, stop), node);
        if float {
            // Nothing replaces a NaN but another, so the rest of the row changes nothing.
            let missing = self.temporary(self.boolean_type(), node);
            let unequal = Rvalue::Binary(BinaryOperator::NotEqual, copy(best), copy(best));
            self.assign(Place::from(missing), unequal, node);
            self.branch(copy(missing), (end, next), node);
        } else {
            self.terminate(TerminatorKind::Goto(next), node);
        }

        self.start(next);
        self.assign(Place::from(first), Rvalue::Use(copy(stop)), node);
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(end);
    }

    /// Takes the elements from `first` up to `stop` into `best`.
    ///
    /// Each of [`LANES`] running bests takes every fourth element, so four comparisons need not
    /// wait for each other, and the best of the four is the answer unless there was a NaN, or it
    /// is a zero that `best` was not: then the order matters, and the elements are scanned one by
    /// one.
    fn search_stretch(
        &mut self,
        (element, best, (test, float)): (&dyn Fn(Local) -> Place, Local, (BinaryOperator, bool)),
        scratch: (Local, Local, Local),
        (first, stop): (Local, Local),
        node: NodeId,
    ) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let int = self.int_type();
        let ty = self.body.locals[best.index()].ty;
        let number = |value| Operand::Constant(Constant::integer(int, value));
        let (scan, end) = (self.new_block(), self.new_block());
        let count = self.temporary(int, node);
        let difference = Rvalue::Binary(BinaryOperator::Subtract, copy(stop), copy(first));
        self.assign(Place::from(count), difference, node);
        let lanes: Vec<Local> = (0..LANES).map(|_| self.temporary(ty, node)).collect();
        for &lane in &lanes {
            self.assign(Place::from(lane), Rvalue::Use(copy(best)), node);
        }
        // The first index past the last whole group of lanes.
        let whole = self.temporary(int, node);
        let groups = Rvalue::Binary(BinaryOperator::BitAnd, copy(count), number(-LANES));
        self.assign(Place::from(whole), groups, node);
        let sum = Rvalue::Binary(BinaryOperator::Add, copy(first), copy(whole));
        self.assign(Place::from(whole), sum, node);
        self.stretch_loop((first, whole, LANES), node, &mut |builder, index| {
            for (&lane, offset) in lanes.iter().zip(0..) {
                let at = builder.temporary(int, node);
                let sum = Rvalue::Binary(BinaryOperator::Add, copy(index), number(offset));
                builder.assign(Place::from(at), sum, node);
                builder.keep_extreme(lane.into(), element(at), (test, false), scratch, node);
            }
        });
        self.stretch_loop((whole, stop, 1), node, &mut |builder, index| {
            let at = element(index);
            builder.keep_extreme(lanes[0].into(), at, (test, false), scratch, node);
        });
        for &lane in &lanes[1..] {
            self.keep_extreme(lanes[0].into(), lane.into(), (test, false), scratch, node);
        }
        let take = self.new_block();
        if float {
            let boolean = self.boolean_type();
            let missing = self.any_missing(element, (first, stop), node);
            let zero = Operand::Constant(self.number_constant(ty, 0));
            let (now, before) = (self.temporary(boolean, node), self.temporary(boolean, node));
            let equal = Rvalue::Binary(BinaryOperator::Equal, copy(lanes[0]), zero.clone());
            self.assign(Place::from(now), equal, node);
            let unequal = Rvalue::Binary(BinaryOperator::NotEqual, copy(best), zero);
            self.assign(Place::from(before), unequal, node);
            let both = Rvalue::Binary(BinaryOperator::BitAnd, copy(now), copy(before));
            self.assign(Place::from(now), both, node);
            let either = Rvalue::Binary(BinaryOperator::BitOr, copy(now), copy(missing));
            self.assign(Place::from(now), either, node);
            self.branch(copy(now), (scan, take), node);
        } else {
            self.terminate(TerminatorKind::Goto(take), node);
        }
        self.start(take);
        self.assign(Place::from(best), Rvalue::Use(copy(lanes[0])), node);
        self.terminate(TerminatorKind::Goto(end), node);

        self.start(scan);
        self.stretch_loop((first, stop, 1), node, &mut |builder, index| {
            let at = element(index);
            builder.keep_extreme(Place::from(best), at, (test, float), scratch, node);
        });
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
    }

    /// A `bool` local that says whether any float from `first` up to `stop` is a NaN.
    fn any_missing(
        &mut self,
        element: &dyn Fn(Local) -> Place,
        (first, stop): (Local, Local),
        node: NodeId,
    ) -> Local {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let boolean = self.boolean_type();
        let (any, holds) = (self.temporary(boolean, node), self.temporary(boolean, node));
        let no = Operand::Constant(Constant {
            ty: boolean,
            value: ConstantValue::Bool(false),
        });
        self.assign(Place::from(any), Rvalue::Use(no), node);
        self.stretch_loop((first, stop, 1), node, &mut |builder, index| {
            let value = Operand::Copy(element(index));
            let unequal = Rvalue::Binary(BinaryOperator::NotEqual, value.clone(), value);
            builder.assign(Place::from(holds), unequal, node);
            let either = Rvalue::Binary(BinaryOperator::BitOr, copy(any), copy(holds));
            builder.assign(Place::from(any), either, node);
        });
        any
    }

    /// A `bool` local that says no element from `first` up to `stop` would replace `best`: none
    /// is better, as `test` compares, or a NaN. Every element is read and nothing is decided
    /// along the way, so the loop becomes vector instructions.
    fn none_better(
        &mut self,
        (element, best, test): (&dyn Fn(Local) -> Place, Local, BinaryOperator),
        (first, stop): (Local, Local),
        node: NodeId,
    ) -> Local {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let boolean = self.boolean_type();
        let within = self.temporary(boolean, node);
        let yes = Operand::Constant(Constant {
            ty: boolean,
            value: ConstantValue::Bool(true),
        });
        self.assign(Place::from(within), Rvalue::Use(yes), node);
        let (value, holds) = (
            self.temporary(self.body.locals[best.index()].ty, node),
            self.temporary(boolean, node),
        );
        self.stretch_loop((first, stop, 1), node, &mut |builder, index| {
            let read = Rvalue::Use(Operand::Copy(element(index)));
            builder.assign(Place::from(value), read, node);
            for (test, other) in [(test, best), (BinaryOperator::NotEqual, value)] {
                let replaces = Rvalue::Binary(test, copy(value), copy(other));
                builder.assign(Place::from(holds), replaces, node);
                let not = Rvalue::Unary(mir::UnaryOperator::Not, copy(holds));
                builder.assign(Place::from(holds), not, node);
                let both = Rvalue::Binary(BinaryOperator::BitAnd, copy(within), copy(holds));
                builder.assign(Place::from(within), both, node);
            }
        });
        within
    }

    /// Runs `each` with an index that counts from `first` up to `stop`, not included, by `stride`.
    pub(crate) fn stretch_loop(
        &mut self,
        (first, stop, stride): (Local, Local, i128),
        node: NodeId,
        each: &mut dyn FnMut(&mut Self, Local),
    ) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let int = self.int_type();
        let index = self.temporary(int, node);
        self.assign(Place::from(index), Rvalue::Use(copy(first)), node);
        let (header, body, end) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(header);
        self.branch_if(
            (BinaryOperator::Less, copy(index), &copy(stop)),
            (body, end),
            node,
        );
        self.start(body);
        each(self, index);
        let stride = Operand::Constant(Constant::integer(int, stride));
        let sum = Rvalue::Binary(BinaryOperator::Add, copy(index), stride);
        self.assign(Place::from(index), sum, node);
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(end);
    }

    /// Ends the block with a branch to the first of `targets` when `left test right` holds, else
    /// to the second.
    pub(crate) fn branch_if(
        &mut self,
        (test, left, right): (BinaryOperator, Operand<'db>, &Operand<'db>),
        targets: (BlockId, BlockId),
        node: NodeId,
    ) {
        let holds = self.temporary(self.boolean_type(), node);
        let compared = Rvalue::Binary(test, left, right.clone());
        self.assign(Place::from(holds), compared, node);
        self.branch(Operand::Copy(Place::from(holds)), targets, node);
    }
}

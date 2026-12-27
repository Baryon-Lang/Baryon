//! Sums of a whole array, `a.sum()` (language reference, "Methods" in the arrays chapter), on
//! `Array` and `Fixed` arrays: floats through the runtime's pairwise sum, so they add in
//! `NumPy`'s order, and integers and `bool`s in a loop nest of their own. A `bool` adds as an
//! `int`, counting the `True` elements, as `NumPy` does (roadmap 1.9.36). `a.mean()` and
//! `a.var()` sum through here too, and sums along one axis are in the `axes` module.

use crate::axes::Reduced;
use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, LocalKind, Operand, Place, Projection, Rvalue,
    StatementKind, TerminatorKind,
};
use syntax::NodeId;
use types::TypeKind;

impl<'db> Builder<'db> {
    /// `a.sum()` on an `Array` or `Fixed` array of numbers, into `place`.
    ///
    /// Floats are added in `NumPy`'s pairwise tree, by a call of [`Builtin::Sum`], so the result
    /// has the same bits as `numpy.sum` and rounding error grows only with the logarithm of the
    /// length (chief designer, 2026-11-08, roadmap I.22). Integers are added in a loop nest from 0
    /// in row-major order (decision 0008), since integer addition is exact in any order; each
    /// addition is checked for overflow as `+` is, so a debug build panics and a release build
    /// wraps (decision 0030). An empty array sums to 0. The sum of a whole-array expression,
    /// such as `(a * b).sum()`, of floats or integers, is left to array expansion, which adds in
    /// the same order without storing the expression (decision 0041, amended).
    pub(crate) fn array_sum(&mut self, place: Place, array: NodeId, node: NodeId) {
        let ty = self.ty(array);
        let element = self.element(ty);
        if !matches!(element.kind(self.db), TypeKind::Primitive(_))
            && !self.is_float_parameter(element)
        {
            return self.unsupported(node, "`sum` of an array whose elements are not numbers");
        }
        // A complex sum must add in `NumPy`'s pairwise tree, as a float sum does, which the
        // runtime does not do for complex numbers yet; adding in a loop would give other bits.
        if self.is_complex(element) {
            return self.unsupported(node, "`sum` of an array of complex numbers");
        }
        let source = self.borrow(array);
        let result = self.ty(node);
        // Array expansion adds the elements in their own type, so a sum of integers from a float
        // start, which adds them in another, reads the stored array.
        let own =
            self.is_float(element) || self.summand_for(element, result) == self.summand(element);
        if own && self.just_assigned_expression(&source) {
            return self.expression_sum(place, (&source, element, result), node);
        }
        self.sum_of(place, (&source, ty, result), node);
    }

    /// `sum(a, start)` on a rank-1 array, into `place`: `start + a.sum()`, in the common type
    /// of the two, which is `numpy.sum(a, initial=start)` bit for bit when the types are one.
    pub(crate) fn array_sum_from(
        &mut self,
        place: Place,
        (array, start): (NodeId, NodeId),
        node: NodeId,
    ) {
        let result = self.ty(node);
        let total = Place::from(self.temporary(result, node));
        self.array_sum(total.clone(), array, node);
        let operands = (self.operand_as(start, result), Operand::Copy(total));
        self.arithmetic(place, BinaryOperator::Add, operands, result, node);
    }

    /// Whether the last statement of the current block assigns a whole-array expression to
    /// `place`, a temporary `Array` with no projection: the shape array expansion sums or
    /// reduces in one pass when a call of `Builtin::Sum`, `SumAlong`, `Min` or `Max` reads it next
    /// and nothing else does (decision 0041, amended).
    pub(crate) fn just_assigned_expression(&self, place: &Place) -> bool {
        let Some(declaration) = self.body.locals.get(place.local.index()) else {
            return false;
        };
        let last = self.body.blocks[self.current().index()].statements.last();
        place.projections.is_empty()
            && declaration.kind == LocalKind::Temporary
            && matches!(declaration.ty.kind(self.db), TypeKind::Array { .. })
            && matches!(
                last.map(|statement| &statement.kind),
                Some(StatementKind::Assign(stored, Rvalue::Elementwise(_))) if stored == place
            )
    }

    /// `e.sum()` of a whole-array expression `e` that has just been computed into the
    /// temporary `source`, with elements of type `element`, into `place` as `result`: a call of
    /// [`Builtin::Sum`] and a drop of `source` right after it, the shape array expansion sums
    /// without storing `e` (decision 0041, amended). It adds as [`sum_of`](Self::sum_of)
    /// would: floats in the pairwise tree, integers and `bool`s one at a time with checked `+`.
    fn expression_sum(
        &mut self,
        place: Place,
        (source, element, result): (&Place, types::Type<'db>, types::Type<'db>),
        node: NodeId,
    ) {
        let counted = self.summand(element);
        let total = self.temporary(counted, node);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::Sum),
                arguments: vec![Argument::Borrow(source.clone())],
                destination: Place::from(total),
                target: next,
                error: None,
            },
            node,
        );
        self.start(next);
        self.drop_now(source.local, node);
        let rvalue = self.coerce(Operand::Copy(Place::from(total)), counted, result);
        self.assign(place, rvalue, node);
    }

    /// The sum of the array at `source`, of type `ty`, into `place` as type `result`, as
    /// [`array_sum`](Self::array_sum) describes; the caller has checked the elements are real
    /// numbers. `a.mean()` and `a.var()` sum through here too.
    pub(crate) fn sum_of(
        &mut self,
        place: Place,
        (source, ty, result): (&Place, types::Type<'db>, types::Type<'db>),
        node: NodeId,
    ) {
        let element = self.element(ty);
        if self.is_float(element) || self.is_float_parameter(element) {
            let total = self.temporary(element, node);
            let next = self.new_block();
            self.terminate(
                TerminatorKind::Call {
                    callee: Callee::Builtin(Builtin::Sum),
                    arguments: vec![Argument::Borrow(source.clone())],
                    destination: Place::from(total),
                    target: next,
                    error: None,
                },
                node,
            );
            self.start(next);
            let rvalue = self.coerce(Operand::Copy(Place::from(total)), element, result);
            return self.assign(place, rvalue, node);
        }
        let lengths: Vec<Operand<'db>> = (0..self.rank(ty))
            .map(|dimension| self.length(source, ty, dimension, node))
            .collect();
        let counted = self.summand_for(element, result);
        let total = self.temporary(counted, node);
        let zero = Operand::Constant(self.number_constant(counted, 0));
        self.assign(Place::from(total), Rvalue::Use(zero), node);
        if self.adds_in_blocks(ty, element) {
            self.add_in_blocks(total, (source, element), &lengths, node);
            let rvalue = self.coerce(Operand::Copy(Place::from(total)), counted, result);
            return self.assign(place, rvalue, node);
        }
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, indices| {
            let value = source.clone().project(Projection::Index(indices.to_vec()));
            let value = builder.as_term(value, element, counted, node);
            let operands = (Operand::Copy(Place::from(total)), value);
            builder.arithmetic(
                Place::from(total),
                BinaryOperator::Add,
                operands,
                counted,
                node,
            );
        });
        let rvalue = self.coerce(Operand::Copy(Place::from(total)), counted, result);
        self.assign(place, rvalue, node);
    }

    /// `mask.any()`, or `mask.all()` when `all` is set, of the array of `bool`s at `source`,
    /// of type `ty`, into `place`: whether an element is `True`, or whether every one is.
    ///
    /// The `True` elements are counted as `mask.sum()` counts them, a loop the backend
    /// vectorizes, and the count is compared with 0 or with the number of elements. So an
    /// empty array gives `False` for `any` and `True` for `all`, as `NumPy` does. Cost: one
    /// pass over the whole array; it does not stop at the first element that settles it.
    pub(crate) fn truth_of(
        &mut self,
        place: Place,
        all: bool,
        (source, ty): (&Place, types::Type<'db>),
        node: NodeId,
    ) {
        let int = self.int_type();
        let count = self.temporary(int, node);
        self.sum_of(Place::from(count), (source, ty, int), node);
        let count = Operand::Copy(Place::from(count));
        if !all {
            let zero = Operand::Constant(self.number_constant(int, 0));
            let found = Rvalue::Binary(BinaryOperator::NotEqual, count, zero);
            return self.assign(place, found, node);
        }
        let size = self.temporary(int, node);
        let one = Operand::Constant(self.number_constant(int, 1));
        self.assign(Place::from(size), Rvalue::Use(one), node);
        for dimension in 0..self.rank(ty) {
            let length = self.length(source, ty, dimension, node);
            let operands = (Operand::Copy(Place::from(size)), length);
            self.arithmetic(
                Place::from(size),
                BinaryOperator::Multiply,
                operands,
                int,
                node,
            );
        }
        let size = Operand::Copy(Place::from(size));
        self.assign(
            place,
            Rvalue::Binary(BinaryOperator::Equal, count, size),
            node,
        );
    }

    /// `mask.any(axis=k)`, or `mask.all(axis=k)` when `all` is set, of the `bool`s `reduced`
    /// names: each place of the result starts at `False` for `any` and `True` for `all`, and
    /// every element is joined into its place with `|` or `&`, in row-major order. So a line
    /// without elements gives `False` for `any` and `True` for `all`, as in `NumPy`. Cost: one
    /// pass over the whole array, with no branch, so the backend vectorizes it.
    pub(crate) fn truth_along(&mut self, reduced: &Reduced<'_, 'db>, all: bool, node: NodeId) {
        let operator = if all {
            BinaryOperator::BitAnd
        } else {
            BinaryOperator::BitOr
        };
        self.zero_each(reduced, self.boolean_type(), i64::from(all), node);
        self.loop_nest(
            reduced.lengths,
            &mut Vec::new(),
            node,
            &mut |builder, indices| {
                let at = reduced.at(&reduced.without_axes(indices));
                let element = Projection::Index(indices.to_vec());
                let element = Operand::Copy(reduced.source.clone().project(element));
                let joined = Rvalue::Binary(operator, Operand::Copy(at.clone()), element);
                builder.assign(at, joined, node);
            },
        );
    }

    /// The type a sum of elements of type `element` adds in, as the checker's `summed` says:
    /// `int` for `bool`, which counts the `True` elements (roadmap 1.9.36), and for signed
    /// integers, `u64` for unsigned ones (decision 0122), and `element` itself otherwise.
    pub(crate) fn summand(&self, element: types::Type<'db>) -> types::Type<'db> {
        match element.kind(self.db) {
            TypeKind::Primitive(types::Primitive::Bool) => self.int_type(),
            TypeKind::Primitive(types::Primitive::Integer(integer)) if integer.is_signed() => {
                self.int_type()
            }
            TypeKind::Primitive(types::Primitive::Integer(_)) => types::Type::new(
                self.db,
                TypeKind::Primitive(types::Primitive::Integer(types::Integer::U64)),
            ),
            _ => element,
        }
    }

    /// The type a sum of elements of type `element` adds in when its result is `result`: as
    /// [`summand`](Self::summand) says, but `i64` for an integer narrower than 64 bits when the
    /// result is a float, and the float `result` itself for a 64-bit integer. So `a.mean()` of
    /// `u8` or `i32` elements sums them exactly, as the reference says, where adding in the
    /// element type overflowed (roadmap 1.9.178), and `a.mean()` of `i64` or `u64` elements adds
    /// them as floats, as `NumPy` does, where adding in 64 bits wrapped (roadmap 1.9.229);
    /// `a.sum()` adds in the type [`summand`](Self::summand) gives.
    fn summand_for(&self, element: types::Type<'db>, result: types::Type<'db>) -> types::Type<'db> {
        match element.kind(self.db) {
            TypeKind::Primitive(types::Primitive::Integer(integer)) if self.is_float(result) => {
                if integer.bits() < 64 {
                    self.int_type()
                } else {
                    result
                }
            }
            _ => self.summand(element),
        }
    }

    /// The element at `value`, of type `element`, as a term of a sum: converted through a
    /// temporary to the type [`summand`](Self::summand) gives, and read as it is when that is
    /// its own.
    pub(crate) fn as_summand(
        &mut self,
        value: Place,
        element: types::Type<'db>,
        node: NodeId,
    ) -> Operand<'db> {
        let counted = self.summand(element);
        self.as_term(value, element, counted, node)
    }

    /// The element at `value`, of type `element`, as a term of a sum that adds in `counted`:
    /// converted through a temporary when the types differ, and read as it is otherwise.
    pub(crate) fn as_term(
        &mut self,
        value: Place,
        element: types::Type<'db>,
        counted: types::Type<'db>,
        node: NodeId,
    ) -> Operand<'db> {
        if counted == element {
            return Operand::Copy(value);
        }
        let term = self.temporary(counted, node);
        self.assign(
            Place::from(term),
            Rvalue::Convert(Operand::Copy(value), counted),
            node,
        );
        Operand::Copy(Place::from(term))
    }
}

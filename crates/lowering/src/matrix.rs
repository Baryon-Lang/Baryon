//! The matrix product `a @ b` (language reference, "Whole-array arithmetic"), as a loop nest.
//!
//! `@` takes two `Array`s or two `Fixed` arrays: a matrix times a matrix, `(n, k) @ (k, m)`
//! giving `(n, m)`; a matrix times a vector, `(n, k) @ (k,)` giving `(n,)`; or a vector times a
//! matrix, `(k,) @ (k, m)` giving `(m,)`. Each entry of the result is the sum over `p` of
//! `a[…, p] * b[p, …]`, added one product at a time from `p = 0`, with the elements converted to
//! the result's element type first; integer `*` and `+` are checked for overflow as the
//! operators are (decision 0030). For two `Array`s the inner lengths must match, or the
//! program panics, as whole-array arithmetic does; for `Fixed` arrays the checker proved it.
//!
//! When `right` is a matrix the loops run over the result's rows, then `p`, then its columns,
//! adding a row of `right` times one number to a row of the result, so the innermost loop reads
//! and writes contiguous memory and vectorizes. Each entry still adds its products in the
//! textbook order, from `p = 0`, so the bits do not depend on the loop order (roadmap 3.10).
//! When `right` is a vector, each entry is summed in a local along a row of `left`. The result
//! is built in a temporary and moved to its place at the end, so `x = m @ x` reads the old `x`
//! throughout.
//!
//! Two `Array` matrices of one float type, `f32` or `f64`, multiply by a
//! [`Builtin::MatrixProduct`] call instead of the loops when they are large enough for it to be
//! faster ([`LEAST_PRODUCTS`]). The runtime multiplies them in cache blocks on every core, in the
//! same order for each entry, so the choice does not change a bit (roadmap 3.10.15). In a
//! package built with `--blas` (decision 0040, roadmap 3.10.2) every such product calls the
//! system BLAS, which does not keep that order, so the last bits can differ.
//!
//! An `Array` matrix and a vector of the same float type, on either side, call `matrix_vector` or
//! `vector_matrix` of `<std>/arrays_products.byn` when they take [`LEAST_GROUPED`] products or
//! more. They read several rows together and share a large matrix among the cores, with the bits of
//! the loops (roadmap 3.10.19 and 3.10.23). `Fixed` arrays, integers and mixed element types keep
//! the loops.

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Constant, Local, Operand, Place, Projection, Rvalue,
    TerminatorKind,
};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Type, TypeKind};

/// The products, `rows * inner * columns`, from which the runtime multiplies two matrices faster
/// than the loops: those of two 12 × 12 matrices.
const LEAST_PRODUCTS: i128 = 1728;

/// The fewest rows, inner length and columns of a product the runtime computes faster than the
/// loops. It copies both operands first, which fewer sums an element do not repay.
const LEAST_LENGTH: i128 = 4;

/// The products of a matrix and a vector from which reading several rows together is worth a call:
/// those of an 8 × 8 matrix.
const LEAST_GROUPED: i128 = 64;

impl<'db> Builder<'db> {
    /// Whether `node` is the binary operation `a @ b`.
    pub(crate) fn is_matrix_product(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::BinaryOperation
            && self.tree.node(node).operator() == Operator::MatrixMultiply
    }

    /// `left @ right`, the binary operation `node`, into `place`.
    pub(crate) fn matrix_product(&mut self, place: Place, node: NodeId) {
        let (Some(left), Some(right)) = (
            self.tree.child(node, Role::Left),
            self.tree.child(node, Role::Right),
        ) else {
            return;
        };
        let (left_type, right_type, ty) = (self.ty(left), self.ty(right), self.ty(node));
        let (left_rank, right_rank) = (self.rank(left_type), self.rank(right_type));
        let (left_element, right_element) = (self.element(left_type), self.element(right_type));
        let element = self.element(ty);
        // An element type that is a parameter bounded by `Float` is `f32` or `f64` in every
        // instance (roadmap 3.10.16).
        let number = matches!(element.kind(self.db), TypeKind::Primitive(_))
            || self.is_float_parameter(element);
        if !number {
            return self.unsupported(node, "`@` of arrays whose elements are not numbers");
        }
        let (left, right) = (self.borrow(left), self.borrow(right));
        // The length of the dimension `p` runs over, on each side.
        let inner = self.length(&left, left_type, left_rank - 1, node);
        if matches!(left_type.kind(self.db), TypeKind::Array { .. }) {
            let other = self.length(&right, right_type, 0, node);
            self.same_length(left_rank - 1, inner.clone(), other, node);
        }
        // The result's lengths: `left`'s rows, if it is a matrix, then `right`'s columns, if it
        // is a matrix.
        let mut lengths = Vec::new();
        if left_rank == 2 {
            lengths.push(self.length(&left, left_type, 0, node));
        }
        if right_rank == 2 {
            lengths.push(self.length(&right, right_type, 1, node));
        }
        let result = self.temporary(ty, node);
        let start = if let TypeKind::Array { .. } = ty.kind(self.db) {
            Rvalue::NewArray(ty, lengths.clone())
        } else {
            let Some(zeros) = self.filled(ty, 0, node) else {
                return;
            };
            Rvalue::Use(zeros)
        };
        self.assign(Place::from(result), start, node);
        let float = self.is_float(element) || self.is_float_parameter(element);
        let arrays = [left_type, right_type]
            .iter()
            .all(|ty| matches!(ty.kind(self.db), TypeKind::Array { .. }));
        let alike = float && arrays && (left_element, right_element) == (element, element);
        let callable = alike && (left_rank, right_rank) == (2, 2);
        let grouped = match (left_rank, right_rank) {
            (2, 1) if alike => self.library_function("arrays_products", "matrix_vector"),
            (1, 2) if alike => self.library_function("arrays_products", "vector_matrix"),
            _ => None,
        };
        let blas = *self.package.blas(self.db);
        let multiply = |builder: &mut Self, call: bool| {
            if call {
                let callee =
                    grouped.map_or(Callee::Builtin(Builtin::MatrixProduct { blas }), |item| {
                        Callee::Function {
                            item,
                            type_arguments: vec![element],
                        }
                    });
                builder.multiply_call(callee, &left, &right, result, node);
            } else {
                builder.loops(
                    &left,
                    &right,
                    result,
                    (left_element, right_element, element),
                    (&lengths, &inner),
                    (left_rank, right_rank),
                    node,
                );
            }
        };
        if grouped.is_some() {
            let products = self.product_count(&[&lengths[0], &inner], node);
            let large = self.at_least(products, LEAST_GROUPED, node);
            self.choose(large, node, multiply);
        } else if callable && !blas {
            let large = self.many_products([&lengths[0], &inner, &lengths[1]], node);
            self.choose(large, node, multiply);
        } else {
            multiply(self, callable);
        }
        let moved = self.take(Place::from(result), ty);
        self.assign(place, Rvalue::Use(moved), node);
    }

    /// `result = left @ right` by a call of `callee`, a [`Builtin::MatrixProduct`] or the library's
    /// function for a matrix and a vector.
    fn multiply_call(
        &mut self,
        callee: Callee<'db>,
        left: &Place,
        right: &Place,
        result: Local,
        node: NodeId,
    ) {
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        self.then(node, |target| TerminatorKind::Call {
            callee,
            arguments: vec![
                Argument::Borrow(left.clone()),
                Argument::Borrow(right.clone()),
                Argument::InOut(Place::from(result)),
            ],
            destination: Place::from(nothing),
            target,
            error: None,
        });
    }

    /// Whether a product of the `lengths` rows, inner length and columns is large enough for the
    /// runtime: at least [`LEAST_PRODUCTS`], and [`LEAST_LENGTH`] in each length.
    fn many_products(&mut self, lengths: [&Operand<'db>; 3], node: NodeId) -> Operand<'db> {
        let products = self.product_count(&lengths, node);
        let many = self.at_least(products, LEAST_PRODUCTS, node);
        let long = lengths.map(|length| self.at_least(length.clone(), LEAST_LENGTH, node));
        let boolean = self.boolean_type();
        long.into_iter().fold(many, |all, long| {
            let both = self.temporary(boolean, node);
            let value = Rvalue::Binary(BinaryOperator::BitAnd, all, long);
            self.assign(Place::from(both), value, node);
            Operand::Copy(Place::from(both))
        })
    }

    /// The number of products `@` adds up: the lengths of the loops it takes, multiplied. It
    /// cannot overflow an `int`: its square is at most the product of the sizes of the two
    /// operands and the result, each an array in memory, of fewer than `2**42` elements.
    fn product_count(&mut self, lengths: &[&Operand<'db>], node: NodeId) -> Operand<'db> {
        let int = self.int_type();
        let products = self.temporary(int, node);
        let count = || Operand::Copy(Place::from(products));
        let one = Rvalue::Use(Operand::Constant(Constant::integer(int, 1)));
        self.assign(Place::from(products), one, node);
        for &length in lengths {
            let more = Rvalue::Binary(BinaryOperator::Multiply, count(), length.clone());
            self.assign(Place::from(products), more, node);
        }
        count()
    }

    /// Whether the `int` `count` is at least `least`.
    fn at_least(&mut self, count: Operand<'db>, least: i128, node: NodeId) -> Operand<'db> {
        let least = Operand::Constant(Constant::integer(self.int_type(), least));
        let holds = self.temporary(self.boolean_type(), node);
        let test = Rvalue::Binary(BinaryOperator::GreaterEqual, count, least);
        self.assign(Place::from(holds), test, node);
        Operand::Copy(Place::from(holds))
    }

    /// The loop nest of `left @ right` into the temporary `result`, whose shape is `lengths`, with
    /// `inner` the length `p` runs over: by rows when `right` is a matrix, by entries when it is
    /// a vector.
    #[expect(
        clippy::too_many_arguments,
        reason = "the operands and shapes `@` already worked out"
    )]
    fn loops(
        &mut self,
        left: &Place,
        right: &Place,
        result: Local,
        (left_element, right_element, element): (Type<'db>, Type<'db>, Type<'db>),
        (lengths, inner): (&[Operand<'db>], &Operand<'db>),
        (left_rank, right_rank): (u32, u32),
        node: NodeId,
    ) {
        let (total, product) = (self.temporary(element, node), self.temporary(element, node));
        let (a, b) = (self.temporary(element, node), self.temporary(element, node));
        let operands = Operands {
            left,
            right,
            result,
            elements: (left_element, right_element, element),
            locals: (a, b, product, total),
        };
        if right_rank == 2 {
            self.by_rows(&operands, lengths, inner, left_rank == 2, node);
        } else {
            self.by_entries(&operands, lengths, inner, left_rank == 2, node);
        }
    }

    /// `a = left[...]` and `b = right[...]` at the indices `row` and `column`, each converted to
    /// the result's element type, then `product = a * b`.
    fn read_product(
        &mut self,
        operands: &Operands<'_, 'db>,
        row: Vec<Local>,
        column: Vec<Local>,
        node: NodeId,
    ) {
        let (left_element, right_element, element) = operands.elements;
        let (a, b, product, _) = operands.locals;
        for (local, array, indices, from) in [
            (a, operands.left, row, left_element),
            (b, operands.right, column, right_element),
        ] {
            let value = Operand::Copy(array.clone().project(Projection::Index(indices)));
            let rvalue = self.coerce(value, from, element);
            self.assign(Place::from(local), rvalue, node);
        }
        let copy = |local: Local| Operand::Copy(Place::from(local));
        self.arithmetic(
            Place::from(product),
            BinaryOperator::Multiply,
            (copy(a), copy(b)),
            element,
            node,
        );
    }

    /// A matrix or a vector times a vector: each entry of the result is a sum over `p` in a
    /// local, written once. `left`'s row is read along its contiguous last dimension.
    fn by_entries(
        &mut self,
        operands: &Operands<'_, 'db>,
        lengths: &[Operand<'db>],
        inner: &Operand<'db>,
        left_is_matrix: bool,
        node: NodeId,
    ) {
        let element = operands.elements.2;
        let (_, _, product, total) = operands.locals;
        self.loop_nest(lengths, &mut Vec::new(), node, &mut |builder, outer| {
            let zero = Operand::Constant(builder.number_constant(element, 0));
            builder.assign(Place::from(total), Rvalue::Use(zero), node);
            builder.loop_nest(
                std::slice::from_ref(inner),
                &mut Vec::new(),
                node,
                &mut |builder, step| {
                    let mut row: Vec<Local> = outer[..usize::from(left_is_matrix)].to_vec();
                    row.push(step[0]);
                    builder.read_product(operands, row, vec![step[0]], node);
                    let copy = |local: Local| Operand::Copy(Place::from(local));
                    builder.arithmetic(
                        Place::from(total),
                        BinaryOperator::Add,
                        (copy(total), copy(product)),
                        element,
                        node,
                    );
                },
            );
            let at = Place::from(operands.result).project(Projection::Index(outer.to_vec()));
            builder.assign(at, Rvalue::Use(Operand::Copy(Place::from(total))), node);
        });
    }

    /// A matrix or a vector times a matrix, row by row: the result's row is set to zero, then
    /// for each `p` the row `left[i, p] * right[p, :]` is added to it. Each entry still adds its
    /// products one at a time from `p = 0`, so the result has the same bits as the textbook
    /// order, but the innermost loop runs along a row of `right` and of the result, contiguous
    /// in memory, which the backend vectorizes: 0.36 s instead of 0.92 s for two 1000 × 1000
    /// matrices.
    fn by_rows(
        &mut self,
        operands: &Operands<'_, 'db>,
        lengths: &[Operand<'db>],
        inner: &Operand<'db>,
        left_is_matrix: bool,
        node: NodeId,
    ) {
        let element = operands.elements.2;
        let (_, _, product, total) = operands.locals;
        let rows = &lengths[..usize::from(left_is_matrix)];
        let columns = &lengths[usize::from(left_is_matrix)..];
        self.loop_nest(rows, &mut Vec::new(), node, &mut |builder, row| {
            builder.loop_nest(columns, &mut Vec::new(), node, &mut |builder, column| {
                let mut at = row.to_vec();
                at.extend_from_slice(column);
                let zero = Operand::Constant(builder.number_constant(element, 0));
                let place = Place::from(operands.result).project(Projection::Index(at));
                builder.assign(place, Rvalue::Use(zero), node);
            });
            builder.loop_nest(
                std::slice::from_ref(inner),
                &mut Vec::new(),
                node,
                &mut |builder, step| {
                    let p = step[0];
                    builder.loop_nest(columns, &mut Vec::new(), node, &mut |builder, column| {
                        let mut from_left = row.to_vec();
                        from_left.push(p);
                        let from_right = vec![p, column[0]];
                        builder.read_product(operands, from_left, from_right, node);
                        let mut at = row.to_vec();
                        at.push(column[0]);
                        let place = Place::from(operands.result).project(Projection::Index(at));
                        builder.assign(
                            Place::from(total),
                            Rvalue::Use(Operand::Copy(place.clone())),
                            node,
                        );
                        let copy = |local: Local| Operand::Copy(Place::from(local));
                        builder.arithmetic(
                            place,
                            BinaryOperator::Add,
                            (copy(total), copy(product)),
                            element,
                            node,
                        );
                    });
                },
            );
        });
    }
}

/// What both loop orders of `@` read and write.
struct Operands<'place, 'db> {
    /// The borrowed left operand.
    left: &'place Place,
    /// The borrowed right operand.
    right: &'place Place,
    /// The temporary that holds the result until it is moved to its place.
    result: Local,
    /// The element types of `left`, `right` and the result.
    elements: (Type<'db>, Type<'db>, Type<'db>),
    /// Locals of the result's element type: `left`'s element, `right`'s element, their product
    /// and a running sum.
    locals: (Local, Local, Local, Local),
}

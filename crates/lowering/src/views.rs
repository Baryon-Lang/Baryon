//! `a.T` and `a.reshape(shape)` as views (decision 0074, roadmap 1.14.8): places that end in a
//! [`Transpose`](mir::Projection::Transpose) or [`Reshape`](mir::Projection::Reshape) step,
//! used wherever a slice's view is (the `slices` module): borrowed by a call, read as a leaf of
//! a whole-array expression, or assigned into, which writes the array's own elements.
//!
//! `reshape` checks before the view is built that its lengths are not negative and hold as
//! many elements as the array, and panics otherwise, where `NumPy` raises `ValueError`. The
//! checker allows it only on an array known to lie in memory in row-major order, a variable
//! the function holds or a `Fixed` array, which is what the `Reshape` step requires.

use crate::builder::Builder;
use mir::{
    BinaryOperator, Check, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue,
    TerminatorKind, UnaryOperator,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `node` is `a.T`, `a.transpose()` or `a.reshape(...)` of an array, a view of its
    /// memory.
    pub(crate) fn is_array_view(&self, node: NodeId) -> bool {
        self.view_parts(node).is_some()
    }

    /// The array `node` views and the view it is, `T` or `reshape`, for `a.T`, `a.transpose()`,
    /// with or without an order of axes, or `a.reshape(...)`; `None` for any other node.
    fn view_parts(&self, node: NodeId) -> Option<(NodeId, &'static str)> {
        let called = self.tree.kind(node) == SyntaxKind::Call;
        let attribute = if called {
            self.tree.child(node, Role::Function)?
        } else {
            node
        };
        if self.tree.kind(attribute) != SyntaxKind::Attribute || !self.is_array(self.ty(node)) {
            return None;
        }
        let name = self.text_of(self.tree.child(attribute, Role::Attribute)?);
        let wanted = match (called, name) {
            (false, "T") | (true, "transpose") => "T",
            (true, "reshape") => "reshape",
            _ => return None,
        };
        let value = self.tree.child(attribute, Role::Value)?;
        self.is_array(self.ty(value)).then_some((value, wanted))
    }

    /// The array `node` as a leaf of a whole-array expression: read where it is, when it names
    /// an array or is a conditional that lends one, or the new array it computes.
    pub(crate) fn array_leaf(&mut self, node: NodeId) -> Operand<'db> {
        if self.typed.lends_in_place(node) {
            return Operand::Copy(self.borrow(node));
        }
        let named = matches!(
            self.tree.kind(node),
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript
        ) || self.is_array_view(node);
        if named
            && !self.is_selection(node)
            && let Some(place) = self.place(node)
        {
            return Operand::Copy(place);
        }
        self.operand(node)
    }

    /// The view `node` names, `a.T` or `a.reshape(...)`: the array's place followed by a
    /// `Transpose` step, or by a `Reshape` step after the check of its lengths. `None` after
    /// an error, or for any other node.
    pub(crate) fn array_view(&mut self, node: NodeId) -> Option<Place> {
        let (value, attribute) = self.view_parts(node)?;
        let base = self.borrow(value);
        if attribute == "T" {
            let order = self.transpose_order(node, self.rank(self.ty(value)))?;
            return Some(base.project(Projection::Transpose(order)));
        }
        let lengths = self.reshape_lengths(node)?;
        let inferred = self.inferred_position(node);
        self.check_reshape(&base, value, (&lengths, inferred), node);
        Some(base.project(Projection::Reshape(lengths)))
    }

    /// The value of the `reshape` call `node`, whose view is `place`, when the array it reshapes
    /// was made in the same expression: that array, moved into its new shape, with nothing
    /// copied (decision 0074, amended 2026-12-24). `None` for a view of an array that something
    /// else holds, whose elements a value must copy.
    pub(crate) fn reshaped_array(&mut self, node: NodeId, place: &Place) -> Option<Operand<'db>> {
        let [Projection::Reshape(lengths)] = place.projections.as_slice() else {
            return None;
        };
        let (array, _) = self.view_parts(node)?;
        let made = matches!(
            self.tree.kind(array),
            SyntaxKind::Call
                | SyntaxKind::BinaryOperation
                | SyntaxKind::UnaryOperation
                | SyntaxKind::Compare
        ) && !self.is_array_view(array)
            && matches!(self.ty(array).kind(self.db), TypeKind::Array { .. });
        if !made || self.body.lent.contains(&place.local) {
            return None;
        }
        let ty = self.ty(node);
        let mut operands = vec![Operand::Move(Place::from(place.local))];
        operands.extend(
            lengths
                .iter()
                .map(|&length| Operand::Copy(Place::from(length))),
        );
        let kept = self.temporary(ty, node);
        self.assign(Place::from(kept), Rvalue::Reshaped(ty, operands), node);
        self.drop_later(kept);
        Some(Operand::Move(Place::from(kept)))
    }

    /// The order of the axes in the view `node` of an array of `rank` dimensions: all the other
    /// way round for `a.T` and `a.transpose()`, or the constants of `c.transpose(1, 2, 0)`,
    /// which the checker requires to name each axis once, a negative one from the end.
    fn transpose_order(&self, node: NodeId, rank: u32) -> Option<Vec<u32>> {
        let arguments = self.tree.child(node, Role::Arguments);
        let written = arguments.map_or_else(Vec::new, |list| self.items_or_tuple(list));
        if written.is_empty() {
            return Some((0..rank).rev().collect());
        }
        written
            .into_iter()
            .map(|axis| {
                let axis = self.constant_integer(axis)?;
                u32::try_from(axis + i128::from(rank) * i128::from(axis < 0)).ok()
            })
            .collect()
    }

    /// The items of the argument list `arguments`, or those of its one tuple written out.
    fn items_or_tuple(&self, arguments: NodeId) -> Vec<NodeId> {
        let written: Vec<NodeId> = self.tree.children_with(arguments, Role::Item).collect();
        match written[..] {
            [tuple] if self.tree.kind(tuple) == SyntaxKind::Tuple => {
                self.tree.children_with(tuple, Role::Item).collect()
            }
            _ => written,
        }
    }

    /// Which length of the `reshape` call `node` is written `-1`, to be worked out from the
    /// others (decision 0074, amended 2026-12-24). The checker lets one be. A length that the
    /// program computes as -1 is not one.
    fn inferred_position(&self, node: NodeId) -> Option<usize> {
        let arguments = self.tree.child(node, Role::Arguments)?;
        self.items_or_tuple(arguments)
            .into_iter()
            .position(|length| {
                self.tree.kind(length) == SyntaxKind::UnaryOperation
                    && self.text_of(length).replace(' ', "") == "-1"
            })
    }

    /// The lengths of the `reshape` call `node`, each evaluated once into an `i64` local, in
    /// order: its arguments, or the items of its one tuple argument, which may be written out
    /// or be a value such as `b.shape` (roadmap 1.7.100).
    fn reshape_lengths(&mut self, node: NodeId) -> Option<Vec<Local>> {
        let arguments = self.tree.child(node, Role::Arguments)?;
        let written = self.items_or_tuple(arguments);
        let int = self.int_type();
        if let [shape] = written[..]
            && let ty = self.ty(shape)
            && let TypeKind::Tuple(items) = ty.kind(self.db)
        {
            let held = self.temporary(ty, shape);
            self.write(Place::from(held), ty, shape);
            let fields = (0u32..).take(items.len());
            return Some(
                fields
                    .map(|field| {
                        let local = self.temporary(int, shape);
                        let item = Place::from(held).project(Projection::Field(field));
                        self.assign(Place::from(local), Rvalue::Use(Operand::Copy(item)), shape);
                        local
                    })
                    .collect(),
            );
        }
        Some(
            written
                .into_iter()
                .map(|length| {
                    let local = self.temporary(int, length);
                    let operand = self.operand_as(length, int);
                    self.assign(Place::from(local), Rvalue::Use(operand), length);
                    local
                })
                .collect(),
        )
    }

    /// Asserts that `lengths` are each 0 or more and that their product is the number of
    /// elements of the array at `base`, written as `value`.
    ///
    /// The product is formed from the last length to the first with overflow checked at each
    /// step, so each partial product, which is the stride the backend gives that dimension, is
    /// known to fit in an `int`: a wrapped product such as `4 * (2**62 + 1)`, which is 4,
    /// would otherwise pass and let the view reach past the array. The check is a
    /// [`ReshapeSize`](Check::ReshapeSize), not an overflow check, so a release build keeps it.
    /// When a length is negative or the product overflows, the count the panic reports is -1,
    /// which the runtime words as such rather than printing a wrapped product.
    ///
    /// The length at `inferred`, if there is one, is worked out here and written to its local.
    fn check_reshape(
        &mut self,
        base: &Place,
        value: NodeId,
        (lengths, inferred): (&[Local], Option<usize>),
        node: NodeId,
    ) {
        let int = self.int_type();
        let boolean = self.boolean_type();
        let ty = self.ty(value);
        let size = self.temporary(int, node);
        self.assign(
            Place::from(size),
            Rvalue::Use(Operand::Constant(Constant::integer(int, 1))),
            node,
        );
        for dimension in 0..self.rank(ty) {
            let length = self.length(base, ty, dimension, node);
            self.multiply_into(size, length, node);
        }
        let mut given = lengths.to_vec();
        let wanted = inferred.map(|position| given.remove(position));
        let (elements, valid) = self.shape_elements(&given, node);
        if let Some(wanted) = wanted {
            self.infer_length(wanted, size, (elements, valid), node);
        }
        let same = self.temporary(boolean, node);
        self.assign(
            Place::from(same),
            Rvalue::Binary(
                BinaryOperator::Equal,
                Operand::Copy(Place::from(elements)),
                Operand::Copy(Place::from(size)),
            ),
            node,
        );
        self.and_into(valid, same, node);
        self.then(node, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(valid)),
            check: Check::ReshapeSize {
                size: Operand::Copy(Place::from(size)),
                elements: Operand::Copy(Place::from(elements)),
            },
            target,
        });
    }

    /// Writes to `wanted` the length that `reshape` works out: `size` divided by `elements`, the
    /// number of elements the other lengths hold, rounded down. `elements` becomes the number the
    /// whole shape then holds, which differs from `size` when the division is not exact, and
    /// `valid` false when the others hold none, since then any length would do; `NumPy` raises
    /// `ValueError` for both.
    ///
    /// Each partial product of the whole shape is at most `size`, so none overflows.
    fn infer_length(
        &mut self,
        wanted: Local,
        size: Local,
        (elements, valid): (Local, Local),
        node: NodeId,
    ) {
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let number = |value: i128| Operand::Constant(Constant::integer(int, value));
        let some = self.temporary(boolean, node);
        let positive = Rvalue::Binary(BinaryOperator::Greater, copy(elements), number(0));
        self.assign(Place::from(some), positive, node);
        self.and_into(valid, some, node);
        // The divisor is `elements`, or 1 where that is 0 or -1 and the check below fails:
        // elements * s + (1 - s) with s the flag as 0 or 1.
        let flag = self.temporary(int, node);
        self.assign(Place::from(flag), Rvalue::Convert(copy(some), int), node);
        let other = self.temporary(int, node);
        let rest = Rvalue::Binary(BinaryOperator::Subtract, number(1), copy(flag));
        self.assign(Place::from(other), rest, node);
        let divisor = self.temporary(int, node);
        self.assign(Place::from(divisor), Rvalue::Use(copy(elements)), node);
        self.multiply_into(divisor, copy(flag), node);
        let sum = Rvalue::Binary(BinaryOperator::Add, copy(divisor), copy(other));
        self.assign(Place::from(divisor), sum, node);
        let quotient = Rvalue::Binary(BinaryOperator::FloorDivide, copy(size), copy(divisor));
        self.assign(Place::from(wanted), quotient, node);
        // The count to report: elements * wanted, or `elements` itself, 0 or -1, where the
        // others hold none: elements * (wanted * s + (1 - s)).
        let factor = self.temporary(int, node);
        self.assign(Place::from(factor), Rvalue::Use(copy(wanted)), node);
        self.multiply_into(factor, copy(flag), node);
        let sum = Rvalue::Binary(BinaryOperator::Add, copy(factor), copy(other));
        self.assign(Place::from(factor), sum, node);
        self.multiply_into(elements, copy(factor), node);
    }

    /// The number of elements `lengths` hold, and whether they are valid: each 0 or more, and
    /// their product, formed from the last length to the first with overflow checked at each
    /// step, within an `int`. When they are not valid the count is -1.
    fn shape_elements(&mut self, lengths: &[Local], node: NodeId) -> (Local, Local) {
        let int = self.int_type();
        let boolean = self.boolean_type();
        let elements = self.temporary(int, node);
        let valid = self.temporary(boolean, node);
        self.assign(
            Place::from(elements),
            Rvalue::Use(Operand::Constant(Constant::integer(int, 1))),
            node,
        );
        self.assign(
            Place::from(valid),
            Rvalue::Use(Operand::Constant(Constant {
                ty: boolean,
                value: ConstantValue::Bool(true),
            })),
            node,
        );
        let zero = Operand::Constant(Constant::integer(int, 0));
        for &length in lengths.iter().rev() {
            let counted = self.temporary(boolean, node);
            self.assign(
                Place::from(counted),
                Rvalue::Binary(
                    BinaryOperator::GreaterEqual,
                    Operand::Copy(Place::from(length)),
                    zero.clone(),
                ),
                node,
            );
            self.and_into(valid, counted, node);
            let pair = self.temporary(
                Type::new(self.db, TypeKind::Tuple(vec![int, boolean])),
                node,
            );
            self.assign(
                Place::from(pair),
                Rvalue::CheckedBinary(
                    BinaryOperator::Multiply,
                    Operand::Copy(Place::from(elements)),
                    Operand::Copy(Place::from(length)),
                ),
                node,
            );
            let fitted = self.temporary(boolean, node);
            self.assign(
                Place::from(fitted),
                Rvalue::Unary(
                    UnaryOperator::Not,
                    Operand::Copy(Place::from(pair).project(Projection::Field(1))),
                ),
                node,
            );
            self.and_into(valid, fitted, node);
            self.assign(
                Place::from(elements),
                Rvalue::Use(Operand::Copy(
                    Place::from(pair).project(Projection::Field(0)),
                )),
                node,
            );
        }
        // The count to report: `elements` when the lengths are valid, else -1, as
        // elements * v + (v - 1) with v the flag as 0 or 1.
        let flag = self.temporary(int, node);
        self.assign(
            Place::from(flag),
            Rvalue::Convert(Operand::Copy(Place::from(valid)), int),
            node,
        );
        self.multiply_into(elements, Operand::Copy(Place::from(flag)), node);
        let offset = self.temporary(int, node);
        self.assign(
            Place::from(offset),
            Rvalue::Binary(
                BinaryOperator::Subtract,
                Operand::Copy(Place::from(flag)),
                Operand::Constant(Constant::integer(int, 1)),
            ),
            node,
        );
        self.assign(
            Place::from(elements),
            Rvalue::Binary(
                BinaryOperator::Add,
                Operand::Copy(Place::from(elements)),
                Operand::Copy(Place::from(offset)),
            ),
            node,
        );
        (elements, valid)
    }

    /// `local = local * factor`, for `i64` counts of elements.
    fn multiply_into(&mut self, local: Local, factor: Operand<'db>, node: NodeId) {
        self.assign(
            Place::from(local),
            Rvalue::Binary(
                BinaryOperator::Multiply,
                Operand::Copy(Place::from(local)),
                factor,
            ),
            node,
        );
    }

    /// `local = local & other`, for `bool` conditions.
    fn and_into(&mut self, local: Local, other: Local, node: NodeId) {
        self.assign(
            Place::from(local),
            Rvalue::Binary(
                BinaryOperator::BitAnd,
                Operand::Copy(Place::from(local)),
                Operand::Copy(Place::from(other)),
            ),
            node,
        );
    }
}

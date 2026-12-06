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
    TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};

impl<'db> Builder<'db> {
    /// Whether `node` is `a.T` or `a.reshape(...)` of an array, a view of its memory.
    pub(crate) fn is_array_view(&self, node: NodeId) -> bool {
        self.view_parts(node).is_some()
    }

    /// The array `node` views and the attribute named, `T` or `reshape`, for `a.T` or
    /// `a.reshape(...)`; `None` for any other node.
    fn view_parts(&self, node: NodeId) -> Option<(NodeId, &'static str)> {
        let (attribute, wanted) = match self.tree.kind(node) {
            SyntaxKind::Attribute => (node, "T"),
            SyntaxKind::Call => (self.tree.child(node, Role::Function)?, "reshape"),
            _ => return None,
        };
        if self.tree.kind(attribute) != SyntaxKind::Attribute
            || !self.is_array(self.ty(node))
            || self.text_of(self.tree.child(attribute, Role::Attribute)?) != wanted
        {
            return None;
        }
        let value = self.tree.child(attribute, Role::Value)?;
        self.is_array(self.ty(value)).then_some((value, wanted))
    }

    /// The view `node` names, `a.T` or `a.reshape(...)`: the array's place followed by a
    /// `Transpose` step, or by a `Reshape` step after the check of its lengths. `None` after
    /// an error, or for any other node.
    pub(crate) fn array_view(&mut self, node: NodeId) -> Option<Place> {
        let (value, attribute) = self.view_parts(node)?;
        let base = self.borrow(value);
        if attribute == "T" {
            return Some(base.project(Projection::Transpose));
        }
        let lengths = self.reshape_lengths(node)?;
        self.check_reshape(&base, value, &lengths, node);
        Some(base.project(Projection::Reshape(lengths)))
    }

    /// The lengths of the `reshape` call `node`, each evaluated once into an `i64` local, in
    /// order: its arguments, or the items of its one tuple argument.
    fn reshape_lengths(&mut self, node: NodeId) -> Option<Vec<Local>> {
        let arguments = self.tree.child(node, Role::Arguments)?;
        let mut written: Vec<NodeId> = self.tree.children_with(arguments, Role::Item).collect();
        if let [tuple] = written[..]
            && self.tree.kind(tuple) == SyntaxKind::Tuple
        {
            written = self.tree.children_with(tuple, Role::Item).collect();
        }
        let int = self.int_type();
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
    fn check_reshape(&mut self, base: &Place, value: NodeId, lengths: &[Local], node: NodeId) {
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
        let elements = self.temporary(int, node);
        let fits = self.temporary(boolean, node);
        self.assign(
            Place::from(elements),
            Rvalue::Use(Operand::Constant(Constant::integer(int, 1))),
            node,
        );
        self.assign(
            Place::from(fits),
            Rvalue::Use(Operand::Constant(Constant {
                ty: boolean,
                value: ConstantValue::Bool(true),
            })),
            node,
        );
        let zero = Operand::Constant(Constant::integer(int, 0));
        for &length in lengths {
            self.multiply_into(elements, Operand::Copy(Place::from(length)), node);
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
            self.and_into(fits, counted, node);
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
        self.and_into(fits, same, node);
        self.then(node, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(fits)),
            check: Check::ReshapeSize {
                size: Operand::Copy(Place::from(size)),
                elements: Operand::Copy(Place::from(elements)),
            },
            target,
        });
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

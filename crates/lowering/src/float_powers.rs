//! `x ** y` and `x **= y` on floats and complex numbers.
//!
//! `**` with an exponent written as 2, 0.5 or -1 is one instruction: `x * x`, a square root, or
//! `1 / x`. Each is the float nearest the exact answer. Any other `**` is a call of
//! [`MathFunction::Power`], C's `pow`, and so is every `math.pow(x, y)`, whatever its exponent,
//! as in Python.
//!
//! The choice is made here, from what the program says, and not by the backend's optimizer: LLVM
//! makes the same one, but only at `-O2`, so a debug and a release build once gave different last
//! digits (decision 0048, roadmap 1.9.2045). An exponent held in a variable that happens to be 2
//! is a call of `pow` in both.
//!
//! `**` on arrays is one operation of a whole-array expression, which the `array_expansion`
//! crate computes with the same rule.

use crate::builder::Builder;
use mir::{
    BinaryOperator, Constant, ConstantValue, Elementwise, MathFunction, Operand, Place, Rvalue,
    TerminatorKind,
};
use syntax::NodeId;
use types::{Float, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `place = base ** exponent` on the type `ty`, a float, a type parameter under `Float`, or a
    /// complex number, which `base` already has and the expression `exponent` converts to.
    pub(crate) fn float_power(
        &mut self,
        place: Place,
        (base, exponent): (Operand<'db>, NodeId),
        ty: Type<'db>,
        node: NodeId,
    ) {
        let written = if self.is_complex(ty) {
            None
        } else {
            self.written_number(exponent)
        };
        let copy = |local| Operand::Copy(Place::from(local));
        if written == Some(2.0) {
            let value = self.temporary(ty, node);
            self.assign(Place::from(value), Rvalue::Use(base), node);
            let square = Rvalue::Binary(BinaryOperator::Multiply, copy(value), copy(value));
            self.assign(place, square, node);
        } else if written == Some(-1.0) {
            let one = self.float_constant(1.0, ty, node);
            let inverse = Rvalue::Binary(BinaryOperator::Divide, one, base);
            self.assign(place, inverse, node);
        } else if written == Some(0.5) {
            self.square_root_power(place, base, ty, node);
        } else {
            let exponent = self.operand_as(exponent, ty);
            self.math_call(place, MathFunction::Power, vec![base, exponent], node);
        }
    }

    /// The [`Elementwise`] tree of `node`, the right side of `operator` on arrays of `element`s.
    pub(crate) fn right_tree(
        &mut self,
        operator: BinaryOperator,
        node: NodeId,
        element: Type<'db>,
    ) -> Option<Elementwise<'db>> {
        let tree = self.tree_of(node, element)?;
        Some(match tree {
            Elementwise::Leaf(exponent) if operator == BinaryOperator::Power => {
                Elementwise::Leaf(self.array_exponent(exponent, node, element))
            }
            other => other,
        })
    }

    /// `exponent`, the expression `node`, as an operand of `**` on arrays of `element`s.
    ///
    /// The `array_expansion` crate takes a constant there for a number the program writes. A
    /// `Final` is a name, not a written number, so it goes through a local, and `a ** N` gives
    /// each element the digits of `a[i] ** N` (roadmap 1.9.2069, issue #2012).
    pub(crate) fn array_exponent(
        &mut self,
        exponent: Operand<'db>,
        node: NodeId,
        element: Type<'db>,
    ) -> Operand<'db> {
        let named = matches!(exponent, Operand::Constant(_)) && !self.is_literal(node);
        if !named || !self.is_float(element) {
            return exponent;
        }
        let held = Place::from(self.temporary(element, node));
        self.assign(held.clone(), Rvalue::Use(exponent), node);
        Operand::Copy(held)
    }

    /// The number `node` writes, when it is a number literal, possibly signed. It is read from the
    /// program rather than from the operand, since an integer literal under a type parameter is
    /// converted when the program runs.
    #[expect(
        clippy::cast_precision_loss,
        reason = "only 2 and -1 matter, and no other integer rounds to them"
    )]
    fn written_number(&mut self, node: NodeId) -> Option<f64> {
        if !self.is_literal(node) {
            return None;
        }
        match self.literal(node).value {
            ConstantValue::Float(bits) => Some(f64::from_bits(bits)),
            ConstantValue::Integer(value) => Some(value as f64),
            _ => None,
        }
    }

    /// `place = base ** 0.5` on the float type `ty`: the square root, but with `pow`'s answers
    /// where the two differ, 0.0 for -0.0 and infinity for minus infinity.
    fn square_root_power(&mut self, place: Place, base: Operand<'db>, ty: Type<'db>, node: NodeId) {
        let copy = |local| Operand::Copy(Place::from(local));
        let value = self.temporary(ty, node);
        self.assign(Place::from(value), Rvalue::Use(base), node);
        let root = self.temporary(ty, node);
        self.math_call(
            Place::from(root),
            MathFunction::Sqrt,
            vec![copy(value)],
            node,
        );
        self.math_call(
            Place::from(root),
            MathFunction::Fabs,
            vec![copy(root)],
            node,
        );
        let lowest = self.float_constant(f64::NEG_INFINITY, ty, node);
        let infinite = self.temporary(self.boolean_type(), node);
        let test = Rvalue::Binary(BinaryOperator::Equal, copy(value), lowest);
        self.assign(Place::from(infinite), test, node);
        let (minus_infinity, end) = (self.new_block(), self.new_block());
        self.branch(copy(infinite), (minus_infinity, end), node);
        self.start(minus_infinity);
        let highest = self.float_constant(f64::INFINITY, ty, node);
        self.assign(Place::from(root), Rvalue::Use(highest), node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
        self.assign(place, Rvalue::Use(copy(root)), node);
    }

    /// The constant `value` at the type `ty`, a float or a type parameter under `Float`, which
    /// gets it converted from `f64`, since each instance has its own float type.
    fn float_constant(&mut self, value: f64, ty: Type<'db>, node: NodeId) -> Operand<'db> {
        if self.is_float(ty) {
            return Operand::Constant(Constant::float(ty, value));
        }
        let double = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
        let constant = Operand::Constant(Constant::float(double, value));
        let converted = self.temporary(ty, node);
        self.assign(Place::from(converted), Rvalue::Convert(constant, ty), node);
        Operand::Copy(Place::from(converted))
    }
}

//! `divmod(a, b)` and `pow(a, b)`, Python's operators written as calls (roadmap 1.7.72), and the
//! `**` that `pow` shares. Each computes its operands once, left to right, and is then exactly
//! what the operators are, so it costs what they cost. `pow(a, b, m)` is a call of a library
//! function, which the checker records.

use crate::builder::Builder;
use mir::{BinaryOperator, Operand, Place, Rvalue};
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// `divmod(left, right)`, the call `node`, into `place`: `(left // right, left % right)`, with
    /// the checks `//` and `%` make. The backend finds both from one division.
    pub(crate) fn quotient_and_remainder(
        &mut self,
        place: Place,
        (left, right): (NodeId, NodeId),
        node: NodeId,
    ) {
        let pair = self.ty(node);
        let TypeKind::Tuple(types) = pair.kind(self.db) else {
            return self.unsupported(node, "this `divmod`");
        };
        let Some(&ty) = types.first() else {
            return self.unsupported(node, "this `divmod`");
        };
        if !matches!(ty.kind(self.db), TypeKind::Primitive(_)) {
            return self.unsupported(node, "`divmod` on a type parameter");
        }
        let left = self.number_read_twice(left, ty);
        let right = self.number_read_twice(right, ty);
        // Both parts are in place before the pair is written, since `place` may hold an operand,
        // as in `pair = divmod(pair[0], pair[1])`.
        let mut parts = Vec::with_capacity(2);
        for operator in [BinaryOperator::FloorDivide, BinaryOperator::Remainder] {
            let part = self.temporary(ty, node);
            let operands = (left.clone(), right.clone());
            self.arithmetic(Place::from(part), operator, operands, ty, node);
            parts.push(Operand::Copy(Place::from(part)));
        }
        self.assign(place, Rvalue::Aggregate(pair, parts), node);
    }

    /// The number `node` converted to `ty`, held so that it can be read more than once: a
    /// constant as it is, anything else in a temporary.
    fn number_read_twice(&mut self, node: NodeId, ty: Type<'db>) -> Operand<'db> {
        let operand = self.operand_as(node, ty);
        if matches!(operand, Operand::Constant(_)) {
            return operand;
        }
        Operand::Copy(Place::from(self.held(ty, operand, node)))
    }

    /// `pow(base, exponent)`, the call `node`, into `place`: `base ** exponent`.
    pub(crate) fn power_call(&mut self, place: Place, operands: (NodeId, NodeId), node: NodeId) {
        let ty = self.ty(node);
        if !self.has_power(ty) {
            return self.unsupported(node, "`pow` on a type parameter");
        }
        self.power(place, operands, ty, node);
    }

    /// Whether `**` on the type `ty` is built: on numbers, and on a type parameter under `Float`.
    pub(crate) fn has_power(&self, ty: Type<'db>) -> bool {
        self.is_integer(ty)
            || self.is_float(ty)
            || self.is_complex(ty)
            || self.is_float_parameter(ty)
    }

    /// `base ** exponent` into `place`, both converted to `ty`, for which
    /// [`has_power`](Self::has_power) holds.
    pub(crate) fn power(
        &mut self,
        place: Place,
        (base, exponent): (NodeId, NodeId),
        ty: Type<'db>,
        node: NodeId,
    ) {
        let base = self.operand_as(base, ty);
        if self.is_integer(ty) {
            let exponent = self.operand_as(exponent, ty);
            return self.integer_power(place, (base, exponent), ty, node);
        }
        self.float_power(place, (base, exponent), ty, node);
    }
}

//! `x in a` and `x not in a` on an `Array` of numbers or `bool`s (roadmap 1.14.25): whether
//! any element equals `x`, as `NumPy`'s `(a == x).any()` gives it.

use crate::builder::Builder;
use mir::{BinaryOperator, Operand, Place, Projection, Rvalue, UnaryOperator};
use syntax::{NodeId, Operator};
use types::{Complex, Float, Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `value in array`, or `not in` for `operator`, into the `bool` at `place`. Each element
    /// is compared with `value` by `==` in the type both convert to, as `NumPy` promotes them:
    /// the shared type when they match, else `complex128` when either is complex, `f64` when
    /// either is a float, and `i64` for two kinds of whole numbers or `bool`s. So `2 in a`
    /// finds `2.0`, and a NaN is in no array.
    ///
    /// Cost: one pass over the elements, with no allocation. It reads every element, as
    /// `NumPy`'s `(a == x).any()` does.
    pub(crate) fn array_contains(
        &mut self,
        place: Place,
        operator: Operator,
        (value, array): (NodeId, NodeId),
        node: NodeId,
    ) {
        let ty = self.ty(array);
        let element = self.element(ty);
        let common = self.compared_as(self.ty(value), element);
        let boolean = self.boolean_type();
        let wanted = self.operand_as(value, common);
        let wanted = self.held(common, wanted, node);
        let source = self.borrow(array);
        let lengths: Vec<Operand<'db>> = (0..self.rank(ty))
            .map(|dimension| self.length(&source, ty, dimension, node))
            .collect();
        let found = self.temporary(boolean, node);
        let start = Rvalue::Use(Operand::Constant(self.number_constant(boolean, 0)));
        self.assign(Place::from(found), start, node);
        let (read, equal) = (self.temporary(common, node), self.temporary(boolean, node));
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, indices| {
            let at = Operand::Copy(source.clone().project(Projection::Index(indices.to_vec())));
            let converted = if common == element {
                Rvalue::Use(at)
            } else {
                Rvalue::Convert(at, common)
            };
            builder.assign(Place::from(read), converted, node);
            let compared = Rvalue::Binary(
                BinaryOperator::Equal,
                Operand::Copy(Place::from(read)),
                Operand::Copy(Place::from(wanted)),
            );
            builder.assign(Place::from(equal), compared, node);
            let either = Rvalue::Binary(
                BinaryOperator::BitOr,
                Operand::Copy(Place::from(found)),
                Operand::Copy(Place::from(equal)),
            );
            builder.assign(Place::from(found), either, node);
        });
        let found = Operand::Copy(Place::from(found));
        let result = if operator == Operator::NotIn {
            Rvalue::Unary(UnaryOperator::Not, found)
        } else {
            Rvalue::Use(found)
        };
        self.assign(place, result, node);
    }

    /// The type `value` and an element of type `element` are compared in, by the rules
    /// `array_contains` gives; `list_contains` compares by them too.
    pub(crate) fn compared_as(&self, value: Type<'db>, element: Type<'db>) -> Type<'db> {
        if value == element {
            return element;
        }
        let primitive = |kind: Primitive| Type::new(self.db, TypeKind::Primitive(kind));
        if self.is_complex(value) || self.is_complex(element) {
            primitive(Primitive::Complex(Complex::C128))
        } else if self.is_float(value) || self.is_float(element) {
            primitive(Primitive::Float(Float::F64))
        } else {
            primitive(Primitive::Integer(Integer::I64))
        }
    }
}

//! `x in a` and `x not in a` on an `Array` of numbers or `bool`s (roadmap 1.14.25): whether
//! any element equals `x`, as `NumPy`'s `(a == x).any()` gives it.

use crate::builder::Builder;
use mir::{
    BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind,
    UnaryOperator,
};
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
        let (common, wanted, possible) = self.sought(value, self.ty(value), element, node);
        let boolean = self.boolean_type();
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
        self.only_if_possible(found, possible, node);
        let found = Operand::Copy(Place::from(found));
        let result = if operator == Operator::NotIn {
            Rvalue::Unary(UnaryOperator::Not, found)
        } else {
            Rvalue::Use(found)
        };
        self.assign(place, result, node);
    }

    /// The value `value`, of type `sought`, made ready to compare with elements of type
    /// `element`: the type they compare in, a temporary holding the value in it, and, for a
    /// pair whose values `i64` cannot all hold, a `bool` that is false when the value cannot
    /// equal any element. A pair with a `u64` compares in the element's type, or in `u64` for
    /// a `u64` or `bool` element, and a value outside that type is not found: `-1` is in no `u64` array
    /// and 2**64 - 1 in no `i64` list (roadmap 1.9.435). Every other pair compares in the type
    /// `compared_as` gives. The conversion happens only when the value fits, so it cannot
    /// panic.
    pub(crate) fn sought(
        &mut self,
        value: NodeId,
        sought: Type<'db>,
        element: Type<'db>,
        node: NodeId,
    ) -> (Type<'db>, Local, Option<Local>) {
        let unsigned = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U64)),
        );
        let whole = |ty: Type<'db>| {
            matches!(
                ty.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(_) | Primitive::Bool)
            )
        };
        if sought == element || !whole(sought) || !whole(element) {
            return self.compared_in(value, sought, element, node);
        }
        let limit = match (sought == unsigned, element.kind(self.db)) {
            (false, _) if element == unsigned => {
                let signed = matches!(
                    sought.kind(self.db),
                    TypeKind::Primitive(Primitive::Integer(integer)) if integer.is_signed()
                );
                signed.then_some((BinaryOperator::GreaterEqual, 0))
            }
            (true, TypeKind::Primitive(Primitive::Integer(integer))) => {
                let (_, maximum) = range(*integer);
                Some((BinaryOperator::LessEqual, maximum))
            }
            (true, TypeKind::Primitive(Primitive::Bool)) => Some((BinaryOperator::LessEqual, 1)),
            _ => return self.compared_in(value, sought, element, node),
        };
        // A `bool` element is read as a `u64`, 0 or 1, as `NumPy` and Python compare it.
        let common = if self.is_integer(element) && element != unsigned {
            element
        } else {
            unsigned
        };
        let own = self.operand_as(value, sought);
        let own = self.held(sought, own, node);
        let wanted = self.held(
            common,
            Operand::Constant(self.number_constant(common, 0)),
            node,
        );
        let Some((operator, bound)) = limit else {
            let converted = Rvalue::Convert(Operand::Copy(Place::from(own)), common);
            self.assign(Place::from(wanted), converted, node);
            return (common, wanted, None);
        };
        let possible = self.temporary(self.boolean_type(), node);
        let bound = Operand::Constant(Constant::integer(sought, bound));
        let test = Rvalue::Binary(operator, Operand::Copy(Place::from(own)), bound);
        self.assign(Place::from(possible), test, node);
        let (convert, join) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(possible)), (convert, join), node);
        self.start(convert);
        let converted = Rvalue::Convert(Operand::Copy(Place::from(own)), common);
        self.assign(Place::from(wanted), converted, node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
        (common, wanted, Some(possible))
    }

    /// `value`, of type `sought`, held in the type `compared_as` gives with `element`.
    fn compared_in(
        &mut self,
        value: NodeId,
        sought: Type<'db>,
        element: Type<'db>,
        node: NodeId,
    ) -> (Type<'db>, Local, Option<Local>) {
        let common = self.compared_as(sought, element);
        let wanted = self.operand_as(value, common);
        (common, self.held(common, wanted, node), None)
    }

    /// Clears `found` unless `possible`, the test `sought` made, held.
    pub(crate) fn only_if_possible(&mut self, found: Local, possible: Option<Local>, node: NodeId) {
        let Some(possible) = possible else {
            return;
        };
        let both = Rvalue::Binary(
            BinaryOperator::BitAnd,
            Operand::Copy(Place::from(found)),
            Operand::Copy(Place::from(possible)),
        );
        self.assign(Place::from(found), both, node);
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

/// The smallest and largest values of the integer type `integer`.
fn range(integer: Integer) -> (i128, i128) {
    let bits = integer.bits();
    if integer.is_signed() {
        (-(1_i128 << (bits - 1)), (1_i128 << (bits - 1)) - 1)
    } else {
        (0, (1_i128 << bits) - 1)
    }
}

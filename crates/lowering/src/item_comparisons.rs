//! The comparison of one item of a tuple or a list with another, for the walks of the
//! `sequence_comparisons` module (roadmap 1.7.47): two texts, two numbers, two structs with an
//! `__eq__`, or two values of one other type, each read where it is.

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Constant, ConstantValue, Operand, Place, Projection,
    Rvalue, TerminatorKind, UnaryOperator,
};
use syntax::NodeId;
use types::{Declaration, Integer, Item, Mode, Primitive, Type, TypeDb, TypeKind};

/// A value to compare: the place that holds it, and its type.
#[derive(Clone)]
pub(crate) struct Compared<'db> {
    /// The place, which is only read.
    pub(crate) place: Place,
    /// The type of the value there, as it is stored: a quantity is its number.
    pub(crate) ty: Type<'db>,
    /// The same type as the checker found it, units included.
    pub(crate) written: Type<'db>,
}

impl<'db> Compared<'db> {
    /// The value of type `ty` at `place`, which holds no quantity, or whose units are those of the
    /// other side.
    pub(crate) fn plain(place: Place, ty: Type<'db>) -> Self {
        Self {
            place,
            ty,
            written: ty,
        }
    }

    /// The part of the value one `step` in, which is stored as the type `ty`.
    pub(crate) fn part(&self, db: &'db dyn TypeDb, step: Projection, ty: Type<'db>) -> Self {
        let written = match (&step, self.written.kind(db)) {
            (Projection::Field(position), TypeKind::Tuple(items)) => {
                items.get(*position as usize).copied()
            }
            (Projection::Index(_), &TypeKind::List(item))
            | (Projection::Value, &TypeKind::Optional(item)) => Some(item),
            _ => None,
        };
        Self {
            place: self.place.clone().project(step),
            ty,
            written: written.unwrap_or(ty),
        }
    }
}

impl<'db> Builder<'db> {
    /// The expression `node` as a side of a comparison, its value at `place`.
    pub(crate) fn compared_side(&self, place: Place, node: NodeId) -> Compared<'db> {
        Compared {
            place,
            ty: self.ty(node),
            written: self.written_type(node),
        }
    }

    /// `left operator right` on two texts, or two paths, whose texts are compared.
    pub(crate) fn texts_ordered(
        &mut self,
        found: &Place,
        operator: BinaryOperator,
        left: &Compared<'db>,
        right: &Compared<'db>,
        node: NodeId,
    ) {
        let order = self.text_order(left, right, node);
        self.order_is(found, operator, order, node);
    }

    /// The order of two texts, or two paths, whose texts are compared: an `i64` below zero, zero
    /// or above it when `left` is before, equal to or after `right`.
    pub(crate) fn text_order(
        &mut self,
        left: &Compared<'db>,
        right: &Compared<'db>,
        node: NodeId,
    ) -> Place {
        let order = Place::from(self.temporary(self.int_type(), node));
        let arguments = [left, right]
            .map(|side| Argument::Borrow(self.text_place(side.place.clone(), side.ty)))
            .to_vec();
        self.text_call(order.clone(), Builtin::CompareStr, arguments, node);
        order
    }

    /// Whether `operator` holds for two texts of the order `order`, into `found`.
    pub(crate) fn order_is(
        &mut self,
        found: &Place,
        operator: BinaryOperator,
        order: Place,
        node: NodeId,
    ) {
        let test = Rvalue::Binary(
            operator,
            Operand::Copy(order),
            Operand::Constant(self.number_constant(self.int_type(), 0)),
        );
        self.assign(found.clone(), test, node);
    }

    /// `left operator right` on two numbers, or on two values of one type, which are read as the
    /// type `common`.
    pub(crate) fn numbers_compared(
        &mut self,
        found: &Place,
        (operator, common): (BinaryOperator, Type<'db>),
        left: &Compared<'db>,
        right: &Compared<'db>,
        node: NodeId,
    ) {
        let a = self.convert(Operand::Copy(left.place.clone()), left.ty, common, node);
        let b = self.convert(Operand::Copy(right.place.clone()), right.ty, common, node);
        self.assign(found.clone(), Rvalue::Binary(operator, a, b), node);
    }

    /// Whether two numbers or `bool`s are equal by value, into `found`, as `in` compares them: in
    /// `f64` when one is a float, in `u64` when one is a `u64`, once the other is known not to be
    /// negative, and in `i64` for two other whole numbers.
    pub(crate) fn numbers_equal(
        &mut self,
        found: &Place,
        left: &Compared<'db>,
        right: &Compared<'db>,
        node: NodeId,
    ) {
        let unsigned = TypeKind::Primitive(Primitive::Integer(Integer::U64));
        let unsigned = Type::new(self.db, unsigned);
        let whole = !self.is_float(left.ty)
            && !self.is_float(right.ty)
            && !self.is_complex(left.ty)
            && !self.is_complex(right.ty);
        let common = if whole && (left.ty == unsigned || right.ty == unsigned) {
            unsigned
        } else {
            self.compared_as(left.ty, right.ty)
        };
        let signed = |side: &&Compared<'db>| {
            matches!(
                side.ty.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(integer)) if integer.is_signed()
            )
        };
        let signed = [left, right].into_iter().find(signed);
        let join = self.new_block();
        if let Some(side) = signed
            && common == unsigned
        {
            let zero = Operand::Constant(self.number_constant(side.ty, 0));
            let value = Operand::Copy(side.place.clone());
            let test = Rvalue::Binary(BinaryOperator::GreaterEqual, value, zero);
            self.assign(found.clone(), test, node);
            let compare = self.new_block();
            self.branch(Operand::Copy(found.clone()), (compare, join), node);
            self.start(compare);
        }
        self.numbers_compared(found, (BinaryOperator::Equal, common), left, right, node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
    }

    /// Writes the answer `found` into `place`, turned round when `negated`.
    pub(crate) fn answer(&mut self, place: Place, found: Place, negated: bool, node: NodeId) {
        let found = Operand::Copy(found);
        let rvalue = if negated {
            Rvalue::Unary(UnaryOperator::Not, found)
        } else {
            Rvalue::Use(found)
        };
        self.assign(place, rvalue, node);
    }

    /// Writes the constant `answer` into `found`.
    pub(crate) fn decide(&mut self, found: &Place, answer: bool, node: NodeId) {
        let answer = Operand::Constant(Constant {
            ty: self.boolean_type(),
            value: ConstantValue::Bool(answer),
        });
        self.assign(found.clone(), Rvalue::Use(answer), node);
    }

    /// The method that `==` between two values of the struct type `ty` calls where they are items
    /// of a tuple or a list: the `__eq__` its class defines for two of its own values, borrowed,
    /// that gives a `bool` and raises nothing. `None` when it defines none, or `ty` is no struct.
    pub(crate) fn equality(&self, ty: Type<'db>) -> Option<Item<'db>> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return None;
        };
        self.declared_methods(nominal, "__eq__").find(|&method| {
            let Declaration::Function(signature) = &self.db.declaration(method).declaration else {
                return false;
            };
            let [receiver, other] = signature.parameters.as_slice() else {
                return false;
            };
            signature.type_parameters.is_empty()
                && receiver.mode == Mode::Borrow
                && other.mode == Mode::Borrow
                && signature.returns == self.boolean_type()
                && self.instantiated(other.ty, ty, (method, signature)) == ty
        })
    }

    /// Whether comparing a value of type `ty` may call an [`__eq__`](Self::equality): it is a
    /// struct that has one, or a tuple, a list or a `T | None` that holds such a struct.
    pub(crate) fn holds_equality(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Struct(_) => self.equality(ty).is_some(),
            &TypeKind::List(item) | &TypeKind::Optional(item) => self.holds_equality(item),
            TypeKind::Tuple(items) => items.iter().any(|&item| self.holds_equality(item)),
            _ => false,
        }
    }

    /// Whether two structs of one type are equal, into the `bool` `found`: what the
    /// [`__eq__`](Self::equality) of the left one gives.
    pub(crate) fn structs_equal(
        &mut self,
        found: &Place,
        left: &Compared<'db>,
        right: &Compared<'db>,
        node: NodeId,
    ) {
        let Some(item) = self.equality(left.ty) else {
            return;
        };
        let type_arguments = self.class_type_arguments(left.ty);
        let given = Place::from(self.temporary(self.boolean_type(), node));
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Function {
                item,
                type_arguments,
            },
            arguments: [left, right]
                .map(|side| Argument::Borrow(side.place.clone()))
                .to_vec(),
            destination: given.clone(),
            target: next,
            error: None,
        });
        self.assign(found.clone(), Rvalue::Use(Operand::Copy(given)), node);
    }
}

//! `a == b` and `a != b` where either side may be `None`: a `T | None`, or the `None` literal
//! (card 103, roadmap 1.9.151). They mean what Python's do: two values are equal when both are
//! present and their values are equal, or when both are `None`. A missing value is never equal
//! to a present one, and no value is read from a side that holds none.
//!
//! The result starts as whether both sides are present or both missing; only when both are
//! present do the values decide it, in a block of its own, so a `str | None` that is `None`
//! never has its text read.

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Constant, ConstantValue, Operand, Place, Projection, Rvalue,
    TerminatorKind, UnaryOperator,
};
use syntax::{NodeId, Operator};
use types::{Type, TypeKind};

/// One side of the comparison: where its value is, and its type.
struct Side<'db> {
    /// The place that holds the side, a `T | None`, a `T` or `None`.
    place: Place,
    /// The side's type.
    ty: Type<'db>,
}

impl<'db> Builder<'db> {
    /// Whether `ty` is a `T | None` or `None`, which makes `==` on it the comparison of this
    /// module.
    pub(crate) fn may_be_none(&self, ty: Type<'db>) -> bool {
        self.optional_value(ty).is_some() || matches!(ty.kind(self.db), TypeKind::None)
    }

    /// `left == right` or `left != right` into `place`, where either side may be `None`.
    /// `previous` is the left side already computed by the link before it in a chain such as
    /// `a == b == c`. Returns the right side, for the next link.
    pub(crate) fn optional_equality(
        &mut self,
        place: Place,
        operator: Operator,
        (left, right): (NodeId, NodeId),
        previous: Option<Operand<'db>>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let (left_type, right_type) = (self.ty(left), self.ty(right));
        let left_place = match previous {
            Some(Operand::Copy(place) | Operand::Move(place)) => place,
            Some(operand) => {
                let temporary = self.temporary(left_type, node);
                self.assign(Place::from(temporary), Rvalue::Use(operand), node);
                Place::from(temporary)
            }
            None => self.borrow(left),
        };
        let right_place = self.borrow(right);
        let returned = Some(Operand::Copy(right_place.clone()));
        let left = Side {
            place: left_place,
            ty: left_type,
        };
        let right = Side {
            place: right_place,
            ty: right_type,
        };
        let left_present = self.holds_value(&left.place, left.ty, node);
        let right_present = self.holds_value(&right.place, right.ty, node);
        let boolean = self.boolean_type();
        let equal = Place::from(self.temporary(boolean, node));
        // Both present or both missing; the values decide only when both are present.
        self.assign(
            equal.clone(),
            Rvalue::Binary(
                BinaryOperator::Equal,
                left_present.clone(),
                right_present.clone(),
            ),
            node,
        );
        let is_none = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::None);
        if !is_none(left.ty) && !is_none(right.ty) {
            let both = Place::from(self.temporary(boolean, node));
            self.assign(
                both.clone(),
                Rvalue::Binary(BinaryOperator::BitAnd, left_present, right_present),
                node,
            );
            let compare = self.new_block();
            let join = self.new_block();
            self.terminate(
                TerminatorKind::Branch {
                    condition: Operand::Copy(both),
                    then: compare,
                    otherwise: join,
                },
                node,
            );
            self.start(compare);
            self.values_equal(equal.clone(), &left, &right, node)?;
            self.terminate(TerminatorKind::Goto(join), node);
            self.start(join);
        }
        let result = Operand::Copy(equal);
        let rvalue = if operator == Operator::NotEqual {
            Rvalue::Unary(UnaryOperator::Not, result)
        } else {
            Rvalue::Use(result)
        };
        self.assign(place, rvalue, node);
        returned
    }

    /// Whether `place`, of type `ty`, holds a value, as a `bool` operand: read from a `T | None`
    /// or from a union with a `None` member, `False` for `None` and `True` for any other type.
    pub(crate) fn holds_value(
        &mut self,
        place: &Place,
        ty: Type<'db>,
        node: NodeId,
    ) -> Operand<'db> {
        if let Some(present) = self.union_present(place, ty, node) {
            return present;
        }
        if self.optional_value(ty).is_some() {
            let present = self.temporary(self.boolean_type(), node);
            self.assign(Place::from(present), Rvalue::IsPresent(place.clone()), node);
            return Operand::Copy(Place::from(present));
        }
        Operand::Constant(Constant {
            ty: self.boolean_type(),
            value: ConstantValue::Bool(!matches!(ty.kind(self.db), TypeKind::None)),
        })
    }

    /// `place = left == right` on the values both sides hold, which are present: texts by the
    /// runtime's comparison, copy types by `==` on their common type. Returns `None`, with the
    /// error reported, for values this slice does not compare.
    fn values_equal(
        &mut self,
        place: Place,
        left: &Side<'db>,
        right: &Side<'db>,
        node: NodeId,
    ) -> Option<()> {
        let value = |builder: &Self, side: &Side<'db>| match builder.optional_value(side.ty) {
            Some(ty) => (side.place.clone().project(Projection::Value), ty),
            None => (side.place.clone(), side.ty),
        };
        let (left_place, left_type) = value(self, left);
        let (right_place, right_type) = value(self, right);
        let text = |builder: &Self, ty: Type<'db>| matches!(ty.kind(builder.db), TypeKind::Str);
        if text(self, left_type) && text(self, right_type) {
            let int = self.int_type();
            let order = self.temporary(int, node);
            let arguments = vec![Argument::Borrow(left_place), Argument::Borrow(right_place)];
            self.text_call(Place::from(order), Builtin::CompareStr, arguments, node);
            let zero = Operand::Constant(self.number_constant(int, 0));
            let order = Operand::Copy(Place::from(order));
            self.assign(
                place,
                Rvalue::Binary(BinaryOperator::Equal, order, zero),
                node,
            );
            return Some(());
        }
        // As for values that are not optional, numbers, `bool`s, enums and `str`s are compared
        // so far, and a tuple or a `Copy` struct is not, though it is copied (roadmap 1.9.224).
        let compared = |builder: &Self, ty: Type<'db>| {
            builder.is_copy(ty)
                && !matches!(
                    ty.kind(builder.db),
                    TypeKind::Tuple(_) | TypeKind::Struct(_)
                )
        };
        if !compared(self, left_type) || !compared(self, right_type) {
            let shown = if compared(self, left_type) {
                right.ty
            } else {
                left.ty
            };
            self.unsupported(
                node,
                &format!("`==` on values of type `{}`", shown.display(self.db)),
            );
            return None;
        }
        let common = self.common(left_type, right_type);
        let left = self.convert(Operand::Copy(left_place), left_type, common, node);
        let right = self.convert(Operand::Copy(right_place), right_type, common, node);
        self.assign(
            place,
            Rvalue::Binary(BinaryOperator::Equal, left, right),
            node,
        );
        Some(())
    }
}

//! `a == b` and `a != b` where either side may be `None`: a `T | None`, or the `None` literal
//! (card 103, roadmap 1.9.151). They mean what Python's do: two values are equal when both are
//! present and their values are equal, or when both are `None`. A missing value is never equal
//! to a present one, and no value is read from a side that holds none.
//!
//! The result starts as whether both sides are present or both missing; only when both are
//! present do the values decide it, in a block of its own, so a `str | None` that is `None`
//! never has its text read.

use crate::builder::Builder;
use crate::item_comparisons::Compared;
use mir::{
    BinaryOperator, Constant, ConstantValue, Operand, Place, Projection, Rvalue, TerminatorKind,
};
use syntax::{NodeId, Operator};
use types::{Type, TypeKind};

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
        let left = Compared {
            place: self.previous_place(previous, left, node),
            ty: self.ty(left),
        };
        let right = Compared {
            place: self.borrow(right),
            ty: self.ty(right),
        };
        if let Some(unbuilt) = self.unbuilt_item(left.ty, right.ty) {
            let shown = unbuilt.display(self.db);
            self.unsupported(node, &format!("`==` on values of type `{shown}`"));
            return None;
        }
        let equal = Place::from(self.temporary(self.boolean_type(), node));
        self.present_and_equal(&equal, &left, &right, node);
        self.answer(place, equal, operator == Operator::NotEqual, node);
        Some(Operand::Copy(right.place))
    }

    /// Whether `left` and `right`, either of which may be `None`, are equal, into the `bool`
    /// `equal`: both missing, or both present with equal values.
    pub(crate) fn present_and_equal(
        &mut self,
        equal: &Place,
        left: &Compared<'db>,
        right: &Compared<'db>,
        node: NodeId,
    ) {
        let left_present = self.holds_value(&left.place, left.ty, node);
        let right_present = self.holds_value(&right.place, right.ty, node);
        let boolean = self.boolean_type();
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
            self.items_equal(
                equal,
                &self.value_inside(left),
                &self.value_inside(right),
                node,
            );
            self.terminate(TerminatorKind::Goto(join), node);
            self.start(join);
        }
    }

    /// The value inside `side`, a `T | None` that holds one, or `side` itself.
    fn value_inside(&self, side: &Compared<'db>) -> Compared<'db> {
        match self.optional_value(side.ty) {
            Some(ty) => side.part(Projection::Value, ty),
            None => side.clone(),
        }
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
}

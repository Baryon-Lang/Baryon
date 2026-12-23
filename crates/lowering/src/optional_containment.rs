//! `x in c` and `x not in c` where `x` may be `None` and `c` holds no `None` (card 111, roadmap
//! 1.9.152): as in Python, a missing `x` is in no such container, so `in` gives `False` and
//! `not in` gives `True`. A present `x` is looked for as its value, by the container's own
//! search. A tuple with an item that may be `None` is the `sequence_comparisons` module's. A
//! container that may itself be `None` stays a compile error, as Python raises.

use crate::builder::Builder;
use mir::{Constant, ConstantValue, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, Operator};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `left in right` needs this module: `left` may be `None`, and what `right` holds
    /// cannot be `None`, so the container's search never compares a missing value.
    pub(crate) fn is_optional_containment(&self, left: NodeId, right: NodeId) -> bool {
        let left_type = self.ty(left);
        let holds = match self.ty(right).kind(self.db) {
            TypeKind::Dict { key, .. } => Some(*key),
            TypeKind::List(element) | TypeKind::Array { element, .. } => Some(*element),
            TypeKind::Tuple(items) => items.iter().copied().find(|&item| self.may_hold_none(item)),
            _ => None,
        };
        self.may_be_none(left_type) && !holds.is_some_and(|held| self.may_hold_none(held))
    }

    /// `left in right` or `left not in right` into `place`, where `left` may be `None`: the
    /// answer for a missing value, or the container's search for the value inside.
    pub(crate) fn optional_containment(
        &mut self,
        place: Place,
        operator: Operator,
        (left, right): (NodeId, NodeId),
        node: NodeId,
    ) {
        let missing_answer = Operand::Constant(Constant {
            ty: self.boolean_type(),
            value: ConstantValue::Bool(operator == Operator::NotIn),
        });
        let left_type = self.ty(left);
        let Some(value_type) = self.optional_value(left_type) else {
            // The `None` literal, or a value of type `None`: in no such container, though both
            // are still computed, for what their calls do.
            self.borrow(left);
            self.borrow(right);
            return self.assign(place, Rvalue::Use(missing_answer), node);
        };
        let optional = self.borrow(left);
        let present = Place::from(self.temporary(self.boolean_type(), node));
        self.assign(present.clone(), Rvalue::IsPresent(optional.clone()), node);
        let (search, missing, join) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Branch {
                condition: Operand::Copy(present),
                then: search,
                otherwise: missing,
            },
            node,
        );
        self.start(search);
        self.with_value_of(
            left,
            optional.project(Projection::Value),
            value_type,
            |builder| {
                builder.comparison(place.clone(), operator, left, right, None, node);
            },
        );
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(missing);
        self.assign(place, Rvalue::Use(missing_answer), node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
    }

    /// Whether a value of type `ty` may be `None`: a `T | None`, or a union with a `None` member
    /// such as `Cat | Dog | None`.
    fn may_hold_none(&self, ty: Type<'db>) -> bool {
        self.may_be_none(ty)
            || self.union_members(ty).is_some_and(|members| {
                members
                    .iter()
                    .any(|member| matches!(member.kind(self.db), TypeKind::None))
            })
    }

    /// Runs `lower` with every read of `node` taken as `place`, of type `ty`: the value inside
    /// a `T | None` that was checked present.
    fn with_value_of(
        &mut self,
        node: NodeId,
        place: Place,
        ty: Type<'db>,
        lower: impl FnOnce(&mut Self),
    ) {
        let (retyped, substituted) = (self.retyped, self.substituted.clone());
        self.retyped = Some((node, ty));
        self.substituted = Some((node, place));
        lower(self);
        self.retyped = retyped;
        self.substituted = substituted;
    }
}

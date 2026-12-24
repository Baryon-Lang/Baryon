//! `sum`, `any` and `all` of a tuple of one type (language reference, "Lists", roadmap 1.7.149).
//!
//! The length of a tuple is known here, so its items are added or joined one after the other, with
//! no list and no loop: `sum((x, y, z))` costs what the additions cost.

use crate::builder::Builder;
use mir::{BinaryOperator, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// The places of the items of `values`, borrowed, and their type, when it is a tuple; `None`
    /// otherwise. The checker lets no tuple through whose items differ in type.
    fn tuple_items(&mut self, values: NodeId) -> Option<(Vec<Place>, Type<'db>)> {
        let TypeKind::Tuple(items) = self.ty(values).kind(self.db) else {
            return None;
        };
        let element = *items.first()?;
        let tuple = self.borrow(values);
        let places = (0..)
            .zip(items)
            .map(|(position, _)| tuple.clone().project(Projection::Field(position)))
            .collect();
        Some((places, element))
    }

    /// `sum(values)` or `sum(values, start)`, the call `node`, into `place` when `values` is a
    /// tuple; `false` when it is not. The digits are those of the sum of a list.
    pub(crate) fn tuple_sum(
        &mut self,
        place: &Place,
        (values, start): (NodeId, Option<NodeId>),
        node: NodeId,
    ) -> bool {
        let Some((items, element)) = self.tuple_items(values) else {
            return false;
        };
        let result = self.ty(node);
        let term = self.summand(element);
        if self.is_complex(result) {
            let sum = self.complex_sum(result, start, node);
            for item in items {
                let value = self.as_summand(item, element, node);
                self.add_to_complex_sum(sum, (value, term), node);
            }
            self.finish_complex_sum(place, sum, node);
            return true;
        }
        let total = self.temporary(result, node);
        let initial = match start {
            Some(start) => self.operand_as(start, result),
            None => Operand::Constant(self.number_constant(result, 0)),
        };
        self.assign(Place::from(total), Rvalue::Use(initial), node);
        let float = self.is_float(element) || self.is_float_parameter(element);
        // CPython adds the first float to an integer start before its compensated sum.
        let plain = if float {
            usize::from(start.is_none_or(|start| self.is_integer(self.ty(start))))
        } else {
            items.len()
        };
        let compensation = self.temporary(result, node);
        let zero = Operand::Constant(self.number_constant(result, 0));
        self.assign(Place::from(compensation), Rvalue::Use(zero), node);
        for (position, item) in items.into_iter().enumerate() {
            let value = self.as_summand(item, element, node);
            let value = self.convert(value, term, result, node);
            if position < plain {
                let total = Place::from(total);
                let operands = (Operand::Copy(total.clone()), value);
                self.arithmetic(total, BinaryOperator::Add, operands, result, node);
            } else {
                self.neumaier_step((total, compensation), value, result, node);
            }
        }
        if float {
            self.add_compensation((total, compensation), result, node);
        }
        let total = Operand::Copy(Place::from(total));
        self.assign(place.clone(), Rvalue::Use(total), node);
        true
    }

    /// `all(values)` when `all`, else `any(values)`, the call `node`, into `place` when `values` is
    /// a tuple; `false` when it is not. Its items have their values already, so joining all of
    /// them with `&` or `|` needs no branch.
    pub(crate) fn tuple_truth(
        &mut self,
        place: &Place,
        all: bool,
        values: NodeId,
        node: NodeId,
    ) -> bool {
        let Some((items, _)) = self.tuple_items(values) else {
            return false;
        };
        let operator = if all {
            BinaryOperator::BitAnd
        } else {
            BinaryOperator::BitOr
        };
        let answer = Place::from(self.truth_flag(all, node));
        for item in items {
            let joined =
                Rvalue::Binary(operator, Operand::Copy(answer.clone()), Operand::Copy(item));
            self.assign(answer.clone(), joined, node);
        }
        self.assign(place.clone(), Rvalue::Use(Operand::Copy(answer)), node);
        true
    }
}

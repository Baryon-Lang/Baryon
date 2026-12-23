//! `min` and `max` of a list by an order other than one pass over its numbers: with `key=`, or
//! of elements that are `str`s or tuples; and with `default=` (language reference, "Lists",
//! roadmap 1.7.57).
//!
//! The keys are found as a sort finds them (the `sort_keys` module). The library then keeps the
//! positions whose key is the smallest or largest, one item of a tuple after the other, and the
//! element at the first position left is the result, as Python gives the first of equal ones. A
//! NaN key counts as both smallest and largest, as `min` and `max` of numbers and
//! `numpy.argmin` take it.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether the call `node` of `min` or `max` of the one sequence `values` is lowered here,
    /// not by a pass over numbers.
    pub(crate) fn chooses_by_order(&self, values: NodeId, node: NodeId) -> bool {
        self.keyword_of(node, "key").is_some()
            || self.keyword_of(node, "default").is_some()
            || self.lists_texts_or_tuples(values)
    }

    /// Whether `values` is a list of `str`s or of tuples.
    fn lists_texts_or_tuples(&self, values: NodeId) -> bool {
        match self.ty(values).kind(self.db) {
            TypeKind::List(element) => {
                matches!(element.kind(self.db), TypeKind::Str | TypeKind::Tuple(_))
            }
            _ => false,
        }
    }

    /// `min(values)` when `smallest`, else `max(values)`, the call `node`, into `place`, with
    /// `key=` and `default=`. An empty sequence gives the default, and panics without one.
    pub(crate) fn chosen_extreme(
        &mut self,
        place: &Place,
        smallest: bool,
        values: NodeId,
        node: NodeId,
    ) {
        let ty = self.ty(values);
        let element = match ty.kind(self.db) {
            TypeKind::List(element) => *element,
            _ => self.element(ty),
        };
        let Some(default) = self.keyword_of(node, "default") else {
            return self.extreme_element(place, (smallest, element), values, node);
        };
        let source = self.borrow(values);
        let length = self.length(&source, ty, 0, node);
        let some = self.temporary(self.boolean_type(), node);
        let none = Operand::Constant(Constant::integer(self.int_type(), 0));
        let test = Rvalue::Binary(BinaryOperator::Greater, length, none);
        self.assign(Place::from(some), test, node);
        let (choose, empty, join) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(some)), (choose, empty), node);
        self.start(choose);
        self.extreme_element(place, (smallest, element), values, node);
        self.jump(&mut Some(join), node);
        self.start(empty);
        let result = self.ty(node);
        if matches!(element.kind(self.db), TypeKind::Str)
            && matches!(self.ty(default).kind(self.db), TypeKind::Str)
        {
            // The default is only read, so the result is a copy of it, as of an element.
            let text = self.borrow(default);
            let copied = self.element_copy(text, element, node);
            let rvalue = self.coerce(copied, element, result);
            self.assign(place.clone(), rvalue, node);
        } else {
            let value = self.operand_as(default, result);
            self.assign(place.clone(), Rvalue::Use(value), node);
        }
        self.jump(&mut Some(join), node);
        self.start(join);
    }

    /// The smallest or largest element of `values`, which is not empty or panics, into `place`,
    /// converted to its type: the call's, `element` or `element | None`.
    fn extreme_element(
        &mut self,
        place: &Place,
        (smallest, element): (bool, Type<'db>),
        values: NodeId,
        node: NodeId,
    ) {
        let result = self.ty(node);
        let key = self.keyword_of(node, "key");
        if key.is_none() && !self.lists_texts_or_tuples(values) {
            let best = Place::from(self.temporary(element, node));
            self.array_extreme(best.clone(), smallest, values, node);
            let rvalue = self.coerce(Operand::Copy(best), element, result);
            return self.assign(place.clone(), rvalue, node);
        }
        let ty = self.ty(values);
        if !self.copyable_elements(ty, if smallest { "min" } else { "max" }, node) {
            return;
        }
        let source = self.borrow(values);
        let length = self.length(&source, ty, 0, node);
        self.not_empty(&[length], true, node);
        let Some(position) = self.key_extreme((&source, ty), key, smallest, node) else {
            return;
        };
        let from = source.project(Projection::Index(vec![position]));
        let chosen = self.element_copy(from, element, node);
        let rvalue = self.coerce(chosen, element, result);
        self.assign(place.clone(), rvalue, node);
    }

    /// The position of the first element of the list at `list`, of type `ty`, with the smallest
    /// or largest key; the element is its own key without `key`. `None` after a report.
    fn key_extreme(
        &mut self,
        (list, ty): (&Place, Type<'db>),
        key: Option<NodeId>,
        smallest: bool,
        node: NodeId,
    ) -> Option<Local> {
        let boolean = self.boolean_type();
        let flag = Operand::Constant(Constant {
            ty: boolean,
            value: ConstantValue::Bool(smallest),
        });
        let smallest = self.held(boolean, flag, node);
        let (columns, mut places) = self.key_columns((list, ty), key, node)?;
        let positions = self.positions_type();
        for keys in &columns {
            let (function, type_arguments) = match keys.ty.kind(self.db) {
                TypeKind::Str => ("keep_texts", Vec::new()),
                TypeKind::Primitive(Primitive::Bool) => ("keep_flags", Vec::new()),
                _ => ("keep_numbers", vec![keys.ty]),
            };
            let arguments = vec![
                keys.list.clone(),
                Place::from(places),
                Place::from(smallest),
            ];
            places = self.frame_call(function, type_arguments, arguments, positions, node)?;
            self.drop_later(places);
        }
        let first = self.zero_index(node);
        let first = Place::from(places).project(Projection::Index(vec![first]));
        Some(self.held(self.int_type(), Operand::Copy(first), node))
    }
}

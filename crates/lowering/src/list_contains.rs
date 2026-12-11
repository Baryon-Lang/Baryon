//! `x in xs` and `x not in xs` on a list (language reference, "Lists"): whether any element
//! equals `x`, stopping at the first that does, as Python does.

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Constant, ConstantValue, Operand, Place, Projection, Rvalue,
    TerminatorKind, UnaryOperator,
};
use syntax::{NodeId, Operator};
use types::TypeKind;

impl Builder<'_> {
    /// `value in xs` or `value not in xs` on a list, into the `bool` at `place`: compares
    /// `value` with each element in order with `==` and stops at the first that is equal, as
    /// Python does. Elements may be numbers, `bool`s, enums or `str`s. Numbers compare in the type
    /// both convert to, by the rules of `array_contains`, so `2 in weights` finds `2.0` and
    /// `2.5 in [1, 2, 3]` finds nothing (roadmap 1.9.423).
    ///
    /// Cost: up to one pass over the elements.
    pub(crate) fn list_contains(
        &mut self,
        place: Place,
        operator: Operator,
        (value, list): (NodeId, NodeId),
        node: NodeId,
    ) {
        let ty = self.ty(list);
        let Some(element) = self.list_element(ty, node) else {
            return;
        };
        let is_text = matches!(element.kind(self.db), TypeKind::Str);
        let comparable = is_text
            || matches!(
                element.kind(self.db),
                TypeKind::Primitive(_) | TypeKind::Enum(_)
            );
        if !comparable {
            let element = element.display(self.db);
            return self.unsupported(node, &format!("`in` on a list of `{element}`"));
        }
        let sought = match *self.ty(value).kind(self.db) {
            TypeKind::Optional(inner) => inner,
            _ => self.ty(value),
        };
        let common = if is_text {
            element
        } else {
            self.compared_as(sought, element)
        };
        let wanted = if is_text {
            Operand::Copy(self.borrow(value))
        } else {
            let wanted = self.temporary(common, value);
            let operand = self.operand_as(value, common);
            self.assign(Place::from(wanted), Rvalue::Use(operand), value);
            Operand::Copy(Place::from(wanted))
        };
        let source = self.borrow(list);
        let int = self.int_type();
        let boolean = self.boolean_type();
        let length = self.length(&source, ty, 0, node);
        let (index, found) = (self.temporary(int, node), self.temporary(boolean, node));
        self.assign(
            Place::from(index),
            constant(Constant::integer(int, 0)),
            node,
        );
        self.assign(
            Place::from(found),
            constant(Constant {
                ty: boolean,
                value: ConstantValue::Bool(false),
            }),
            node,
        );
        let (test, body, step, done) = (
            self.new_block(),
            self.new_block(),
            self.new_block(),
            self.new_block(),
        );
        self.terminate(TerminatorKind::Goto(test), node);
        self.start(test);
        let more = self.temporary(boolean, node);
        let counter = Operand::Copy(Place::from(index));
        let below = Rvalue::Binary(BinaryOperator::Less, counter.clone(), length);
        self.assign(Place::from(more), below, node);
        self.branch(Operand::Copy(Place::from(more)), (body, done), node);
        self.start(body);
        let at = source.project(Projection::Index(vec![index]));
        let Operand::Copy(wanted) = wanted else {
            return;
        };
        if is_text {
            let arguments = vec![Argument::Borrow(at), Argument::Borrow(wanted)];
            self.text_equal(Place::from(found), arguments, node);
        } else {
            let read = if common == element {
                at
            } else {
                let read = self.temporary(common, node);
                let converted = Rvalue::Convert(Operand::Copy(at), common);
                self.assign(Place::from(read), converted, node);
                Place::from(read)
            };
            let equal = Rvalue::Binary(
                BinaryOperator::Equal,
                Operand::Copy(read),
                Operand::Copy(wanted),
            );
            self.assign(Place::from(found), equal, node);
        }
        self.branch(Operand::Copy(Place::from(found)), (done, step), node);
        self.start(step);
        let one = Operand::Constant(Constant::integer(int, 1));
        let next = Rvalue::Binary(BinaryOperator::Add, counter, one);
        self.assign(Place::from(index), next, node);
        self.terminate(TerminatorKind::Goto(test), node);
        self.start(done);
        let found = Operand::Copy(Place::from(found));
        let rvalue = if operator == Operator::NotIn {
            Rvalue::Unary(UnaryOperator::Not, found)
        } else {
            Rvalue::Use(found)
        };
        self.assign(place, rvalue, node);
    }
}

/// The rvalue that is the constant `constant`.
fn constant(constant: Constant<'_>) -> Rvalue<'_> {
    Rvalue::Use(Operand::Constant(constant))
}

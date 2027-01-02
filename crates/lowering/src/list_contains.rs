//! `x in xs` and `x not in xs` on a list (language reference, "Lists"): whether any element
//! equals `x`, stopping at the first that does, as Python does. A list written out in the test,
//! `code in [1, 2, 5]`, is never made: `x` is compared with each item (roadmap 4.2.4.15).

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, BlockId, Constant, ConstantValue, Local, Operand, Place, Projection,
    Rvalue, TerminatorKind, UnaryOperator,
};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// `value in xs` or `value not in xs` on a list, into the `bool` at `place`: compares
    /// `value` with each element in order with `==` and stops at the first that is equal, as
    /// Python does. Elements may be numbers, `bool`s, enums or `str`s. Numbers compare by value,
    /// by the rules of `sought`, so `2 in weights` finds `2.0`, `2.5 in [1, 2, 3]` finds nothing
    /// (roadmap 1.9.423) and `-1` is in no `list[u64]` (1.9.435). A tuple, and a list of tuples,
    /// lists, structs or values that may be `None`, is searched by the `sequence_comparisons`
    /// module.
    ///
    /// Cost: up to one pass over the elements; a list written out in the test is not made.
    pub(crate) fn list_contains(
        &mut self,
        place: Place,
        operator: Operator,
        (value, list): (NodeId, NodeId),
        node: NodeId,
    ) {
        let ty = self.ty(list);
        let element = match *ty.kind(self.db) {
            TypeKind::List(element)
                if !self.is_compared_in_parts(element) && self.shares_unit(value, list) =>
            {
                element
            }
            _ => return self.sequence_contains(place, operator, (value, list), node),
        };
        let is_text = matches!(element.kind(self.db), TypeKind::Str);
        let comparable = is_text
            || self.is_float_parameter(element)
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
        let (common, wanted, possible) = if is_text {
            (element, Operand::Copy(self.borrow(value)), None)
        } else {
            let (common, wanted, possible) = self.sought(value, sought, element, node);
            (common, Operand::Copy(Place::from(wanted)), possible)
        };
        let Operand::Copy(wanted) = wanted else {
            return;
        };
        let found = self.temporary(self.boolean_type(), node);
        let sought = Sought {
            element,
            common,
            wanted,
        };
        let done = match self.written_items(list, element, node) {
            Some(items) => self.among_items(found, items, &sought, node),
            None => self.among_elements(found, list, &sought, node),
        };
        self.start(done);
        self.only_if_possible(found, possible, node);
        let found = Operand::Copy(Place::from(found));
        let rvalue = if operator == Operator::NotIn {
            Rvalue::Unary(UnaryOperator::Not, found)
        } else {
            Rvalue::Use(found)
        };
        self.assign(place, rvalue, node);
    }

    /// Whether an element of type `ty` is compared by the `sequence_comparisons` module, by more
    /// than one number or text.
    fn is_compared_in_parts(&self, ty: Type<'db>) -> bool {
        self.is_sequence(ty)
            || matches!(
                ty.kind(self.db),
                TypeKind::Struct(_) | TypeKind::Optional(_)
            )
    }

    /// The items of `list` as places to compare with, when it is a list written out there whose
    /// items are numbers, `bool`s or enums, or text literals; `None` for any other list. Every
    /// item is computed first, in order, as Python computes a list before it looks in it.
    fn written_items(
        &mut self,
        list: NodeId,
        element: Type<'db>,
        node: NodeId,
    ) -> Option<Vec<Place>> {
        if self.tree.kind(list) != SyntaxKind::List {
            return None;
        }
        let items: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        let is_text = matches!(element.kind(self.db), TypeKind::Str);
        let plain = |&item: &NodeId| match self.tree.kind(item) {
            SyntaxKind::StringLiteral => true,
            SyntaxKind::Starred => false,
            _ => !is_text,
        };
        if items.is_empty() || !items.iter().all(plain) {
            return None;
        }
        let places = items.into_iter().map(|item| {
            if is_text {
                return self.borrow(item);
            }
            let value = self.operand_as(item, element);
            Place::from(self.held(element, value, node))
        });
        Some(places.collect())
    }

    /// Looks for `sought` among the places `items`, one comparison each, into the `bool`
    /// `found`. Returns the block to go on in, not yet started.
    fn among_items(
        &mut self,
        found: Local,
        items: Vec<Place>,
        sought: &Sought<'db>,
        node: NodeId,
    ) -> BlockId {
        let done = self.new_block();
        for item in items {
            let next = self.new_block();
            self.equal_element(found, item, sought, node);
            self.branch(Operand::Copy(Place::from(found)), (done, next), node);
            self.start(next);
        }
        self.terminate(TerminatorKind::Goto(done), node);
        done
    }

    /// Looks for `sought` among the elements of `list` in a loop, into the `bool` `found`.
    /// Returns the block to go on in, not yet started.
    fn among_elements(
        &mut self,
        found: Local,
        list: NodeId,
        sought: &Sought<'db>,
        node: NodeId,
    ) -> BlockId {
        let ty = self.ty(list);
        let source = self.borrow(list);
        let int = self.int_type();
        let boolean = self.boolean_type();
        let length = self.length(&source, ty, 0, node);
        let index = self.temporary(int, node);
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
        self.equal_element(found, at, sought, node);
        self.branch(Operand::Copy(Place::from(found)), (done, step), node);
        self.start(step);
        let one = Operand::Constant(Constant::integer(int, 1));
        let next = Rvalue::Binary(BinaryOperator::Add, counter, one);
        self.assign(Place::from(index), next, node);
        self.terminate(TerminatorKind::Goto(test), node);
        done
    }

    /// Whether the element at `at` equals `sought`, into the `bool` `found`.
    fn equal_element(&mut self, found: Local, at: Place, sought: &Sought<'db>, node: NodeId) {
        if matches!(sought.element.kind(self.db), TypeKind::Str) {
            let arguments = vec![
                Argument::Borrow(at),
                Argument::Borrow(sought.wanted.clone()),
            ];
            return self.text_equal(Place::from(found), arguments, node);
        }
        let read = if sought.common == sought.element {
            at
        } else {
            let read = self.temporary(sought.common, node);
            let converted = Rvalue::Convert(Operand::Copy(at), sought.common);
            self.assign(Place::from(read), converted, node);
            Place::from(read)
        };
        let equal = Rvalue::Binary(
            BinaryOperator::Equal,
            Operand::Copy(read),
            Operand::Copy(sought.wanted.clone()),
        );
        self.assign(Place::from(found), equal, node);
    }
}

/// What is looked for in a list.
struct Sought<'db> {
    /// The type of the list's elements.
    element: Type<'db>,
    /// The type the value and an element are compared in.
    common: Type<'db>,
    /// The value, in that type.
    wanted: Place,
}

/// The rvalue that is the constant `constant`.
fn constant(constant: Constant<'_>) -> Rvalue<'_> {
    Rvalue::Use(Operand::Constant(constant))
}

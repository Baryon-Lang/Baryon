//! Joining and repeating a list or a text (language reference, "Lists" and "Text", roadmap
//! 1.7.51): `xs + ys`, `xs * n`, `"-" * 40`, the same in place, and `xs.extend(ys)`.
//!
//! As `+` on text does, a join reads both sides and leaves them as they are, so the new list
//! holds a copy of each element. A list no variable holds, such as `[a, b]` or a call's result,
//! gives its elements up instead, so elements that cannot be copied can be joined from one.

use crate::builder::Builder;
use mir::{
    Argument, Builtin, Callee, Constant, ConstantValue, Operand, Place, Projection, Rvalue,
    TerminatorKind,
};
use syntax::{NodeId, Operator, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `operator` with a result of type `ty` joins or repeats a list, or repeats a text.
    pub(crate) fn is_joining(&self, operator: Operator, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::List(_) => matches!(operator, Operator::Add | Operator::Multiply),
            TypeKind::Str => operator == Operator::Multiply,
            _ => false,
        }
    }

    /// `left operator right` of type `ty`, which [`is_joining`](Self::is_joining), into `place`.
    ///
    /// Cost: one pass over the elements or the text of the result.
    pub(crate) fn joining(
        &mut self,
        place: Place,
        operator: Operator,
        (left, right): (NodeId, NodeId),
        ty: Type<'db>,
        node: NodeId,
    ) {
        if operator == Operator::Multiply {
            let first = self.ty(left) == ty;
            // The sides are computed left to right.
            let (source, count) = if first {
                let source = self.borrow(left);
                (source, self.repeats(right))
            } else {
                let count = self.repeats(left);
                (self.borrow(right), count)
            };
            return self.repeated(place, &source, count, ty, node);
        }
        let result = Place::from(self.temporary(ty, node));
        // A list that nothing holds becomes the result, so `a + b + c` copies each once.
        if self.is_held(left) {
            let source = self.borrow(left);
            let other = self.borrow(right);
            self.assign(result.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
            // One report is enough for two sides whose elements cannot be copied.
            if !self.extend_from(&result, (source, left), ty, node) {
                return;
            }
            self.extend_from(&result, (other, right), ty, node);
        } else {
            let source = self.borrow(left);
            let other = self.borrow(right);
            self.assign(result.clone(), Rvalue::Use(Operand::Move(source)), node);
            self.extend_from(&result, (other, right), ty, node);
        }
        self.assign(place, Rvalue::Use(Operand::Move(result)), node);
    }

    /// `target += value` on a list, or `target *= value` on a list or a text, of type `ty`.
    /// `+=` adds to the list where it is; `*=` builds the repeats and puts them in its place.
    pub(crate) fn joining_in_place(
        &mut self,
        operator: Operator,
        (target, value): (NodeId, NodeId),
        ty: Type<'db>,
        statement: NodeId,
    ) {
        let Some(place) = self.place(target) else {
            return;
        };
        if operator == Operator::Add {
            let other = self.borrow(value);
            self.extend_from(&place, (other, value), ty, statement);
            return;
        }
        let count = self.repeats(value);
        let result = Place::from(self.temporary(ty, statement));
        self.repeated(result.clone(), &place, count, ty, statement);
        self.replace(place, Operand::Move(result), statement);
    }

    /// `xs.extend(other)`, its `None` result written into `place`: `xs += other`.
    pub(crate) fn list_extend(&mut self, place: Place, list: NodeId, other: NodeId, node: NodeId) {
        let ty = self.ty(list);
        let Some(list) = self.changed_place(list) else {
            return;
        };
        let source = self.borrow(other);
        self.extend_from(&list, (source, other), ty, node);
        let nothing = Constant {
            ty: Type::new(self.db, TypeKind::None),
            value: ConstantValue::None,
        };
        self.assign(place, Rvalue::Use(Operand::Constant(nothing)), node);
    }

    /// Whether a variable, a field or an element holds the value of `node`, which a join then
    /// copies from, rather than a temporary of the expression's own.
    fn is_held(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Subscript => !self.is_list_slice(node),
            SyntaxKind::List
            | SyntaxKind::ListComprehension
            | SyntaxKind::BinaryOperation
            | SyntaxKind::Call => false,
            _ => true,
        }
    }

    /// The number of repeats `node` gives, as an `i64`.
    fn repeats(&mut self, node: NodeId) -> Operand<'db> {
        let int = self.int_type();
        let count = self.operand_as(node, int);
        // Held, so that changing the variable it was read from later changes nothing.
        Operand::Copy(Place::from(self.held(int, count, node)))
    }

    /// The list or text at `source`, of type `ty`, `count` times over into `place`; none at all
    /// for a count of 0 or below, as in Python.
    fn repeated(
        &mut self,
        place: Place,
        source: &Place,
        count: Operand<'db>,
        ty: Type<'db>,
        node: NodeId,
    ) {
        if matches!(ty.kind(self.db), TypeKind::Str) {
            let count = Place::from(self.held(self.int_type(), count, node));
            let arguments = vec![source.clone(), count];
            if let Some(text) = self.frame_call("times", Vec::new(), arguments, ty, node) {
                self.assign(place, Rvalue::Use(Operand::Move(Place::from(text))), node);
            }
            return;
        }
        if !self.copyable_elements(ty, "*", node) {
            return;
        }
        let length = self.length(source, ty, 0, node);
        let Some(count) = self.repeats_with_room(length.clone(), count, ty, node) else {
            return;
        };
        let result = Place::from(self.temporary(ty, node));
        self.assign(result.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        self.loop_nest(
            &[count, length],
            &mut Vec::new(),
            node,
            &mut |builder, indices| {
                let from = source.clone().project(Projection::Index(vec![indices[1]]));
                builder.append_copy(&result, from, ty, node);
            },
        );
        self.assign(place, Rvalue::Use(Operand::Move(result)), node);
    }

    /// How many times to go over a list of type `list` and `length` elements to repeat it `count`
    /// times: 0 when nothing would come of it. Calls `repeats` of `<std>/text_repeats.byn`, which
    /// stops the program when the memory has no room for the result. `None` after a report.
    fn repeats_with_room(
        &mut self,
        length: Operand<'db>,
        count: Operand<'db>,
        list: Type<'db>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let int = self.int_type();
        // The bytes an element takes in the list, or fewer where only a later stage knows.
        let size = match self.list_element(list, node)?.kind(self.db) {
            TypeKind::Primitive(primitive) => i64::try_from(primitive.size()).unwrap_or(1),
            TypeKind::Str | TypeKind::List(_) | TypeKind::Dict { .. } => 8,
            _ => 1,
        };
        let size = Operand::Constant(self.number_constant(int, size));
        let arguments = [length, size, count]
            .map(|value| Place::from(self.held(int, value, node)))
            .to_vec();
        let repeats = self.frame_call("repeats", Vec::new(), arguments, int, node)?;
        Some(Operand::Copy(Place::from(repeats)))
    }

    /// Adds the elements of the list at `source`, the value of the given node, to the end of the
    /// list at `list`, both of type `ty`. The length is read first, so `xs += xs` doubles `xs`.
    /// Returns whether it could, `false` after a report.
    ///
    /// Cost: one pass over the elements added.
    fn extend_from(
        &mut self,
        list: &Place,
        (source, value): (Place, NodeId),
        ty: Type<'db>,
        node: NodeId,
    ) -> bool {
        let Some(element) = self.list_element(ty, node) else {
            return false;
        };
        if !self.is_copy(element) && !self.is_held(value) {
            // Taken off the end one by one, so turned round first: each is moved twice.
            let turned = Place::from(self.temporary(ty, node));
            self.assign(turned.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
            self.move_elements(&source, &turned, element, node);
            self.move_elements(&turned, list, element, node);
            self.push(mir::StatementKind::Drop(turned), node);
            return true;
        }
        if !self.copyable_elements(ty, "+", node) {
            return false;
        }
        let length = self.length(&source, ty, 0, node);
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, indices| {
            let from = source.clone().project(Projection::Index(indices.to_vec()));
            builder.append_copy(list, from, ty, node);
        });
        true
    }

    /// Moves every element of the list at `source` to the end of the list at `target`, the last
    /// one first, which leaves `source` empty. Works for elements of any type, `element`.
    ///
    /// Cost: one pass over the elements, with the appends that grow the target.
    pub(crate) fn move_elements(
        &mut self,
        source: &Place,
        target: &Place,
        element: Type<'db>,
        node: NodeId,
    ) {
        let nothing = Type::new(self.db, TypeKind::None);
        let ty = Type::new(self.db, TypeKind::List(element));
        let length = self.length(source, ty, 0, node);
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, _| {
            let taken = Place::from(builder.temporary(element, node));
            builder.then(node, |next| TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::Pop),
                arguments: vec![Argument::InOut(source.clone())],
                destination: taken.clone(),
                target: next,
                error: None,
            });
            let value = builder.take(taken, element);
            let done = Place::from(builder.temporary(nothing, node));
            builder.then(node, |next| TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::Append),
                arguments: vec![Argument::InOut(target.clone()), Argument::Owned(value)],
                destination: done,
                target: next,
                error: None,
            });
        });
    }
}

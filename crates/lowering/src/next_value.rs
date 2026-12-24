//! `next(it, default)`: one value of an iterator, or the default at its end.
//!
//! The iterator is a value of a class with `__next__`, which is called once, or a generator
//! expression, whose loops run where the call stands and end at its first value (the
//! `generators` module). The default is computed first and always, as Python computes every
//! argument before the call. `next(it)` with no default is a plain call of `__next__`.

use crate::builder::Builder;
use crate::comprehensions::Settled;
use mir::{
    Argument, BlockId, Constant, ConstantValue, Local, Operand, Place, Rvalue, StatementKind,
    TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// Writes `next(iterator, default)`, the call `node`, into `place`.
    ///
    /// Cost: one call of `__next__`, or the passes of the generator's loops up to the first
    /// value.
    pub(crate) fn next_or_default(
        &mut self,
        place: &Place,
        (iterator, default): (NodeId, NodeId),
        node: NodeId,
    ) {
        let result = match self.ty(node).kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => self.ty(node),
        };
        // While the iterator is asked, an error that leaves must drop the default.
        let fallback = (self.tree.kind(default) != SyntaxKind::None).then(|| {
            let operand = self.operand_as(default, result);
            let fallback = self.temporary(result, default);
            self.assign(Place::from(fallback), Rvalue::Use(operand), default);
            self.drop_later(fallback);
            fallback
        });
        let (missing, join) = (self.new_block(), self.new_block());
        if self.tree.kind(iterator) == SyntaxKind::Generator {
            self.first_of_generator(place, (iterator, result), missing, node);
        } else {
            self.one_of_iterator(place, (iterator, result), missing, node);
        }
        if let Some(fallback) = fallback
            && self.needs_drop(result)
        {
            self.push(StatementKind::Drop(Place::from(fallback)), node);
        }
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(missing);
        let value = match fallback {
            Some(fallback) => Rvalue::Use(Operand::Move(Place::from(fallback))),
            None => self.absent(result),
        };
        self.assign(place.clone(), value, node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
        // Both paths have dropped or moved the default.
        if let Some(fallback) = fallback {
            self.forget_temporary(fallback);
        }
    }

    /// Calls `__next__` of `iterator` and stores its value in `place`, of type `result`; goes to
    /// `missing` when it raises `StopIteration`.
    fn one_of_iterator(
        &mut self,
        place: &Place,
        (iterator, result): (NodeId, Type<'db>),
        missing: BlockId,
        node: NodeId,
    ) {
        let ty = self.ty(iterator);
        let parts = self.dunder(ty, "__next__").and_then(|(next, signature)| {
            let TypeKind::Fallible { value, errors } = signature.returns.kind(self.db) else {
                return None;
            };
            let element = self.instantiated(*value, ty, (next, &signature));
            Some((next, element, errors.clone(), self.stop_iteration()?))
        });
        let Some((next, element, errors, stop)) = parts else {
            return self.unsupported(iterator, "`next` of this iterator");
        };
        let Some(holder) = self.changed_place(iterator) else {
            return;
        };
        let type_arguments = self.class_type_arguments(ty);
        let value = self.temporary(element, node);
        let found = self.new_block();
        let edge = self.error_edge(&errors, node);
        self.terminate(
            TerminatorKind::Call {
                callee: mir::Callee::Function {
                    item: next,
                    type_arguments,
                },
                arguments: vec![Argument::InOut(holder)],
                destination: Place::from(value),
                target: found,
                error: edge.clone(),
            },
            node,
        );
        if let Some(edge) = edge {
            self.dispatch_except(&edge, &errors, node, Some((stop, missing)));
        }
        self.start(found);
        self.store_next(place, (value, element), result, node);
    }

    /// Runs the loops of `generator` up to its first value, which goes into `place`, of type
    /// `result`; goes to `missing` when it has none.
    fn first_of_generator(
        &mut self,
        place: &Place,
        (generator, result): (NodeId, Type<'db>),
        missing: BlockId,
        node: NodeId,
    ) {
        let (Some(value), &TypeKind::List(element)) = (
            self.tree.child(generator, Role::Value),
            self.ty(generator).kind(self.db),
        ) else {
            return self.unsupported(node, "`next` of this generator");
        };
        // The first value settles the search, whatever it is.
        let settled = Settled {
            found: self.truth_flag(true, node),
            answer: self.truth_flag(false, node),
            stop: true,
        };
        self.each_value(generator, Some(settled), &mut |builder| {
            let read = builder.temporary(element, value);
            let operand = builder.operand_as(value, element);
            builder.assign(Place::from(read), Rvalue::Use(operand), value);
            builder.store_next(place, (read, element), result, value);
        });
        let found = self.new_block();
        let answer = Operand::Copy(Place::from(settled.answer));
        self.branch(answer, (found, missing), node);
        self.start(found);
    }

    /// Moves `value`, of type `element`, into `place`, of type `result`, which is `element` or
    /// `element | None`.
    fn store_next(
        &mut self,
        place: &Place,
        (value, element): (Local, Type<'db>),
        result: Type<'db>,
        node: NodeId,
    ) {
        let value = Operand::Move(Place::from(value));
        // A union's value is one of the union with `None` as it is.
        let rvalue = if element == result || self.union_members(result).is_some() {
            Rvalue::Use(value)
        } else {
            Rvalue::Aggregate(result, vec![value])
        };
        self.assign(place.clone(), rvalue, node);
    }

    /// The value `None` of the type `result`, a `T | None` or a union with `None`.
    pub(crate) fn absent(&self, result: Type<'db>) -> Rvalue<'db> {
        let none = |ty| {
            Operand::Constant(Constant {
                ty,
                value: ConstantValue::None,
            })
        };
        if self.union_members(result).is_some() {
            let member = Type::new(self.db, TypeKind::None);
            Rvalue::Aggregate(result, vec![none(member)])
        } else {
            Rvalue::Use(none(result))
        }
    }
}

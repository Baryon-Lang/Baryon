//! `for` over a struct with a length and an index (decision 0101, point 5): `for v in x: body`,
//! where the checker recorded `x`'s `__getitem__` at the statement, lowers to a counted loop:
//!
//! ```text
//! limit = __len__(Borrow x)             ; once, checked not to be negative
//! for counter from 0 to limit - 1:
//!     value = __getitem__(Borrow x, counter)   ; error edge, as any call's
//!     v = value; body
//! ```
//!
//! `x` is borrowed for the loop: a variable or field in place, or a temporary the statement drops
//! after the loop. The loop variable owns each value. Where `__getitem__` hands out the element
//! itself, `-> Borrow[T]`, the call gives its position, and the variable borrows it in place, as a
//! loop over a list does.

use crate::builder::Builder;
use crate::loops::Pass;
use mir::{Argument, Check, Local, Operand, Place, TerminatorKind};
use syntax::NodeId;
use types::{Callee, Declaration, Item, Mode, Signature, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `for target in iterator:` when `iterator` is a struct the loop indexes: lowers the loop,
    /// with `pass` as each pass's body, and returns `true`. Returns `false`, doing nothing, for
    /// any other loop.
    pub(crate) fn class_loop(
        &mut self,
        statement: NodeId,
        target: NodeId,
        iterator: NodeId,
        pass: Pass<'_, 'db>,
    ) -> bool {
        let Some(Callee::Method(item)) = self.typed.call(statement).map(|call| &call.callee) else {
            return false;
        };
        let item = *item;
        if self.operator_method(statement) != Some("__getitem__") {
            return false;
        }
        let ty = self.ty(iterator);
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return false;
        };
        let Some((length, length_signature)) = self.dunder(ty, "__len__") else {
            return false;
        };
        let holder = self.borrow(iterator);
        let limit = self.temporary(self.int_type(), iterator);
        let borrowed = vec![Argument::Borrow(holder.clone())];
        let measured = (length, &length_signature, borrowed);
        self.loop_call(Place::from(limit), ty, measured, statement);
        self.non_negative(limit, Check::NonNegativeLength, iterator);
        let (returned, _) = self.returned(signature);
        let element = self.instantiated(returned, ty, (item, signature));
        let owned = signature
            .parameters
            .get(1)
            .is_some_and(|parameter| parameter.mode == Mode::Owned);
        let handed = signature.borrows.then(|| self.handed(item)).flatten();
        let given = handed
            .as_ref()
            .map_or(element, |handed| self.position_type(handed));
        let bind = &mut |builder: &mut Self, counter: Local| {
            let index = if owned {
                Argument::Owned(Operand::Copy(Place::from(counter)))
            } else {
                Argument::Borrow(Place::from(counter))
            };
            let value = builder.temporary(given, iterator);
            let arguments = vec![Argument::Borrow(holder.clone()), index];
            let read = (item, signature, arguments);
            builder.loop_call(Place::from(value), ty, read, statement);
            match &handed {
                Some(handed) => {
                    let place = builder.handed_place(holder.clone(), handed, value, iterator);
                    builder.bind_element(target, place, element);
                }
                None => builder.take_element(target, value, element),
            }
        };
        self.counted_loop(statement, (iterator, limit), bind, pass);
        true
    }

    /// Calls `method`, a method of the struct type `receiver` with its signature and arguments,
    /// for the loop `statement`, its result written into `place`. A call that raises raises from
    /// the statement.
    fn loop_call(
        &mut self,
        place: Place,
        receiver: Type<'db>,
        (item, signature, arguments): (Item<'db>, &Signature<'db>, Vec<Argument<'db>>),
        statement: NodeId,
    ) {
        let (_, errors) = self.returned(signature);
        let edge = self.error_edge(&errors, statement);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: mir::Callee::Function {
                    item,
                    type_arguments: self.class_type_arguments(receiver),
                },
                arguments,
                destination: place,
                target: next,
                error: edge.clone(),
            },
            statement,
        );
        if let Some(edge) = edge {
            self.dispatch(&edge, &errors, statement);
        }
        self.start(next);
    }

    /// What a function with `signature` gives, and the errors it may raise.
    fn returned(&self, signature: &Signature<'db>) -> (Type<'db>, Vec<Type<'db>>) {
        match signature.returns.kind(self.db) {
            TypeKind::Fallible { value, errors } => (*value, errors.clone()),
            _ => (signature.returns, Vec::new()),
        }
    }
}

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
//!
//! The `iterators` module walks a struct inside `enumerate`, `zip` or `reversed` by the same calls.
//! There the loop variable borrows the value, as it does everything those give.

use crate::borrowed_items::Handed;
use crate::builder::Builder;
use crate::loops::Pass;
use crate::user_iterators::{Bind, Given};
use mir::{Argument, Check, Local, Operand, Place, Rvalue, StatementKind, TerminatorKind};
use syntax::NodeId;
use types::{Callee, Declaration, Item, Mode, Signature, Type, TypeKind};

/// A struct walked by its length and index: what a loop over it computes before its first pass.
pub(crate) struct ClassWalk<'db> {
    /// The struct, borrowed for the loop.
    holder: Place,
    /// Its type.
    class: Type<'db>,
    /// The `__getitem__` that takes an `int`, and its signature.
    item: (Item<'db>, Signature<'db>),
    /// The part of the struct that `__getitem__` hands out, where it returns `Borrow[T]`.
    handed: Option<Handed>,
    /// The type of one element.
    pub(crate) element: Type<'db>,
    /// The local holding what `__len__` gave.
    pub(crate) length: Local,
    /// The local that holds each new value for its pass inside `enumerate`, `zip` or `reversed`.
    /// `None` in a plain loop, whose variable owns the value, and for an element in place.
    kept: Option<Local>,
    /// The node the calls are made for: an error raised there is raised by the loop.
    node: NodeId,
}

impl<'db> Builder<'db> {
    /// The loop of `statement` over `iterator` when that is a struct the loop indexes: lowers the
    /// loop, each pass running `bind` with the element, then `pass`, and returns `true`. Returns
    /// `false`, doing nothing, for any other loop.
    pub(crate) fn class_loop(
        &mut self,
        statement: NodeId,
        iterator: NodeId,
        bind: Bind<'_, 'db>,
        pass: Pass<'_, 'db>,
    ) -> bool {
        if !matches!(
            self.typed.call(statement).map(|call| &call.callee),
            Some(Callee::Method(_))
        ) || self.operator_method(statement) != Some("__getitem__")
        {
            return false;
        }
        let Some(walk) = self.class_walk(iterator, statement) else {
            return false;
        };
        let step = &mut |builder: &mut Self, counter: Local| {
            let value = builder.class_item_at(&walk, counter);
            let given = match builder.handed_at(&walk, value) {
                Some(place) => Given::Part(place),
                None => Given::Value(value),
            };
            bind(builder, given, walk.element);
        };
        self.counted_loop(statement, (iterator, walk.length), step, pass);
        true
    }

    /// The walk of `iterator`, borrowed and measured once, for the loop or sequence `node`.
    /// `None` when it is no struct with a length and an index by `int`.
    pub(crate) fn class_walk(&mut self, iterator: NodeId, node: NodeId) -> Option<ClassWalk<'db>> {
        let class = self.ty(iterator);
        let (length, length_signature) = self.dunder(class, "__len__")?;
        let item = self.integer_item(class)?;
        let (returned, _) = self.returned(&item.1);
        let element = self.instantiated(returned, class, (item.0, &item.1));
        let handed = item.1.borrows.then(|| self.handed(item.0)).flatten();
        let holder = self.borrow(iterator);
        let limit = self.temporary(self.int_type(), iterator);
        let borrowed = vec![Argument::Borrow(holder.clone())];
        let measured = (length, &length_signature, borrowed);
        self.loop_call(Place::from(limit), class, measured, node);
        self.non_negative(limit, Check::NonNegativeLength, iterator);
        Some(ClassWalk {
            holder,
            class,
            item,
            handed,
            element,
            length: limit,
            kept: None,
            node,
        })
    }

    /// `walk` for `enumerate`, `zip` and `reversed`, whose loop variable borrows each new value:
    /// it gets a local that holds one, dropped when the loop's statement ends or an error leaves
    /// it. The local is marked before the loop, so any call of a pass that raises, another
    /// sequence's too, drops the value of the pass before.
    pub(crate) fn kept_walk(&mut self, walk: ClassWalk<'db>) -> ClassWalk<'db> {
        if walk.handed.is_some() {
            return walk;
        }
        let kept = self.temporary(walk.element, walk.node);
        self.drop_later(kept);
        ClassWalk {
            kept: Some(kept),
            ..walk
        }
    }

    /// What `__getitem__` gives for the index `at`: the element, which the caller moves or
    /// drops, or its position where the method hands it out in place.
    fn class_item_at(&mut self, walk: &ClassWalk<'db>, at: Local) -> Local {
        let (item, signature) = &walk.item;
        let owned = signature
            .parameters
            .get(1)
            .is_some_and(|parameter| parameter.mode == Mode::Owned);
        let index = if owned {
            Argument::Owned(Operand::Copy(Place::from(at)))
        } else {
            Argument::Borrow(Place::from(at))
        };
        let given = walk
            .handed
            .as_ref()
            .map_or(walk.element, |handed| self.position_type(handed));
        let value = self.temporary(given, walk.node);
        let read = (
            *item,
            signature,
            vec![Argument::Borrow(walk.holder.clone()), index],
        );
        self.loop_call(Place::from(value), walk.class, read, walk.node);
        value
    }

    /// Where the element is whose position is in `position`, for a `__getitem__` that hands it
    /// out in place; `None` for one that gives a new value.
    fn handed_at(&mut self, walk: &ClassWalk<'db>, position: Local) -> Option<Place> {
        let handed = walk.handed.as_ref()?;
        Some(self.handed_place(walk.holder.clone(), handed, position, walk.node))
    }

    /// The place of the element `at` of `walk`, which [`Self::kept_walk`] gave. A new value is
    /// dropped before the next pass asks for another.
    pub(crate) fn walked_element(&mut self, walk: &ClassWalk<'db>, at: Local) -> Place {
        let Some(kept) = walk.kept else {
            let position = self.class_item_at(walk, at);
            return self
                .handed_at(walk, position)
                .unwrap_or_else(|| Place::from(position));
        };
        if self.needs_drop(walk.element) {
            self.push(StatementKind::Drop(Place::from(kept)), walk.node);
        }
        let value = self.class_item_at(walk, at);
        let value = Operand::Move(Place::from(value));
        self.assign(Place::from(kept), Rvalue::Use(value), walk.node);
        Place::from(kept)
    }

    /// The `__getitem__` that the struct `class` defines to read an element by an `int`.
    fn integer_item(&self, class: Type<'db>) -> Option<(Item<'db>, Signature<'db>)> {
        let int = self.int_type();
        let TypeKind::Struct(nominal) = class.kind(self.db) else {
            return None;
        };
        self.declared_methods(nominal, "__getitem__")
            .find_map(|method| {
                let Declaration::Function(signature) = &self.db.declaration(method).declaration
                else {
                    return None;
                };
                let [receiver, index] = signature.parameters.as_slice() else {
                    return None;
                };
                (signature.type_parameters.is_empty()
                    && receiver.mode == Mode::Borrow
                    && index.mode != Mode::InOut
                    && self.instantiated(index.ty, class, (method, signature)) == int)
                    .then(|| (method, signature.clone()))
            })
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

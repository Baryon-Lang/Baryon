//! New lists of what a `for` loop goes over (language reference, "Lists", roadmap 1.7.66):
//! `list(d)`, `list(range(n))`, `list(text)`, and the list `sorted` puts in order.
//!
//! The loop is the one a `for` statement gets, over a `dict` or its views (the `dicts` module)
//! or over the walk of anything else (the `iterators` module). Each pass copies the element
//! into the list, so the new list owns its elements and the source is left as it was.

use crate::builder::Builder;
use crate::user_iterators::Given;
use mir::{Argument, Builtin, Local, Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Role};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// The list the call `node` of `list` or `sorted` makes: its type, without the errors a key
    /// function may add. `None` for a call that makes no list.
    pub(crate) fn made_list(&self, node: NodeId) -> Option<Type<'db>> {
        let ty = match self.ty(node).kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => self.ty(node),
        };
        matches!(ty.kind(self.db), TypeKind::List(_)).then_some(ty)
    }

    /// The call `node`, `list(source)`, its new list into `place`.
    pub(crate) fn list_call(&mut self, place: &Place, source: NodeId, node: NodeId) {
        match self.made_list(node) {
            Some(ty) => self.new_list(place, source, ty, node),
            None => self.unsupported(node, "this call of `list`"),
        }
    }

    /// The new list of type `to` a library function that takes any iterable is given for
    /// `argument`, a `str`, an array, a tuple or a `dict`. `None` when `argument` is passed as
    /// it is: the checker lets these types stand for a list in no other call.
    pub(crate) fn list_of_iterable(&mut self, argument: NodeId, to: Type<'db>) -> Option<Place> {
        let iterable = matches!(
            self.ty(argument).kind(self.db),
            TypeKind::Str
                | TypeKind::Dict { .. }
                | TypeKind::Array { .. }
                | TypeKind::Fixed { .. }
                | TypeKind::Tuple(_)
                | TypeKind::TextArray
                | TypeKind::OptionalArray(_)
        );
        if !iterable || !matches!(to.kind(self.db), TypeKind::List(_)) {
            return None;
        }
        let made = self.temporary(to, argument);
        self.new_list(&Place::from(made), argument, to, argument);
        self.drop_later(made);
        Some(Place::from(made))
    }

    /// A new list of type `ty` of a copy of each element of `source`, in the order a `for` loop
    /// gives them, into `place`, for the call `node`.
    ///
    /// Cost: one pass over the elements, copying what each owns, with the appends that grow
    /// the list. The copy of a list is one allocation of its length.
    pub(crate) fn new_list(&mut self, place: &Place, source: NodeId, ty: Type<'db>, node: NodeId) {
        if matches!(self.ty(source).kind(self.db), TypeKind::List(_)) && !self.is_loop_call(source)
        {
            return self.built_copy(place.clone(), source, node);
        }
        let (local, made) = self.unfinished(ty, node);
        let list = made.clone();
        let add = &mut |builder: &mut Self, value, _| {
            let nothing = Type::new(builder.db, TypeKind::None);
            let done = Place::from(builder.temporary(nothing, node));
            let arguments = vec![Argument::InOut(list.clone()), Argument::Owned(value)];
            builder.builtin_call(Builtin::Append, arguments, done, node);
        };
        self.each_listed(source, node, add);
        self.forget_temporary(local);
        self.assign(place.clone(), Rvalue::Use(Operand::Move(made)), node);
    }

    /// The call `node`, `dict(source)`, its new `dict` into `place`: a copy of a `dict`, or an
    /// entry for each pair of anything else, set in order, so a key given twice keeps its first
    /// place and its last value, as in Python.
    ///
    /// Cost: one pass over the pairs, copying each, with the inserts that grow the table.
    pub(crate) fn dict_call(&mut self, place: &Place, source: NodeId, node: NodeId) {
        let ty = self.ty(node);
        if self.dict_within(self.ty(source)).is_some() {
            let dict = Argument::Borrow(self.dict_place(source));
            return self.builtin_call(Builtin::Copy, vec![dict], place.clone(), node);
        }
        let (local, made) = self.unfinished(ty, node);
        let dict = made.clone();
        let set = &mut |builder: &mut Self, pair, element| {
            builder.enter();
            builder.set_pair(&dict, (pair, element), node);
            builder.leave(node);
        };
        self.each_listed(source, node, set);
        self.forget_temporary(local);
        self.assign(place.clone(), Rvalue::Use(Operand::Move(made)), node);
    }

    /// An empty collection of type `ty` for the call `node` to fill, as a local and its place. An
    /// error raised by an iterator part of the way drops it with what it holds. The caller calls
    /// [`forget_temporary`](Self::forget_temporary) once it is full and moves it.
    fn unfinished(&mut self, ty: Type<'db>, node: NodeId) -> (Local, Place) {
        let local = self.temporary(ty, node);
        let made = Place::from(local);
        self.assign(made.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        self.drop_later(local);
        (local, made)
    }

    /// The loop over `source` that the call `node` makes a collection of: each pass gives `take`
    /// a copy of the element that owns all it holds, or the value itself where the source gives
    /// it away, and its type.
    fn each_listed(
        &mut self,
        source: NodeId,
        node: NodeId,
        take: &mut dyn FnMut(&mut Self, Operand<'db>, Type<'db>),
    ) {
        if matches!(self.ty(source).kind(self.db), TypeKind::Struct(_)) {
            let pass = &mut |builder: &mut Self, next, _| {
                builder.terminate(TerminatorKind::Goto(next), node);
            };
            let given = &mut |builder: &mut Self, given, element| {
                let value = match given {
                    Given::Value(value) => builder.take(Place::from(value), element),
                    Given::Part(place) => builder.copied_part(place, element, node),
                };
                take(builder, value, element);
            };
            // The checker recorded the loop's calls at the call's list of arguments.
            let statement = self.tree.child(node, Role::Arguments).unwrap_or(node);
            if !self.user_loop(statement, source, given, pass) {
                self.unsupported(source, "a list of this");
            }
            return;
        }
        let copied = &mut |builder: &mut Self, from, element| {
            let copy = builder.copied_part(from, element, node);
            take(builder, copy, element);
        };
        self.each_walked(source, node, copied);
    }

    /// Runs `visit` with the place and the type of each element of `source`, in the order a
    /// `for` loop gives them, for the call `node`. `source` is no value of a class.
    pub(crate) fn each_walked(
        &mut self,
        source: NodeId,
        node: NodeId,
        visit: &mut dyn FnMut(&mut Self, Place, Type<'db>),
    ) {
        let pass = &mut |builder: &mut Self, next, _| {
            builder.terminate(TerminatorKind::Goto(next), node);
        };
        if self.is_dict_loop(source) {
            self.dict_entries(node, source, visit, pass);
        } else if let Some(walk) = self.walk(source, false) {
            self.walk_loop((node, node, source), &walk, visit, pass);
        }
    }

    /// Whether the call `node` gives something only a loop reads: `d.keys()`, `d.values()` or
    /// `d.items()`, `range`, `enumerate`, `zip` or `reversed`.
    pub(crate) fn is_loop_call(&self, node: NodeId) -> bool {
        self.viewed_dict(node).is_some() || self.is_range(node) || self.is_iterator_call(node)
    }

    /// The parts of the [loop call](Self::is_loop_call) `node` that are values: the `dict` of a
    /// view, or the arguments of the others.
    pub(crate) fn loop_call_parts(&self, node: NodeId) -> Vec<NodeId> {
        if let Some(dict) = self.viewed_dict(node) {
            return vec![dict];
        }
        let (mut parts, keywords) = self.call_arguments(node);
        parts.extend(keywords.into_iter().map(|(_, value)| value));
        parts
    }

    /// A copy of the value at `from`, of type `ty`, that owns all it holds.
    pub(crate) fn copied_part(&mut self, from: Place, ty: Type<'db>, node: NodeId) -> Operand<'db> {
        if self.is_copy(ty) || matches!(ty.kind(self.db), TypeKind::Str) {
            return self.element_copy(from, ty, node);
        }
        let copy = Place::from(self.temporary(ty, node));
        self.builtin_call(
            Builtin::Copy,
            vec![Argument::Borrow(from)],
            copy.clone(),
            node,
        );
        Operand::Move(copy)
    }
}

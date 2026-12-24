//! New lists of what a `for` loop goes over (language reference, "Lists", roadmap 1.7.66):
//! `list(d)`, `list(range(n))`, `list(text)`, and the list `sorted` puts in order.
//!
//! The loop is the one a `for` statement gets, over a `dict` or its views (the `dicts` module)
//! or over the walk of anything else (the `iterators` module). Each pass copies the element
//! into the list, so the new list owns its elements and the source is left as it was.

use crate::builder::Builder;
use mir::{Argument, Builtin, Operand, Place, Rvalue, TerminatorKind};
use syntax::NodeId;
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

    /// A new list of type `ty` of a copy of each element of `source`, in the order a `for` loop
    /// gives them, into `place`, for the call `node`.
    ///
    /// Cost: one pass over the elements, copying what each owns, with the appends that grow
    /// the list. The copy of a list is one allocation of its length.
    pub(crate) fn new_list(&mut self, place: &Place, source: NodeId, ty: Type<'db>, node: NodeId) {
        if matches!(self.ty(source).kind(self.db), TypeKind::List(_)) {
            return self.built_copy(place.clone(), source, node);
        }
        let made = Place::from(self.temporary(ty, node));
        self.assign(made.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        let list = made.clone();
        self.each_walked(source, node, &mut |builder, from, element| {
            let copy = builder.copied_part(from, element, node);
            let nothing = Type::new(builder.db, TypeKind::None);
            let done = Place::from(builder.temporary(nothing, node));
            let arguments = vec![Argument::InOut(list.clone()), Argument::Owned(copy)];
            builder.builtin_call(Builtin::Append, arguments, done, node);
        });
        self.assign(place.clone(), Rvalue::Use(Operand::Move(made)), node);
    }

    /// Runs `visit` with the place and the type of each element of `source`, in the order a
    /// `for` loop gives them, for the call `node`.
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
        } else {
            let Some(walk) = self.walk(source, false) else {
                return;
            };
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

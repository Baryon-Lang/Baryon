//! Lists (language reference, "Lists"): a display `[a, b]` builds one, `xs.append(value)`
//! grows one, `len(xs)`, `xs[i]` and `value in xs` read one, `xs.copy()` copies one into a new
//! list, and `Array(xs)` into a new array. The `list_slices` module lowers `xs[i:j:k]`. A tuple
//! display `(a, b)` is built here too, as a list display is.
//!
//! The elements can be of any type. A list of `str`s, arrays, structs or other lists owns its
//! elements: a display or `append` moves each value in, writing `xs[i] = v` drops the element
//! it replaces, and dropping the list drops every element. An element is read in place, as a
//! borrow, since the checker rejects moving one out.

use crate::builder::Builder;
use mir::{Argument, Builtin, Callee, Operand, Piece, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, Role};
use types::{FormatSpec, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The tuple display `node`, of type `ty`, into `place`, each item converted to its place's
    /// type.
    pub(crate) fn tuple_display(&mut self, place: Place, ty: Type<'db>, node: NodeId) {
        // The checker types a tuple display as a list inside `Array(...)` (roadmap 1.14.32).
        if matches!(ty.kind(self.db), TypeKind::List(_)) {
            return self.list_display(place, node);
        }
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        // An item the checker widened, such as a `None` in a `tuple[f64, f64 | None]`,
        // is converted to its place's type, as a list's items are. A tuple that splices
        // a `*args` has no place per item and builds its items as they are.
        let places = match ty.kind(self.db) {
            TypeKind::Tuple(places) if places.len() == items.len() => places.clone(),
            _ => Vec::new(),
        };
        let operands = items
            .into_iter()
            .enumerate()
            .map(|(index, item)| match places.get(index) {
                Some(&to) => self.operand_as(item, to),
                None => self.operand(item),
            })
            .collect();
        self.assign(place, Rvalue::Aggregate(ty, operands), node);
    }

    /// The list display `node`, such as `[0]` or `[]`, into `place`: one
    /// [`Aggregate`](Rvalue::Aggregate) of its items, each converted to the element type, so
    /// `[0]` in a `list[f64]` holds `0.0`.
    pub(crate) fn list_display(&mut self, place: Place, node: NodeId) {
        if self.typed.is_cell_row(node) {
            return self.row_display(place, node);
        }
        let ty = self.ty(node);
        let Some(element) = self.list_element(ty, node) else {
            return;
        };
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let operands = items
            .into_iter()
            .map(|item| self.operand_as(item, element))
            .collect();
        self.assign(place, Rvalue::Aggregate(ty, operands), node);
    }

    /// `xs.append(value)`, its `None` result written into `place`: a call of
    /// [`Builtin::Append`] with the list `InOut` and the value, as the element type, `Owned`.
    /// The list's place comes first, as Python computes the receiver first: moving the value,
    /// `n.name` in `xs[n.idx].append(n.name)` on a narrowed `n`, may free what the place's
    /// index or key reads (roadmap 1.9.1184, Neon's issue #1622).
    pub(crate) fn list_append(&mut self, place: Place, list: NodeId, value: NodeId, node: NodeId) {
        let Some(element) = self.list_element(self.ty(list), node) else {
            return;
        };
        let Some(list) = self.changed_place(list) else {
            return;
        };
        let value = self.operand_as(value, element);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::Append),
                arguments: vec![Argument::InOut(list), Argument::Owned(value)],
                destination: place,
                target: next,
                error: None,
            },
            node,
        );
        self.start(next);
    }

    /// `xs.pop()` into `place`: a call of [`Builtin::Pop`] with the list `InOut`, which moves
    /// the last element out and panics on an empty list, as Python's `IndexError` stops a
    /// program that does not catch it.
    pub(crate) fn list_pop(&mut self, place: Place, list: NodeId, node: NodeId) {
        if self.list_element(self.ty(list), node).is_none() {
            return;
        }
        let Some(list) = self.changed_place(list) else {
            return;
        };
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::Pop),
                arguments: vec![Argument::InOut(list)],
                destination: place,
                target: next,
                error: None,
            },
            node,
        );
        self.start(next);
    }

    /// `Array(xs)` into `place`: a new one-dimensional array as long as the list, then a loop
    /// that copies each element in order. The list is borrowed, so it stays usable. Nested lists,
    /// which give an array of rank 2 or more, go to [`Builder::array_from_nested_lists`] when
    /// they are written out to the last level and to [`Builder::array_from_held_lists`]
    /// otherwise, and the arrays of a list are joined by [`Builder::held_arrays_joined`].
    ///
    /// Cost: one allocation and one pass over the elements.
    pub(crate) fn array_from_list(&mut self, place: &Place, list: NodeId, node: NodeId) {
        if let TypeKind::Array { rank, .. } = *self.ty(node).kind(self.db)
            && rank >= 2
        {
            return if self.holds_arrays(list) {
                self.held_arrays_joined(place, "Array", (list, None), node);
            } else if self.written_out(list, rank) {
                self.array_from_nested_lists(place, list, node);
            } else {
                self.array_from_held_lists(place, list, node);
            };
        }
        let ty = self.ty(list);
        if self.list_element(ty, node).is_none() {
            return;
        }
        let source = self.borrow(list);
        self.numbers_from_list(place, (&source, ty), self.ty(node), node);
    }

    /// The items of the list at `source`, of type `ty` and a copy type, into `place`: a new
    /// one-dimensional array of type `array`.
    pub(crate) fn numbers_from_list(
        &mut self,
        place: &Place,
        (source, ty): (&Place, Type<'db>),
        array: Type<'db>,
        node: NodeId,
    ) {
        let length = self.length(source, ty, 0, node);
        self.assign(
            place.clone(),
            Rvalue::NewArray(array, vec![length.clone()]),
            node,
        );
        // Each index is below the length the loop runs to, so neither step needs a check.
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, indices| {
            let from = source.clone().project(Projection::Index(indices.to_vec()));
            let to = place.clone().project(Projection::Index(indices.to_vec()));
            builder.assign(to, Rvalue::Use(Operand::Copy(from)), node);
        });
    }

    /// The element type of the list type `ty`, or `None` after reporting a type that is not a
    /// list.
    pub(crate) fn list_element(&mut self, ty: Type<'db>, node: NodeId) -> Option<Type<'db>> {
        let &TypeKind::List(element) = ty.kind(self.db) else {
            self.unsupported(node, "this list");
            return None;
        };
        Some(element)
    }

    /// `sorted(source)`, with `reverse=` and `key=`, into `place` (roadmap 1.13.13, 1.7.65): a
    /// new list of the elements a `for` loop over `source` gives, in rising order. Numbers,
    /// `bool`s, `str`s and `Path`s are sorted by [`Builtin::Sort`], which is stable and puts every float
    /// NaN last (chief designer, 2026-11-10); tuples, and any element with `key=`, by the
    /// `sort_keys` module.
    ///
    /// Cost: a copy of each element, then O(n log n) comparisons.
    pub(crate) fn sorted(&mut self, place: &Place, source: NodeId, node: NodeId) {
        let Some(ty) = self.made_list(node) else {
            return self.unsupported(node, "`sorted` of these values");
        };
        let Some(element) = self.list_element(ty, node) else {
            return;
        };
        let key = self.keyword_of(node, "key");
        let whole = self.is_float_parameter(element)
            || matches!(
                element.kind(self.db),
                TypeKind::Str | TypeKind::Primitive(_)
            ) && !self.is_complex(element)
            || self.is_path(element);
        if key.is_none() && whole {
            self.new_list(place, source, ty, node);
            let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
            return self.sort_in_place(Place::from(nothing), (place.clone(), element), node);
        }
        // The order first, then a copy of each element in that order, saves the swaps.
        let listed = matches!(self.ty(source).kind(self.db), TypeKind::List(_));
        if listed && (self.is_copy(element) || matches!(element.kind(self.db), TypeKind::Str)) {
            return self.sorted_by_key(place, source, key, node);
        }
        let made = self.temporary(ty, node);
        self.new_list(&Place::from(made), source, ty, node);
        self.drop_later(made);
        let made = Place::from(made);
        let nothing = Place::from(self.temporary(Type::new(self.db, TypeKind::None), node));
        self.sort_by_key(&nothing, (&made, ty), key, node);
        self.assign(place.clone(), Rvalue::Use(Operand::Move(made)), node);
    }

    /// Whether the elements of the list type `ty` can be copied into a new list: copy types and
    /// `str`s, a `Path` being one. Reports `operation`, such as "copy", as not lowered yet for other elements.
    pub(crate) fn copyable_elements(
        &mut self,
        ty: Type<'db>,
        operation: &str,
        node: NodeId,
    ) -> bool {
        let Some(element) = self.list_element(ty, node) else {
            return false;
        };
        let is_text = matches!(element.kind(self.db), TypeKind::Str) || self.is_path(element);
        if !self.is_copy(element) && !is_text {
            let element = element.display(self.db);
            self.unsupported(node, &format!("`{operation}` of a list of `{element}`"));
            return false;
        }
        true
    }

    /// Appends a copy of the element at `from` to the list at `place`, of type `ty`: the value
    /// itself for a copy type, new text for a `str`.
    pub(crate) fn append_copy(&mut self, place: &Place, from: Place, ty: Type<'db>, node: NodeId) {
        let Some(element) = self.list_element(ty, node) else {
            return;
        };
        let value = self.element_copy(from, element, node);
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Append),
            arguments: vec![Argument::InOut(place.clone()), Argument::Owned(value)],
            destination: Place::from(nothing),
            target: next,
            error: None,
        });
    }

    /// A copy of the element at `from`, of type `element`: the value itself for a copy type, new
    /// text for a `str`.
    pub(crate) fn element_copy(
        &mut self,
        from: Place,
        element: Type<'db>,
        node: NodeId,
    ) -> Operand<'db> {
        if self.is_path(element) {
            return self.copy_of_path(from, element, node);
        }
        if !matches!(element.kind(self.db), TypeKind::Str) {
            return Operand::Copy(from);
        }
        let copy = self.temporary(element, node);
        let piece = Piece::Value(from, FormatSpec::default());
        self.assign(Place::from(copy), Rvalue::Format(vec![piece]), node);
        Operand::Move(Place::from(copy))
    }
}

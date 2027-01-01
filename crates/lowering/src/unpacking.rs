//! Unpacking assignment: `a, b = value`, where `value` is a tuple, a rank-1 array or a list, and
//! nested unpacking, `a, (b, c) = value`, where a part is itself such a value.
//!
//! The value is computed once, into a temporary, before any target is assigned, then each target
//! takes its part from left to right, as Python does. So `u, out = out, u` swaps two arrays: the
//! tuple display moves both into the temporary, and each moves out into its new owner, so nothing
//! is copied (see tuple assignment in the reference's values and references chapter).
//!
//! A list's length is only known at run time, so unpacking one checks it first and panics with
//! both counts when it differs from the number of targets. Its elements then go into a tuple,
//! which unpacks as any other. Elements of a copy type are read, and the list stays usable;
//! elements that own memory move out of the list, which ends empty and is dropped. A rank-1
//! `Array` of numbers, a slice or a row included, unpacks as such a list does. One of a higher
//! rank gives each target a copy of its row (roadmap 1.14.49).

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Check, Constant, Local, Operand, Place, Projection,
    Rvalue, SliceIndex, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// `a, b, … = value`, with the tuple of targets `targets`.
    pub(crate) fn unpack(&mut self, targets: NodeId, value: NodeId) {
        if let Some(places) = self.swapped_places(targets, value) {
            return self.swap(places, targets);
        }
        let ty = self.ty(value);
        if self.rank(ty) > 1 {
            let held = self.borrow(value);
            self.enter();
            let (rows, ty) = self.rows_as_tuple(targets, &held, ty);
            self.unpack_place(targets, &Place::from(rows), ty);
            return self.leave(targets);
        }
        if let Some(element) = self.counted_element(ty) {
            if self.is_copy(element) {
                let held = self.borrow(value);
                return self.unpack_place(targets, &held, ty);
            }
        } else if self.parts(ty).is_none() {
            return self.unsupported(value, "unpacking a value of this type");
        }
        let whole = self.temporary(ty, value);
        self.write(Place::from(whole), ty, value);
        // A target that can raise, as `xs[i()]` whose index call declares errors, is lowered
        // after `whole` is marked, so its error drops the parts not yet moved out (issue #927).
        // Any other unpacking marks it after, the order fusion expects.
        if self.raises_while_built(targets) {
            self.drop_later(whole);
            self.unpack_place(targets, &Place::from(whole), ty);
        } else {
            self.unpack_place(targets, &Place::from(whole), ty);
            self.drop_later(whole);
        }
    }

    /// The two places in `value` when `targets = value` swaps two elements or fields that move:
    /// `xs[i], xs[j] = xs[j], xs[i]`. The checker lets nothing else move out of an element, and
    /// a dictionary's value or a library type's is stored by a call.
    fn swapped_places(&self, targets: NodeId, value: NodeId) -> Option<[NodeId; 2]> {
        if self.tree.kind(value) != SyntaxKind::Tuple {
            return None;
        }
        let items = |node| {
            let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
            <[NodeId; 2]>::try_from(items).ok()
        };
        let ([first, second], places) = (items(targets)?, items(value)?);
        let text = |node| self.tree.text(node, self.text);
        let crossed = text(first) == text(places[1]) && text(second) == text(places[0]);
        let moves = places.into_iter().all(|place| {
            let holder = self.tree.child(place, Role::Value);
            let holder = holder.map(|holder| self.ty(holder).kind(self.db));
            !self.is_copy(self.ty(place))
                && match self.tree.kind(place) {
                    SyntaxKind::Subscript => matches!(holder, Some(TypeKind::List(_))),
                    SyntaxKind::Attribute => matches!(holder, Some(TypeKind::Struct(_))),
                    _ => false,
                }
        });
        (crossed && moves).then_some(places)
    }

    /// Trades the values of two `places`, the value of a swap to `targets`, as they lie in
    /// memory (roadmap 1.7.84). Each place is worked out and checked once, and both are filled
    /// again, so nothing is copied, dropped or left empty; two equal indices put the value back.
    ///
    /// Cost: the size of the two values, not of what they own.
    fn swap(&mut self, places: [NodeId; 2], targets: NodeId) {
        let mut held = Vec::new();
        for node in places {
            let Some((place, ty)) = self.target(node) else {
                return;
            };
            let value = Place::from(self.temporary(ty, node));
            held.push((place, value));
        }
        for (place, value) in &held {
            let bits = Rvalue::Use(Operand::Copy(place.clone()));
            self.assign(value.clone(), bits, targets);
        }
        for ((place, _), (_, value)) in held.iter().zip(held.iter().rev()) {
            let bits = Rvalue::Use(Operand::Copy(value.clone()));
            self.assign(place.clone(), bits, targets);
        }
    }

    /// Assigns each part of the value at `source`, of type `ty`, to its target in the tuple of
    /// targets `targets`, from left to right. A target that is itself a tuple unpacks its part
    /// in turn, so `a, (b, c) = e` takes `b` and `c` from the second part of `e`.
    fn unpack_place(&mut self, targets: NodeId, source: &Place, ty: Type<'db>) {
        let names: Vec<NodeId> = self.tree.children_with(targets, Role::Item).collect();
        if let Some(star) = self.star_among(&names) {
            // The new tuple's scope ends with the assignment, as below.
            self.enter();
            if let Some((taken, ty)) = self.around_star(targets, source, ty, (star, names.len())) {
                let taken = Place::from(taken);
                self.assign_fields(&names, &taken, ty);
            }
            return self.leave(targets);
        }
        if let Some(element) = self.counted_element(ty) {
            // The tuple's scope ends with the assignment, so a target that raises drops the
            // elements not yet taken, on every pass of a loop too.
            self.enter();
            let (taken, ty) = self.elements_as_tuple(targets, source, (ty, element), names.len());
            self.unpack_place(targets, &Place::from(taken), ty);
            return self.leave(targets);
        }
        let Some(parts) = self.parts(ty) else {
            return self.unsupported(targets, "unpacking a value of this type");
        };
        if parts.len() != names.len() {
            // The checker reports the count; nothing sensible lowers.
            return self.unsupported(targets, "unpacking into a different number of targets");
        }
        for (target, (projection, from)) in names.into_iter().zip(parts) {
            let part = match projection {
                Part::Field(field) => source.clone().project(Projection::Field(field)),
                Part::Element(position) => self.element_at(source, position, target),
            };
            self.assign_part(target, part, from);
            self.drop_unused(target);
        }
    }

    /// The element at the constant `position` of the array or list at `source`, for `target`.
    pub(crate) fn element_at(&mut self, source: &Place, position: u64, target: NodeId) -> Place {
        let int = self.int_type();
        let index = self.temporary(int, target);
        let constant = Constant::integer(int, i128::from(position));
        self.assign(
            Place::from(index),
            Rvalue::Use(Operand::Constant(constant)),
            target,
        );
        source.clone().project(Projection::Index(vec![index]))
    }

    /// Checks that the list or array at `source` has as many elements as there are targets,
    /// `count` of them, for the tuple of targets `targets`.
    pub(crate) fn check_unpacked_length(
        &mut self,
        targets: NodeId,
        source: &Place,
        ty: Type<'db>,
        count: usize,
    ) {
        let found = self.length(source, ty, 0, targets);
        let names = Constant::integer(self.int_type(), i128::try_from(count).unwrap_or(i128::MAX));
        let same = self.temporary(self.boolean_type(), targets);
        self.assign(
            Place::from(same),
            Rvalue::Binary(
                BinaryOperator::Equal,
                found.clone(),
                Operand::Constant(names),
            ),
            targets,
        );
        self.then(targets, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(same)),
            check: Check::UnpackLength {
                expected: u32::try_from(count).unwrap_or(u32::MAX),
                found,
            },
            target,
        });
    }

    /// The element type of a value whose length is known only at run time: a list, or a rank-1
    /// `Array`. `None` for any other type.
    pub(crate) fn counted_element(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            &(TypeKind::List(element) | TypeKind::Array { element, rank: 1 }) => Some(element),
            _ => None,
        }
    }

    /// The `count` elements, each of type `element`, of the list or array at `source`, of type
    /// `held`, in a tuple that the scope around it drops, and the tuple's type. Elements of a
    /// copy type are copied; others, which only a list gives, are popped off it from the last
    /// to the first, which leaves it empty.
    fn elements_as_tuple(
        &mut self,
        targets: NodeId,
        source: &Place,
        (held, element): (Type<'db>, Type<'db>),
        count: usize,
    ) -> (Local, Type<'db>) {
        self.check_unpacked_length(targets, source, held, count);
        let ty = Type::new(self.db, TypeKind::Tuple(vec![element; count]));
        let mut elements = Vec::new();
        for position in (0u64..).take(count) {
            elements.push(if self.is_copy(element) {
                Operand::Copy(self.element_at(source, position, targets))
            } else {
                let popped = self.temporary(element, targets);
                self.then(targets, |target| TerminatorKind::Call {
                    callee: Callee::Builtin(Builtin::Pop),
                    arguments: vec![Argument::InOut(source.clone())],
                    destination: Place::from(popped),
                    target,
                    error: None,
                });
                Operand::Move(Place::from(popped))
            });
        }
        if !self.is_copy(element) {
            elements.reverse();
        }
        let taken = self.temporary(ty, targets);
        self.assign(Place::from(taken), Rvalue::Aggregate(ty, elements), targets);
        self.drop_later(taken);
        (taken, ty)
    }

    /// Copies of the rows of the array at `source`, of type `ty` and a rank above 1, one for each
    /// of `targets`, in a tuple that the scope around it drops, and the tuple's type. Every copy
    /// is made before a target is assigned, so a target may hold the array itself.
    ///
    /// Cost: one allocation for each row and one pass over the array.
    fn rows_as_tuple(
        &mut self,
        targets: NodeId,
        source: &Place,
        ty: Type<'db>,
    ) -> (Local, Type<'db>) {
        let count = self.tree.children_with(targets, Role::Item).count();
        self.check_unpacked_length(targets, source, ty, count);
        let rank = self.rank(ty);
        let element = self.element(ty);
        let row = TypeKind::Array {
            element,
            rank: rank - 1,
        };
        let row = Type::new(self.db, row);
        // As `Self::array_copy` chooses: the backend copies a block, a loop copies a line.
        let block = rank > 2
            && matches!(
                element.kind(self.db),
                TypeKind::Primitive(_) | TypeKind::Parameter { .. }
            );
        let whole: Vec<SliceIndex> = (1..rank)
            .map(|dimension| self.whole_dimension(source, ty, dimension, targets))
            .collect();
        let mut rows = Vec::new();
        for position in (0i128..).take(count) {
            let index = Constant::integer(self.int_type(), position);
            let at_row = self.temporary(self.int_type(), targets);
            let constant = Rvalue::Use(Operand::Constant(index));
            self.assign(Place::from(at_row), constant, targets);
            let mut entries = vec![SliceIndex::Index(at_row)];
            entries.extend(whole.iter().cloned());
            let view = source.clone().project(Projection::Slice(entries));
            rows.push(Operand::Move(if block {
                self.built_copy_of(view, row, targets)
            } else {
                Place::from(self.copy_view(view, row, targets))
            }));
        }
        let tuple = Type::new(self.db, TypeKind::Tuple(vec![row; count]));
        let taken = self.temporary(tuple, targets);
        self.assign(Place::from(taken), Rvalue::Aggregate(tuple, rows), targets);
        self.drop_later(taken);
        (taken, tuple)
    }

    /// Assigns the part of the unpacked value at `source`, of type `from`, to `target`, which
    /// may itself be a tuple of targets. A `for` loop assigns each element this way too.
    pub(crate) fn assign_part(&mut self, target: NodeId, source: Place, from: Type<'db>) {
        if matches!(self.tree.kind(target), SyntaxKind::Tuple | SyntaxKind::List) {
            return self.unpack_place(target, &source, from);
        }
        if self.is_dict_subscript(target) {
            return self.dict_part_store(target, source, from);
        }
        if self.is_class_item(target) {
            return self.class_part_store(target, source, from);
        }
        let Some((place, to)) = self.target(target) else {
            return;
        };
        let rvalue = self.part_as(source, from, to, target);
        if !self.needs_drop(to) {
            return self.assign(place, rvalue, target);
        }
        let temporary: Local = self.temporary(to, target);
        self.assign(Place::from(temporary), rvalue, target);
        self.replace(place, Operand::Move(Place::from(temporary)), target);
    }

    /// The rvalue that moves the part at `source`, of type `from`, out as a value of type `to`
    /// for the target `target`: a member stored in a generic's `T | None` with `T` fixed to its
    /// union goes into the union first, as an assignment puts it there (roadmap 1.9.881).
    pub(crate) fn part_as(
        &mut self,
        source: Place,
        from: Type<'db>,
        to: Type<'db>,
        target: NodeId,
    ) -> Rvalue<'db> {
        let operand = self.take(source, from);
        let (operand, from) = self.through_union(operand, from, to, target);
        self.coerce(operand, from, to)
    }

    /// Where each part of a value of type `ty` lives, and its type: the fields of a tuple, or
    /// the elements of a rank-1 `Fixed` array. `None` for any other type.
    fn parts(&self, ty: Type<'db>) -> Option<Vec<(Part, Type<'db>)>> {
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => Some(
                (0u32..)
                    .zip(items.iter())
                    .map(|(field, &item)| (Part::Field(field), item))
                    .collect(),
            ),
            TypeKind::Fixed { element, shape } => match shape.lengths() {
                &[length] => Some(
                    (0..length)
                        .map(|position| (Part::Element(position), *element))
                        .collect(),
                ),
                _ => None,
            },
            _ => None,
        }
    }
}

/// Where one part of an unpacked value lives.
#[derive(Clone, Copy)]
enum Part {
    /// A tuple's field, by position.
    Field(u32),
    /// A rank-1 `Fixed` array's element, by position.
    Element(u64),
}

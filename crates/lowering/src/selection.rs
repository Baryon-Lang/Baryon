//! Choosing elements of an array with another array (language reference, "Arrays", "Choosing
//! elements"; roadmap 3.13.1): `a[mask]` keeps the elements where a `bool` array is `True`, and
//! `a[positions]` takes the elements at the positions an `i64` array lists. Each is a new
//! array, built by plain loops: a mask is counted first, so the result is allocated once. A
//! mask that may hold `None`, as a comparison with an array with missing values gives,
//! chooses where it is `True`, as in pandas.
//!
//! The chosen elements are assigned one value, `a[mask] = 0.0`, an array of values,
//! `a[mask] = values`, or changed in place, `a[mask] += 1.0` (roadmap 1.14.11).

use crate::builder::Builder;
use mir::{BinaryOperator, Check, Constant, Local, Operand, Place, Projection, Rvalue};
use mir::{StatementKind, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether the subscript `node` chooses elements with an array, `a[mask]` or
    /// `a[positions]`, which gives a new array rather than naming an element or a view. A
    /// mask on a frame, `df[mask]`, chooses rows instead (the `frame_rows` module). A slice
    /// of a text array, `names[1:3]`, is a new array too ([`Builder::text_selection`]), and
    /// so is one of an array with missing values ([`Builder::optional_selection`]).
    pub(crate) fn is_selection(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Subscript
            && self.tree.child(node, Role::Index).is_some_and(|index| {
                self.is_array(self.ty(index))
                    || self.is_chooser_list(index)
                    || self.optional_array_element(index).is_some()
                    || self.is_text_slice(node)
                    || self.is_optional_slice(node)
            })
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.frame_columns(value).is_none())
    }

    /// `a[mask]` or `a[positions]` into `place`: a new rank-1 array of the chosen elements.
    ///
    /// The result is built in a temporary and moved into `place`, so `a = a[mask]` reads `a`
    /// before it is replaced.
    pub(crate) fn selection(&mut self, place: Place, node: NodeId) {
        let (Some(value), Some(index)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Index),
        ) else {
            return;
        };
        if self.is_text_array(value) {
            return self.text_selection(place, value, index, node);
        }
        if self.optional_array_element(value).is_some() {
            return self.optional_selection(place, value, index, node);
        }
        if self.rank(self.ty(value)) >= 2 {
            return self.selection_of_rank(place, (value, index), node);
        }
        let ty = self.ty(node);
        let source = self.borrow(value);
        if self.optional_array_element(index).is_some() {
            // A mask that may hold `None` chooses where it is `True`, as a plain mask.
            let length = self.length(&source, self.ty(value), 0, node);
            let result = self.temporary(ty, node);
            if let Some(mask) = self.chosen_mask(length.clone(), index) {
                self.masked(result, &source, &Place::from(mask), &[length], node);
                self.assign(place, Rvalue::Use(Operand::Move(Place::from(result))), node);
            }
            return;
        }
        let (by, by_type) = self.chooser(index);
        let length = self.length(&source, self.ty(value), 0, node);
        let chosen = self.length(&by, by_type, 0, index);
        let result = self.temporary(ty, node);
        if self.element(by_type) == self.boolean_type() {
            self.same_length(0, length, chosen.clone(), index);
            self.masked(result, &source, &by, &[chosen], node);
        } else {
            self.assign(
                Place::from(result),
                Rvalue::NewArray(ty, vec![chosen.clone()]),
                node,
            );
            self.loop_nest(&[chosen], &mut Vec::new(), node, &mut |builder, indices| {
                let position = builder.chosen_position(&by, indices, &length, index);
                let from = source.clone().project(Projection::Index(vec![position]));
                let to = Place::from(result).project(Projection::Index(indices.to_vec()));
                builder.assign(to, Rvalue::Use(Operand::Copy(from)), node);
            });
        }
        self.assign(place, Rvalue::Use(Operand::Move(Place::from(result))), node);
    }

    /// `a[mask] = value` or `a[positions] = value`: sets every chosen element of `a` to the one
    /// `value`, which is computed once, before anything is written. A `value` that is an
    /// array gives each chosen element its own ([`Builder::selection_put`]).
    pub(crate) fn selection_store(&mut self, target: NodeId, value: NodeId) {
        let (Some(array), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let array_type = self.ty(array);
        let element = self.element(array_type);
        if self.is_stored_array(value, element) {
            return self.selection_put(target, (array, index), value);
        }
        let stored = self.temporary(element, value);
        let operand = self.operand_as(value, element);
        self.assign(Place::from(stored), Rvalue::Use(operand), value);
        let destination = self.borrow(array);
        let length = self.length(&destination, array_type, 0, target);
        let Some((by, chosen, masked)) = self.store_chooser(index, &destination, &length) else {
            return;
        };
        self.loop_nest(
            &[chosen],
            &mut Vec::new(),
            target,
            &mut |builder, indices| {
                let value = Rvalue::Use(Operand::Copy(Place::from(stored)));
                if masked {
                    builder.where_set(&by, indices, target, &mut |builder| {
                        let to = destination
                            .clone()
                            .project(Projection::Index(indices.to_vec()));
                        builder.assign(to, value.clone(), target);
                    });
                } else {
                    let position = builder.chosen_position(&by, indices, &length, index);
                    let to = destination
                        .clone()
                        .project(Projection::Index(vec![position]));
                    builder.assign(to, value, target);
                }
            },
        );
    }

    /// The array that says which elements a store to `a[index]` writes, with the length to
    /// loop over and whether it is a mask: a mask of `bool`s, checked to be as long as `a`,
    /// whose length is `length`, or `i64` positions. A mask that may hold `None` sets where
    /// it is `True`, as a plain mask. A chooser that is the array at `destination` or a view of
    /// it, `a[a] = 0`, is copied first, so the store does not change it as it reads it (roadmap
    /// 1.9.94). `None` after an error was reported.
    fn store_chooser(
        &mut self,
        index: NodeId,
        destination: &Place,
        length: &Operand<'db>,
    ) -> Option<(Place, Operand<'db>, bool)> {
        if self.optional_array_element(index).is_some() {
            let mask = self.chosen_mask(length.clone(), index)?;
            return Some((Place::from(mask), length.clone(), true));
        }
        let (mut by, by_type) = self.chooser(index);
        if by.local == destination.local {
            by = self.array_copied(&by, by_type, index);
        }
        let chosen = self.length(&by, by_type, 0, index);
        let masked = self.element(by_type) == self.boolean_type();
        if masked {
            self.same_length(0, length.clone(), chosen.clone(), index);
        }
        Some((by, chosen, masked))
    }

    /// `a[mask] = values` or `a[positions] = values` with `values` an array (roadmap
    /// 1.14.11): each chosen element takes the next element of `values`, as in `NumPy`. The
    /// writing is done by `put_where` or `put_at` of `<std>/arrays.byn`, after a
    /// [`Check::SameLength`] that panics, before anything is written, unless `values` has
    /// one element for each chosen element or one for all, which `NumPy` broadcasts.
    /// `values` is computed first, and copied when it is `a` itself or a view of it, so
    /// that every element read is the one from before the store. Cost: a mask is read
    /// twice, once to count and once to write.
    fn selection_put(&mut self, target: NodeId, (array, index): (NodeId, NodeId), value: NodeId) {
        let array_type = self.ty(array);
        let (mut values, values_type) = self.stored_values(value, target);
        let destination = self.borrow(array);
        if values.local == destination.local {
            values = self.array_copied(&values, values_type, value);
        }
        let length = self.length(&destination, array_type, 0, target);
        let Some((by, chosen, masked)) = self.store_chooser(index, &destination, &length) else {
            return;
        };
        let count = if masked {
            self.count_set(&by, chosen, target)
        } else {
            chosen
        };
        let given = self.length(&values, array_type, 0, value);
        self.one_or_each(count, given, value);
        self.put(destination, array_type, (by, masked), values, target);
    }

    /// How many of the `length` elements of the mask at `mask` are `True`. Cost: one pass.
    pub(crate) fn count_set(
        &mut self,
        mask: &Place,
        length: Operand<'db>,
        node: NodeId,
    ) -> Operand<'db> {
        let int = self.int_type();
        let count = self.temporary(int, node);
        let zero = Operand::Constant(Constant::integer(int, 0));
        self.assign(Place::from(count), Rvalue::Use(zero), node);
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, indices| {
            builder.where_set(mask, indices, node, &mut |builder| {
                builder.increment(count, node);
            });
        });
        Operand::Copy(Place::from(count))
    }

    /// Panics unless the `given` elements of the value `value` are one for each of the `count`
    /// elements chosen, or one for all of them, which `NumPy` broadcasts.
    pub(crate) fn one_or_each(&mut self, count: Operand<'db>, given: Operand<'db>, value: NodeId) {
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let one = Operand::Constant(Constant::integer(int, 1));
        let (each, single, fits) = (
            self.temporary(boolean, value),
            self.temporary(boolean, value),
            self.temporary(boolean, value),
        );
        let equal = BinaryOperator::Equal;
        let compared = Rvalue::Binary(equal, count.clone(), given.clone());
        self.assign(Place::from(each), compared, value);
        let compared = Rvalue::Binary(equal, given.clone(), one);
        self.assign(Place::from(single), compared, value);
        let either = Rvalue::Binary(
            BinaryOperator::BitOr,
            Operand::Copy(Place::from(each)),
            Operand::Copy(Place::from(single)),
        );
        self.assign(Place::from(fits), either, value);
        self.then(value, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(fits)),
            check: Check::SameLength {
                dimension: 0,
                expected: count,
                found: given,
            },
            target,
        });
    }

    /// `a[mask] op= value` or `a[positions] op= value` (roadmap 1.14.11), as `NumPy` does
    /// it: the chosen elements are read into a new array, `op` is applied to that array as
    /// to any whole array, with a number or an array of as many elements, and the results
    /// are written back. So a position that repeats is changed once, from its value before
    /// the statement, and keeps the last result written to it. Cost: one allocation and
    /// three passes over the chosen elements.
    pub(crate) fn selection_augmented(
        &mut self,
        statement: NodeId,
        operator: BinaryOperator,
        (target, value): (NodeId, NodeId),
    ) {
        let (Some(array), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let array_type = self.ty(array);
        let plain = matches!(
            self.element(array_type).kind(self.db),
            TypeKind::Primitive(_)
        );
        if !plain || self.optional_array_element(array).is_some() {
            let what = "in-place operators on chosen elements that are not numbers";
            return self.unsupported(statement, what);
        }
        let destination = self.borrow(array);
        let length = self.length(&destination, array_type, 0, target);
        let Some((by, chosen, masked)) = self.store_chooser(index, &destination, &length) else {
            return;
        };
        let gathered = self.temporary(array_type, statement);
        if masked {
            self.masked(
                gathered,
                &destination,
                &by,
                std::slice::from_ref(&chosen),
                statement,
            );
        } else {
            let new = Rvalue::NewArray(array_type, vec![chosen.clone()]);
            self.assign(Place::from(gathered), new, statement);
            self.loop_nest(
                &[chosen],
                &mut Vec::new(),
                statement,
                &mut |builder, indices| {
                    let position = builder.chosen_position(&by, indices, &length, index);
                    let from = destination
                        .clone()
                        .project(Projection::Index(vec![position]));
                    let to = Place::from(gathered).project(Projection::Index(indices.to_vec()));
                    builder.assign(to, Rvalue::Use(Operand::Copy(from)), statement);
                },
            );
        }
        self.drop_later(gathered);
        self.augmented_array(
            Place::from(gathered),
            array_type,
            operator,
            value,
            statement,
        );
        let values = Place::from(gathered);
        self.put(destination, array_type, (by, masked), values, statement);
    }

    /// Calls `put_where`, for a mask, or `put_at`, for positions, of `<std>/arrays.byn`:
    /// the elements of `destination`, an array of type `ty`, that `by` chooses take the
    /// elements of `values`.
    fn put(
        &mut self,
        destination: Place,
        ty: Type<'db>,
        (by, masked): (Place, bool),
        values: Place,
        node: NodeId,
    ) {
        let name = if masked { "put_where" } else { "put_at" };
        let element = self.element(ty);
        self.frame_update(
            name,
            vec![element],
            (vec![destination], vec![by, values]),
            node,
        );
    }

    /// Whether the index `index` is a `list`, which chooses elements as the array of its
    /// items does: `a[[0, 2]]`, as in `NumPy`.
    fn is_chooser_list(&self, index: NodeId) -> bool {
        matches!(self.ty(index).kind(self.db), TypeKind::List(_))
    }

    /// The array that chooses elements in `a[index]`, with its type: the mask or the
    /// positions `index` is, borrowed, or, when `index` is a `list` of `bool`s or of `i64`s,
    /// a new array of its items that is dropped when the statement ends. Cost for a list:
    /// one allocation and one pass over its items.
    pub(crate) fn chooser(&mut self, index: NodeId) -> (Place, Type<'db>) {
        let listed = self.ty(index);
        let source = self.borrow(index);
        let &TypeKind::List(element) = listed.kind(self.db) else {
            return (source, listed);
        };
        let ty = Type::new(self.db, TypeKind::Array { element, rank: 1 });
        let length = self.length(&source, listed, 0, index);
        let array = self.temporary(ty, index);
        self.assign(
            Place::from(array),
            Rvalue::NewArray(ty, vec![length.clone()]),
            index,
        );
        self.drop_later(array);
        // Each index is below the length the loop runs to, so neither step needs a check.
        self.loop_nest(
            &[length],
            &mut Vec::new(),
            index,
            &mut |builder, indices| {
                let from = source.clone().project(Projection::Index(indices.to_vec()));
                let to = Place::from(array).project(Projection::Index(indices.to_vec()));
                builder.assign(to, Rvalue::Use(Operand::Copy(from)), index);
            },
        );
        (Place::from(array), ty)
    }

    /// The position `by[indices]` names, as an `i64` local, checked to lie within `length` as an
    /// index written in the source is (decision 0010): a position below 0 or past the end
    /// panics.
    pub(crate) fn chosen_position(
        &mut self,
        by: &Place,
        indices: &[Local],
        length: &Operand<'db>,
        node: NodeId,
    ) -> Local {
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let position = self.temporary(int, node);
        let entry = by.clone().project(Projection::Index(indices.to_vec()));
        self.assign(
            Place::from(position),
            Rvalue::Use(Operand::Copy(entry)),
            node,
        );
        let copy = Operand::Copy(Place::from(position));
        let zero = Operand::Constant(Constant::integer(int, 0));
        let (above, below, inside) = (
            self.temporary(boolean, node),
            self.temporary(boolean, node),
            self.temporary(boolean, node),
        );
        self.assign(
            Place::from(above),
            Rvalue::Binary(BinaryOperator::GreaterEqual, copy.clone(), zero),
            node,
        );
        self.assign(
            Place::from(below),
            Rvalue::Binary(BinaryOperator::Less, copy.clone(), length.clone()),
            node,
        );
        self.assign(
            Place::from(inside),
            Rvalue::Binary(
                BinaryOperator::BitAnd,
                Operand::Copy(Place::from(above)),
                Operand::Copy(Place::from(below)),
            ),
            node,
        );
        let length = length.clone();
        self.then(node, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(inside)),
            check: Check::IndexInBounds {
                dimension: 0,
                index: copy,
                length,
            },
            target,
        });
        position
    }

    /// The elements of `source` where `mask` is `True`, into `result`, a rank-1 array: one loop
    /// nest counts them, the array is allocated with that length, and a second copies them in
    /// row-major order. `lengths` are the lengths of both, which the caller has checked to be
    /// equal.
    pub(crate) fn masked(
        &mut self,
        result: Local,
        source: &Place,
        mask: &Place,
        lengths: &[Operand<'db>],
        node: NodeId,
    ) {
        let int = self.int_type();
        let ty = self.local_type(result);
        let zero = || Rvalue::Use(Operand::Constant(Constant::integer(int, 0)));
        let count = self.temporary(int, node);
        self.assign(Place::from(count), zero(), node);
        self.loop_nest(lengths, &mut Vec::new(), node, &mut |builder, indices| {
            builder.where_set(mask, indices, node, &mut |builder| {
                builder.increment(count, node);
            });
        });
        self.assign(
            Place::from(result),
            Rvalue::NewArray(ty, vec![Operand::Copy(Place::from(count))]),
            node,
        );
        let next = self.temporary(int, node);
        self.assign(Place::from(next), zero(), node);
        self.loop_nest(lengths, &mut Vec::new(), node, &mut |builder, indices| {
            builder.where_set(mask, indices, node, &mut |builder| {
                let from = source.clone().project(Projection::Index(indices.to_vec()));
                let to = Place::from(result).project(Projection::Index(vec![next]));
                builder.assign(to, Rvalue::Use(Operand::Copy(from)), node);
                builder.increment(next, node);
            });
        });
    }

    /// Runs `then` when the `bool` at `mask[indices]` is `True`, and carries on after it either
    /// way.
    pub(crate) fn where_set(
        &mut self,
        mask: &Place,
        indices: &[Local],
        node: NodeId,
        then: &mut dyn FnMut(&mut Self),
    ) {
        let (set, after) = (self.new_block(), self.new_block());
        let flag = mask.clone().project(Projection::Index(indices.to_vec()));
        self.terminate(
            TerminatorKind::Branch {
                condition: Operand::Copy(flag),
                then: set,
                otherwise: after,
            },
            node,
        );
        self.start(set);
        then(self);
        self.terminate(TerminatorKind::Goto(after), node);
        self.start(after);
    }

    /// Adds 1 to the `i64` counter `local`. It counts elements of an array that exists, so it
    /// cannot overflow.
    pub(crate) fn increment(&mut self, local: Local, node: NodeId) {
        let one = Operand::Constant(Constant::integer(self.int_type(), 1));
        self.push(
            StatementKind::Assign(
                Place::from(local),
                Rvalue::Binary(BinaryOperator::Add, Operand::Copy(Place::from(local)), one),
            ),
            node,
        );
    }
}

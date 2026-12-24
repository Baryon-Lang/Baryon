//! `min` and `max` of a list by more than the order of its numbers: with `key=`, or
//! of elements that are `str`s or tuples; and with `default=` (language reference, "Lists",
//! roadmap 1.7.57).
//!
//! One pass keeps the position of the best element so far and its key, as a loop written by hand
//! does, and copies only the element it ends with. An element replaces the best only when its key
//! is strictly smaller (or larger), so the first of equal ones is the result, as in Python. A
//! float key that is NaN ends the pass and is the result, as `min` and `max` of numbers and
//! `numpy.argmin` take it; it costs the loop nothing, because the test that finds a better key is
//! also true of a NaN, and only then is the key looked at again.

use crate::builder::Builder;
use crate::item_comparisons::Compared;
use mir::{
    BinaryOperator, BlockId, Constant, Local, Operand, Place, Projection, Rvalue, StatementKind,
    TerminatorKind,
};
use syntax::{NodeId, Role};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether the call `node` of `min` or `max` of the one sequence `values` is lowered here,
    /// not by a pass over numbers.
    pub(crate) fn chooses_by_order(&self, values: NodeId, node: NodeId) -> bool {
        self.keyword_of(node, "key").is_some()
            || self.keyword_of(node, "default").is_some()
            || self.lists_texts_or_tuples(values, node)
    }

    /// The type of the list that `values`, an argument of the call `node`, stands for in `min` and
    /// `max`: the keys of a `dict`, the characters of a `str` or what a loop over a class gives.
    /// `None` when `values` is the sequence itself.
    fn listed_keys(&self, (values, node): (NodeId, NodeId)) -> Option<Type<'db>> {
        let element = match self.ty(values).kind(self.db) {
            TypeKind::Dict { key, .. } => *key,
            TypeKind::Str => self.ty(values),
            _ => return self.listed_class(values, node),
        };
        Some(Type::new(self.db, TypeKind::List(element)))
    }

    /// The type of the list the call `node` makes of what a loop over `values`, a value of a
    /// class, gives; `None` for any other value. The checker recorded it at the call's arguments.
    pub(crate) fn listed_class(&self, values: NodeId, node: NodeId) -> Option<Type<'db>> {
        matches!(self.ty(values).kind(self.db), TypeKind::Struct(_))
            .then(|| self.tree.child(node, Role::Arguments))
            .flatten()
            .map(|arguments| self.ty(arguments))
    }

    /// The type of the new list that `sum`, `any` and `all`, the call `node`, reduce in place of
    /// `values`: of what [`listed_keys`](Self::listed_keys) lists, and of the items of a tuple of
    /// one type. `None` when `values` is the sequence itself.
    pub(crate) fn reduced_list(&self, values: NodeId, node: NodeId) -> Option<Type<'db>> {
        if let TypeKind::Tuple(items) = self.ty(values).kind(self.db) {
            return Some(Type::new(self.db, TypeKind::List(*items.first()?)));
        }
        self.listed_keys((values, node))
    }

    /// The sequence `values` of the call `node`, of `min`, `max`, `sum`, `any` or `all`, borrowed,
    /// and its type: a new list of the keys of a `dict`, the elements of a set, the items of a
    /// tuple, the characters of a `str` or what a loop over a class gives.
    pub(crate) fn reduced_sequence(&mut self, values: NodeId, node: NodeId) -> Compared<'db> {
        let Some(ty) = self.reduced_list(values, node) else {
            let ty = self.ty(values);
            let place = self.borrow(values);
            return Compared { place, ty };
        };
        let place = Place::from(self.temporary(ty, values));
        self.new_list(&place, values, ty, node);
        self.drop_later(place.local);
        Compared { place, ty }
    }

    /// Whether `values` is a list of `str`s or of tuples, or a `dict` or a `str`, whose keys and
    /// characters are listed first.
    fn lists_texts_or_tuples(&self, values: NodeId, node: NodeId) -> bool {
        match self.ty(values).kind(self.db) {
            TypeKind::List(element) => {
                matches!(element.kind(self.db), TypeKind::Str | TypeKind::Tuple(_))
            }
            _ => self.listed_keys((values, node)).is_some(),
        }
    }

    /// `min(values)` when `smallest`, else `max(values)`, the call `node`, into `place`, with
    /// `key=` and `default=`. An empty sequence gives the default, and panics without one.
    pub(crate) fn chosen_extreme(
        &mut self,
        place: &Place,
        smallest: bool,
        values: NodeId,
        node: NodeId,
    ) {
        let list = self.reduced_sequence(values, node);
        let element = match list.ty.kind(self.db) {
            TypeKind::List(element) => *element,
            _ => self.element(list.ty),
        };
        // The element of a list this call makes, as of `d.items()`, is copied whatever it owns.
        let name = if smallest { "min" } else { "max" };
        let made = self.is_loop_call(values) || self.listed_keys((values, node)).is_some();
        let numbers =
            self.keyword_of(node, "key").is_none() && !self.lists_texts_or_tuples(values, node);
        if !made && !numbers && !self.copyable_elements(list.ty, name, node) {
            return;
        }
        let Some(default) = self.keyword_of(node, "default") else {
            return self.extreme_element(place, (smallest, element), (&list, numbers), node);
        };
        let length = self.length(&list.place, list.ty, 0, node);
        let some = self.temporary(self.boolean_type(), node);
        let zero = Operand::Constant(Constant::integer(self.int_type(), 0));
        let test = Rvalue::Binary(BinaryOperator::Greater, length, zero);
        self.assign(Place::from(some), test, node);
        let (found, empty, join) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(some)), (found, empty), node);
        self.start(found);
        self.extreme_element(place, (smallest, element), (&list, numbers), node);
        self.jump(&mut Some(join), node);
        self.start(empty);
        let result = self.ty(node);
        if matches!(element.kind(self.db), TypeKind::Str)
            && matches!(self.ty(default).kind(self.db), TypeKind::Str)
        {
            // The default is only read, so the result is a copy of it, as of an element.
            let given = self.borrow(default);
            let owned = self.element_copy(given, element, node);
            let rvalue = self.coerce(owned, element, result);
            self.assign(place.clone(), rvalue, node);
        } else {
            let value = self.operand_as(default, result);
            self.assign(place.clone(), Rvalue::Use(value), node);
        }
        self.jump(&mut Some(join), node);
        self.start(join);
    }

    /// The smallest or largest element of `list`, which is not empty or panics, into `place`,
    /// converted to its type: the call's, `element` or `element | None`. `numbers` says that the
    /// elements are numbers compared without a `key=`, which one pass finds by itself.
    fn extreme_element(
        &mut self,
        place: &Place,
        (smallest, element): (bool, Type<'db>),
        (list, numbers): (&Compared<'db>, bool),
        node: NodeId,
    ) {
        let result = self.ty(node);
        if numbers {
            let best = Place::from(self.temporary(element, node));
            let source = (list.place.clone(), list.ty);
            self.extreme_in(best.clone(), smallest, source, node);
            let rvalue = self.coerce(Operand::Copy(best), element, result);
            return self.assign(place.clone(), rvalue, node);
        }
        let key = self.keyword_of(node, "key");
        let length = self.length(&list.place, list.ty, 0, node);
        self.not_empty(&[length], true, node);
        let best = match key {
            Some(key) => self.best_by_key(list, element, key, smallest, node),
            None => self.best_by_order(list, element, smallest, node),
        };
        let Some(best) = best else {
            return;
        };
        let from = list.place.clone().project(Projection::Index(vec![best]));
        let chosen = self.copied_part(from, element, node);
        let rvalue = self.coerce(chosen, element, result);
        self.assign(place.clone(), rvalue, node);
    }

    /// The position of the first element of `list`, whose elements are `str`s or tuples and which
    /// is not empty, that is the smallest or largest. The elements are only read. `None` after a
    /// report.
    fn best_by_order(
        &mut self,
        list: &Compared<'db>,
        element: Type<'db>,
        smallest: bool,
        node: NodeId,
    ) -> Option<Local> {
        let typical = list.part(Projection::Index(Vec::new()), element);
        if !self.items_compare(&typical, &typical, "<", node) {
            return None;
        }
        let best = self.zero_index(node);
        let length = self.length(&list.place, list.ty, 0, node);
        self.index_loop((1, length), node, &mut |builder, at| {
            let item = list.part(Projection::Index(vec![at]), element);
            let held = list.part(Projection::Index(vec![best]), element);
            let better = Place::from(builder.temporary(builder.boolean_type(), node));
            builder.items_ordered(&better, strictly(smallest), &item, &held, node);
            let (replace, join) = (builder.new_block(), builder.new_block());
            builder.branch(Operand::Copy(better), (replace, join), node);
            builder.start(replace);
            let at = Rvalue::Use(Operand::Copy(Place::from(at)));
            builder.assign(Place::from(best), at, node);
            builder.terminate(TerminatorKind::Goto(join), node);
            builder.start(join);
        });
        Some(best)
    }

    /// The position of the first element of `list`, which is not empty, with the smallest or
    /// largest key: what the function `key` gives for it. `None` after a report.
    fn best_by_key(
        &mut self,
        list: &Compared<'db>,
        element: Type<'db>,
        key: NodeId,
        smallest: bool,
        node: NodeId,
    ) -> Option<Local> {
        let ty = self.key_type(key)?;
        let callee = self.called_function(key);
        let best = self.zero_index(node);
        let of = |local| Compared {
            place: Place::from(local),
            ty,
        };
        let held = of(self.temporary(ty, node));
        if !self.items_compare(&held, &held, "<", node) {
            return None;
        }
        let first = list.part(Projection::Index(vec![best]), element);
        self.key_call(callee.clone(), first.place, held.place.clone(), node);
        self.drop_later(held.place.local);
        let float = self.is_float(ty);
        let done = self.new_block();
        if float {
            self.leave_on_nan(&held.place, done, node);
        }
        let length = self.length(&list.place, list.ty, 0, node);
        self.index_loop((1, length), node, &mut |builder, at| {
            let item = list.part(Projection::Index(vec![at]), element);
            let given = of(builder.temporary(ty, node));
            builder.key_call(callee.clone(), item.place, given.place.clone(), node);
            let found = Place::from(builder.temporary(builder.boolean_type(), node));
            let (replace, keep, join) = (
                builder.new_block(),
                builder.new_block(),
                builder.new_block(),
            );
            if float {
                // "Not at least as good" is true of a NaN too.
                let as_good = if smallest {
                    BinaryOperator::LessEqual
                } else {
                    BinaryOperator::GreaterEqual
                };
                builder.items_ordered(&found, as_good, &held, &given, node);
                builder.branch(Operand::Copy(found), (keep, replace), node);
            } else {
                builder.items_ordered(&found, strictly(smallest), &given, &held, node);
                builder.branch(Operand::Copy(found), (replace, keep), node);
            }
            builder.start(replace);
            let value = builder.take(given.place.clone(), ty);
            builder.replace(held.place.clone(), value, node);
            let at = Rvalue::Use(Operand::Copy(Place::from(at)));
            builder.assign(Place::from(best), at, node);
            if float {
                builder.leave_on_nan(&held.place, done, node);
            }
            builder.terminate(TerminatorKind::Goto(join), node);
            builder.start(keep);
            if !builder.is_copy(ty) {
                builder.push(StatementKind::Drop(given.place), node);
            }
            builder.terminate(TerminatorKind::Goto(join), node);
            builder.start(join);
        });
        self.terminate(TerminatorKind::Goto(done), node);
        self.start(done);
        Some(best)
    }

    /// Goes to `done` when the float at `key` is NaN, and on otherwise.
    fn leave_on_nan(&mut self, key: &Place, done: BlockId, node: NodeId) {
        let nan = Place::from(self.temporary(self.boolean_type(), node));
        let value = || Operand::Copy(key.clone());
        let test = Rvalue::Binary(BinaryOperator::NotEqual, value(), value());
        self.assign(nan.clone(), test, node);
        let next = self.new_block();
        self.branch(Operand::Copy(nan), (done, next), node);
        self.start(next);
    }
}

/// The comparison that says a value is better than the best so far: `<` for the smallest.
fn strictly(smallest: bool) -> BinaryOperator {
    if smallest {
        BinaryOperator::Less
    } else {
        BinaryOperator::Greater
    }
}

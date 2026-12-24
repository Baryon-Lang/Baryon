//! Sets (roadmap 1.7.97): displays, `set(values)`, comprehensions, the methods, the operators
//! and the comparisons.
//!
//! A `set[T]` is a `dict` whose values take no memory ([`Type::set`]), so it is built from the same
//! IR built-ins on positions as the rest of this module: an element is found with
//! [`Builtin::DictFind`], added with [`Builtin::DictInsert`] and taken out with
//! [`Builtin::DictRemove`]. A set needs no store of a value after them, so adding an element costs
//! less than storing one in a `dict`. An element that something else still holds is copied only
//! once it is known to be new.

use super::entry;
use crate::builder::Builder;
use mir::{Argument, BinaryOperator, Builtin, Constant, ConstantValue};
use mir::{Local, Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// The set display or set comprehension `node` into `place`.
    pub(crate) fn new_set(&mut self, place: &Place, node: NodeId) {
        if self.tree.kind(node) == SyntaxKind::Set {
            self.set_display(place, node);
        } else {
            self.dict_comprehension(place, node);
        }
    }

    /// The display `{a, b, ...}` into `place`: the empty set, then each element added in order,
    /// so an element written twice keeps its first place, as in Python.
    fn set_display(&mut self, place: &Place, node: NodeId) {
        let ty = self.ty(node);
        self.assign(place.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        let elements: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        for element in elements {
            let owned = self.owned_key(ty, element);
            self.add_owned(place, owned, element);
        }
    }

    /// The call `node`, `set()` or `set(source)`, into `place`: an empty set, then a copy of each
    /// element a `for` loop over `source` gives that is not there yet.
    ///
    /// Cost: one lookup for each element of `source`.
    pub(crate) fn set_call(&mut self, place: &Place, source: &[NodeId], node: NodeId) {
        let ty = self.ty(node);
        let made = Place::from(self.temporary(ty, node));
        self.assign(made.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        if let &[source] = source {
            let set = made.clone();
            self.each_walked(source, node, &mut |builder, from, item| {
                builder.add_copy(&set, &from, item, node);
            });
        }
        self.assign(place.clone(), Rvalue::Use(Operand::Move(made)), node);
    }

    /// Adds the value of `element`, for the comprehension or the call `node`, to the set at
    /// `set`, of type `ty`. A value read from a variable, a field or an element stays usable, so
    /// it is copied when it is new; a value computed for the statement moves in.
    pub(crate) fn add_element(
        &mut self,
        set: &Place,
        ty: Type<'db>,
        element: NodeId,
        node: NodeId,
    ) {
        let Some(item) = ty.set_item(self.db) else {
            return self.unsupported(node, "this set");
        };
        if self.is_kept(element) {
            let from = self.borrowed_key(item, element);
            self.add_copy(set, &from, item, node);
        } else {
            let owned = self.owned_key(ty, element);
            self.add_owned(set, owned, node);
        }
    }

    /// A method of a set with `arguments`, the receiver first.
    pub(super) fn set_method(
        &mut self,
        place: Place,
        method: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        match (method, arguments) {
            ("copy", &[set]) => self.built_copy(place, set, node),
            ("clear", &[set]) => self.dict_clear(set, node),
            ("pop", &[set]) => {
                if let Some(set) = self.changed_place(set) {
                    let taken = vec![Argument::InOut(set)];
                    self.builtin_call(Builtin::SetPop, taken, place, node);
                }
            }
            ("isdisjoint", &[set, other]) => self.sets_apart(place, (set, other), node),
            (_, &[set, other]) if let Some(operator) = named_operator(method) => match operator {
                Operator::LessEqual | Operator::GreaterEqual => {
                    self.set_comparison(place, operator, (set, other), None, node);
                }
                _ if method.ends_with("update") => {
                    self.set_in_place(operator, (set, other), node);
                }
                _ => self.sets_combined(place, operator, (set, other), node),
            },
            ("add", &[set, element]) => {
                let ty = self.ty(set);
                if let Some(set) = self.changed_place(set) {
                    self.add_element(&set, ty, element, node);
                }
            }
            ("remove", &[set, element]) => {
                let ty = self.ty(set);
                if let Some(set) = self.changed_place(set)
                    && let Some(position) = self.existing_entry(&set, ty, element, node)
                {
                    self.remove_element(&set, position, node);
                }
            }
            ("discard", &[set, element]) => {
                let ty = self.ty(set);
                if let Some(set) = self.changed_place(set)
                    && let Some(position) = self.find(&set, ty, element, node)
                {
                    self.when_present(position, true, node, &mut |builder| {
                        builder.remove_element(&set, position, node);
                    });
                }
            }
            _ => self.unsupported(node, &format!("the set method `{method}`")),
        }
    }

    /// `left operator right` on two sets, a new set, into `place`: the elements of `left` that
    /// stay, in its order, then those of `right` that join.
    ///
    /// Cost: a copy of `left` for `|`, and one lookup for each element gone over: those of
    /// `right` for `|`, those of `left` for `&` and `-`, and both for `^`.
    pub(crate) fn sets_combined(
        &mut self,
        place: Place,
        operator: Operator,
        (left, right): (NodeId, NodeId),
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let (left, right) = (self.borrow(left), self.borrow(right));
        let made = Place::from(self.temporary(ty, node));
        if operator == Operator::BitOr {
            let whole = vec![Argument::Borrow(left)];
            self.builtin_call(Builtin::Copy, whole, made.clone(), node);
            self.add_all(&made, &right, ty, node);
        } else {
            self.assign(made.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
            let shared = operator == Operator::BitAnd;
            self.add_those(&made, (&left, &right), shared, (ty, node));
            if operator == Operator::BitXor {
                self.add_those(&made, (&right, &left), false, (ty, node));
            }
        }
        self.assign(place, Rvalue::Use(Operand::Move(made)), node);
    }

    /// `target operator= value` on a set, which changes where it is, and `target.update(value)`
    /// as `|=`.
    ///
    /// Cost: one lookup for each element of `value`, or of `target` for `&=`.
    pub(crate) fn set_in_place(
        &mut self,
        operator: Operator,
        (target, value): (NodeId, NodeId),
        node: NodeId,
    ) {
        let ty = self.ty(target);
        let Some(item) = ty.set_item(self.db) else {
            return self.unsupported(node, "this set");
        };
        let Some(target) = self.changed_place(target) else {
            return;
        };
        let value = self.borrow(value);
        if operator == Operator::BitOr {
            return self.add_all(&target, &value, ty, node);
        }
        if operator == Operator::BitAnd {
            // The entry left behind is a hole, so the next position is the one it would be.
            return self.each_entry(&target.clone(), node, &mut |builder, position| {
                let kept = builder.lookup(&value, &entry(target.clone(), position, 0), node);
                builder.when_present(kept, false, node, &mut |builder| {
                    builder.remove_element(&target, position, node);
                });
            });
        }
        self.each_entry(&value.clone(), node, &mut |builder, position| {
            let from = entry(value.clone(), position, 0);
            let found = builder.lookup(&target, &from, node);
            let (present, absent, join) = (
                builder.new_block(),
                builder.new_block(),
                builder.new_block(),
            );
            let there = builder.at_least_zero(found, node);
            builder.branch(there, (present, absent), node);
            builder.start(present);
            builder.remove_element(&target, found, node);
            builder.terminate(TerminatorKind::Goto(join), node);
            builder.start(absent);
            if operator == Operator::BitXor {
                builder.insert_copy(&target, &from, item, node);
            }
            builder.terminate(TerminatorKind::Goto(join), node);
            builder.start(join);
        });
    }

    /// `left operator right` on two sets into the `bool` at `place`: `==` and `!=`, and the four
    /// that ask whether one set holds the other. `previous` is the left operand when the link
    /// before computed it. Returns the right operand, for the next link of a chain.
    ///
    /// Cost: one lookup for each element of the smaller set, until one is missing.
    pub(crate) fn set_comparison(
        &mut self,
        place: Place,
        operator: Operator,
        (left, right): (NodeId, NodeId),
        previous: Option<Operand<'db>>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let ty = self.ty(left);
        let left = self.previous_place(previous, left, node);
        let right = self.borrow(right);
        let next = Some(Operand::Copy(right.clone()));
        // `a >= b` asks what `b <= a` asks.
        let (inner, outer, lengths) = match operator {
            Operator::Less => (left, right, BinaryOperator::Less),
            Operator::LessEqual => (left, right, BinaryOperator::LessEqual),
            Operator::Greater => (right, left, BinaryOperator::Less),
            Operator::GreaterEqual => (right, left, BinaryOperator::LessEqual),
            _ => (left, right, BinaryOperator::Equal),
        };
        // The answer is worked out apart from `place`, which may be read by an operand.
        let found = Place::from(self.temporary(self.boolean_type(), node));
        self.set_boolean(&found, operator == Operator::NotEqual, node);
        let (small, large) = (
            self.length(&inner, ty, 0, node),
            self.length(&outer, ty, 0, node),
        );
        let fits = self.temporary(self.boolean_type(), node);
        let compared = Rvalue::Binary(lengths, small, large);
        self.assign(Place::from(fits), compared, node);
        let (test, end) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(fits)), (test, end), node);
        self.start(test);
        self.each_entry(&inner.clone(), node, &mut |builder, position| {
            let element = entry(inner.clone(), position, 0);
            let there = builder.lookup(&outer, &element, node);
            let present = builder.at_least_zero(there, node);
            let more = builder.new_block();
            builder.branch(present, (more, end), node);
            builder.start(more);
        });
        self.set_boolean(&found, operator != Operator::NotEqual, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
        self.assign(place, Rvalue::Use(Operand::Copy(found)), node);
        next
    }

    /// `left.isdisjoint(right)` into the `bool` at `place`: whether no element is in both sets.
    ///
    /// Cost: one lookup for each element of `left`, until one is in `right`.
    fn sets_apart(&mut self, place: Place, (left, right): (NodeId, NodeId), node: NodeId) {
        let (left, right) = (self.borrow(left), self.borrow(right));
        let apart = Place::from(self.temporary(self.boolean_type(), node));
        self.set_boolean(&apart, false, node);
        let end = self.new_block();
        self.each_entry(&left.clone(), node, &mut |builder, position| {
            let shared = builder.lookup(&right, &entry(left.clone(), position, 0), node);
            let present = builder.at_least_zero(shared, node);
            let more = builder.new_block();
            builder.branch(present, (end, more), node);
            builder.start(more);
        });
        self.set_boolean(&apart, true, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
        self.assign(place, Rvalue::Use(Operand::Copy(apart)), node);
    }

    /// Writes `value` into the `bool` at `place`.
    fn set_boolean(&mut self, place: &Place, value: bool, node: NodeId) {
        let constant = Constant {
            ty: self.boolean_type(),
            value: ConstantValue::Bool(value),
        };
        let written = Rvalue::Use(Operand::Constant(constant));
        self.assign(place.clone(), written, node);
    }

    /// Adds a copy of each element of the set at `from`, of type `ty`, to the set at `set`.
    fn add_all(&mut self, set: &Place, from: &Place, ty: Type<'db>, node: NodeId) {
        let Some(item) = ty.set_item(self.db) else {
            return self.unsupported(node, "this set");
        };
        self.each_entry(from, node, &mut |builder, position| {
            builder.add_copy(set, &entry(from.clone(), position, 0), item, node);
        });
    }

    /// Adds a copy of each element of the set at `sides.0` that is in the set at `sides.1`, or,
    /// unless `shared`, that is not, to the set at `set`, which holds none of them.
    fn add_those(
        &mut self,
        set: &Place,
        sides: (&Place, &Place),
        shared: bool,
        (ty, node): (Type<'db>, NodeId),
    ) {
        let Some(item) = ty.set_item(self.db) else {
            return self.unsupported(node, "this set");
        };
        self.each_entry(sides.0, node, &mut |builder, position| {
            let from = entry(sides.0.clone(), position, 0);
            let found = builder.lookup(sides.1, &from, node);
            builder.when_present(found, shared, node, &mut |builder| {
                builder.insert_copy(set, &from, item, node);
            });
        });
    }

    /// Adds a copy of the element at `from`, of type `item`, to the set at `set` unless it is
    /// there.
    fn add_copy(&mut self, set: &Place, from: &Place, item: Type<'db>, node: NodeId) {
        let position = self.lookup(set, from, node);
        self.when_present(position, false, node, &mut |builder| {
            builder.insert_copy(set, from, item, node);
        });
    }

    /// Adds a copy of the element at `from`, of type `item`, to the set at `set`, which does not
    /// hold it.
    fn insert_copy(&mut self, set: &Place, from: &Place, item: Type<'db>, node: NodeId) {
        let copy = self.key_copy(from.clone(), item, node);
        let owned = self.temporary(item, node);
        self.assign(Place::from(owned), Rvalue::Use(copy), node);
        self.insert(set, owned, node);
    }

    /// Moves the element in `owned` into the set at `set` unless it is there; it is dropped with
    /// the statement's temporaries otherwise.
    fn add_owned(&mut self, set: &Place, owned: Local, node: NodeId) {
        let position = self.lookup(set, &Place::from(owned), node);
        self.when_present(position, false, node, &mut |builder| {
            builder.insert(set, owned, node);
        });
    }

    /// Moves the element in `owned` into the set at `set`, which does not hold it.
    fn insert(&mut self, set: &Place, owned: Local, node: NodeId) {
        let position = Place::from(self.temporary(self.int_type(), node));
        let arguments = vec![
            Argument::InOut(set.clone()),
            Argument::Owned(Operand::Move(Place::from(owned))),
        ];
        self.builtin_call(Builtin::DictInsert, arguments, position, node);
    }

    /// Takes the element at `position` out of the set at `set` and drops it.
    fn remove_element(&mut self, set: &Place, position: Local, node: NodeId) {
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        self.remove(set, position, Place::from(nothing), node);
    }

    /// Runs `then` where `position`, what a lookup gave, is an entry's, or is none's unless
    /// `present`.
    fn when_present(
        &mut self,
        position: Local,
        present: bool,
        node: NodeId,
        then: &mut dyn FnMut(&mut Self),
    ) {
        let (inside, join) = (self.new_block(), self.new_block());
        let there = self.at_least_zero(position, node);
        let targets = if present {
            (inside, join)
        } else {
            (join, inside)
        };
        self.branch(there, targets, node);
        self.start(inside);
        then(self);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
    }
}

/// The operator that the set method `method` names, as in Python: `|` for `union`, and for
/// `update`, which changes the set where it is.
fn named_operator(method: &str) -> Option<Operator> {
    Some(match method {
        "union" | "update" => Operator::BitOr,
        "intersection" | "intersection_update" => Operator::BitAnd,
        "difference" | "difference_update" => Operator::Subtract,
        "symmetric_difference" | "symmetric_difference_update" => Operator::BitXor,
        "issubset" => Operator::LessEqual,
        "issuperset" => Operator::GreaterEqual,
        _ => return None,
    })
}

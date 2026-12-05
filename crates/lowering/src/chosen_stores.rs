//! Assigning to the elements or rows a mask or positions choose from an `Array` of rank 2 or
//! more (roadmap 1.14.18), by row 1.14.11's rule for a rank-1 array, as `NumPy` does:
//!
//! - `m[choice] = value` sets every chosen element to one value, computed first.
//! - `m[choice] = values` gives each chosen unit its own: an element, for a mask of `m`'s
//!   shape, whose `values` is a rank-1 array, or a row, for a rank-1 mask or positions, whose
//!   `values` has `m`'s rank and other lengths. `values` has one unit for each chosen unit, or
//!   one for all of them; any other count panics before anything is written.
//! - `m[choice] op= x` reads the chosen units into a new array, applies `op` to it as to any
//!   whole array, and writes the results back, so a row that repeats is changed once.
//!
//! The writes are plain loops over the choice, in the order a rank-1 store takes them: a
//! position that repeats keeps the last value written to it.

use crate::builder::Builder;
use crate::chosen_rows::Choice;
use mir::{BinaryOperator, Check, Constant, Local, Operand, Place, Projection, Rvalue};
use mir::{BinaryOperator::Equal, TerminatorKind};
use syntax::{NodeId, Role};
use types::{Type, TypeKind};

/// What a store writes into each chosen place.
enum Source<'db> {
    /// One value for all of them.
    One(Local),
    /// An array with a unit, an element or a row, for each chosen unit, read at the unit's
    /// number times `step`: 1, or 0 when the array holds one unit for all of them.
    Each(Place, Operand<'db>),
}

impl<'db> Builder<'db> {
    /// Whether the store target `target`, `m[choice]`, chooses from an array of rank 2 or more.
    pub(crate) fn is_chosen_of_rank(&self, target: NodeId) -> bool {
        self.tree
            .child(target, Role::Value)
            .is_some_and(|array| self.rank(self.ty(array)) > 1)
    }

    /// `m[choice] = value`, with `m` of rank 2 or more. A `value` that is an array is computed
    /// first, and copied when it is `m` itself or a view of it, so every element read is the
    /// one from before the store. Cost: one pass over the choice, plus one to count a mask
    /// when `value` is an array.
    pub(crate) fn chosen_store_of_rank(&mut self, target: NodeId, value: NodeId) {
        let (Some(array), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let ty = self.ty(array);
        let values_type = self.ty(value);
        if !self.is_array(values_type) {
            let element = self.element(ty);
            let stored = self.temporary(element, value);
            let operand = self.operand_as(value, element);
            self.assign(Place::from(stored), Rvalue::Use(operand), value);
            let destination = self.borrow(array);
            let choice = self.choice_of_rank(&destination, ty, index);
            return self.scatter(&destination, &choice, &Source::One(stored), target);
        }
        let mut values = self.borrow(value);
        let destination = self.borrow(array);
        if values.local == destination.local {
            values = self.array_copied(&values, values_type, value);
        }
        let choice = self.choice_of_rank(&destination, ty, index);
        let step = self.fitted(&choice, (&values, values_type), value);
        self.scatter(&destination, &choice, &Source::Each(values, step), target);
    }

    /// `m[choice] op= value`, with `m` of rank 2 or more and elements that are numbers. Cost:
    /// one allocation and three passes over the chosen elements.
    pub(crate) fn chosen_augmented_of_rank(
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
        let ty = self.ty(array);
        if !matches!(self.element(ty).kind(self.db), TypeKind::Primitive(_)) {
            let what = "in-place operators on chosen elements that are not numbers";
            return self.unsupported(statement, what);
        }
        let destination = self.borrow(array);
        let choice = self.choice_of_rank(&destination, ty, index);
        let gathered_type = self.ty(target);
        let gathered = self.temporary(gathered_type, statement);
        self.gather(gathered, &destination, &choice, statement);
        self.drop_later(gathered);
        let place = Place::from(gathered);
        self.augmented_array(place.clone(), gathered_type, operator, value, statement);
        let one = Operand::Constant(Constant::integer(self.int_type(), 1));
        self.scatter(&destination, &choice, &Source::Each(place, one), statement);
    }

    /// A new array of type `ty` with the lengths and elements of the array at `source`, dropped
    /// when the statement ends.
    fn array_copied(&mut self, source: &Place, ty: Type<'db>, node: NodeId) -> Place {
        let lengths: Vec<Operand<'db>> = (0..self.rank(ty))
            .map(|dimension| self.length(source, ty, dimension, node))
            .collect();
        let copy = self.temporary(ty, node);
        self.assign(
            Place::from(copy),
            Rvalue::NewArray(ty, lengths.clone()),
            node,
        );
        self.drop_later(copy);
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, at| {
            let from = source.clone().project(Projection::Index(at.to_vec()));
            let to = Place::from(copy).project(Projection::Index(at.to_vec()));
            builder.assign(to, Rvalue::Use(Operand::Copy(from)), node);
        });
        Place::from(copy)
    }

    /// Checks that the array `values` fits `choice`, and gives the step its units are read
    /// with: its first length is the number of units chosen, or 1, which all of them take,
    /// and a row's other lengths are the array's. Either panics before anything is written,
    /// naming the dimension, where `NumPy` raises `ValueError`.
    fn fitted(
        &mut self,
        choice: &Choice<'db>,
        (values, ty): (&Place, Type<'db>),
        node: NodeId,
    ) -> Operand<'db> {
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let count = if choice.masked {
            let count = self.held(int, Operand::Constant(Constant::integer(int, 0)), node);
            let covered = if choice.rows {
                &choice.lengths[..1]
            } else {
                &choice.lengths[..]
            };
            self.loop_nest(covered, &mut Vec::new(), node, &mut |builder, at| {
                builder.where_set(&choice.by, at, node, &mut |builder| {
                    builder.increment(count, node);
                });
            });
            Operand::Copy(Place::from(count))
        } else {
            choice.chosen.clone()
        };
        let given = self.length(values, ty, 0, node);
        let one = Operand::Constant(Constant::integer(int, 1));
        let (each, single) = (self.temporary(boolean, node), self.temporary(boolean, node));
        let compared = Rvalue::Binary(Equal, count.clone(), given.clone());
        self.assign(Place::from(each), compared, node);
        let compared = Rvalue::Binary(Equal, given.clone(), one);
        self.assign(Place::from(single), compared, node);
        let fits = self.temporary(boolean, node);
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let either = Rvalue::Binary(BinaryOperator::BitOr, copy(each), copy(single));
        self.assign(Place::from(fits), either, node);
        let check = Check::SameLength {
            dimension: 0,
            expected: count,
            found: given,
        };
        self.then(node, |target| TerminatorKind::Assert {
            condition: copy(fits),
            check,
            target,
        });
        if choice.rows {
            for (dimension, length) in (1_u32..).zip(&choice.lengths[1..]) {
                let found = self.length(values, ty, dimension, node);
                self.same_length(dimension, length.clone(), found, node);
            }
        }
        // One unit for all is read at 0, so its step is 0.
        let step = self.held(int, Operand::Constant(Constant::integer(int, 1)), node);
        let (zero, join) = (self.new_block(), self.new_block());
        self.branch(copy(single), (zero, join), node);
        self.start(zero);
        let nothing = Rvalue::Use(Operand::Constant(Constant::integer(int, 0)));
        self.assign(Place::from(step), nothing, node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
        Operand::Copy(Place::from(step))
    }

    /// Writes `source` into each element or row of the array at `destination` that `choice`
    /// makes, in the order a rank-1 store writes them.
    fn scatter(
        &mut self,
        destination: &Place,
        choice: &Choice<'db>,
        source: &Source<'db>,
        node: NodeId,
    ) {
        let int = self.int_type();
        let next = self.held(int, Operand::Constant(Constant::integer(int, 0)), node);
        let (lengths, by) = (&choice.lengths, &choice.by);
        if !choice.rows {
            self.loop_nest(lengths, &mut Vec::new(), node, &mut |builder, at| {
                builder.where_set(by, at, node, &mut |builder| {
                    let value = builder.unit_value(source, next, &[], node);
                    let to = destination.clone().project(Projection::Index(at.to_vec()));
                    builder.assign(to, value, node);
                    builder.increment(next, node);
                });
            });
        } else if choice.masked {
            self.loop_nest(&lengths[..1], &mut Vec::new(), node, &mut |builder, row| {
                let row = row[0];
                builder.where_set(by, &[row], node, &mut |builder| {
                    builder.write_row(destination, (row, next), source, &lengths[1..], node);
                    builder.increment(next, node);
                });
            });
        } else {
            let chosen = [choice.chosen.clone()];
            self.loop_nest(&chosen, &mut Vec::new(), node, &mut |builder, at| {
                let row = builder.chosen_position(by, at, &lengths[0], choice.index);
                builder.write_row(destination, (row, at[0]), source, &lengths[1..], node);
            });
        }
    }

    /// Writes unit `unit` of `source` into row `row` of the array at `destination`, whose
    /// lengths after the first are `rest`.
    fn write_row(
        &mut self,
        destination: &Place,
        (row, unit): (Local, Local),
        source: &Source<'db>,
        rest: &[Operand<'db>],
        node: NodeId,
    ) {
        self.loop_nest(rest, &mut Vec::new(), node, &mut |builder, inner| {
            let value = builder.unit_value(source, unit, inner, node);
            let mut at = vec![row];
            at.extend_from_slice(inner);
            let to = destination.clone().project(Projection::Index(at));
            builder.assign(to, value, node);
        });
    }

    /// The element of unit `unit` of `source` at `inner` within the unit: the one value, or
    /// the element of the values at the unit's number times their step, then `inner`.
    fn unit_value(
        &mut self,
        source: &Source<'db>,
        unit: Local,
        inner: &[Local],
        node: NodeId,
    ) -> Rvalue<'db> {
        match source {
            Source::One(value) => Rvalue::Use(Operand::Copy(Place::from(*value))),
            Source::Each(values, step) => {
                let at = self.temporary(self.int_type(), node);
                let unit = Operand::Copy(Place::from(unit));
                let product = Rvalue::Binary(BinaryOperator::Multiply, unit, step.clone());
                self.assign(Place::from(at), product, node);
                let mut index = vec![at];
                index.extend_from_slice(inner);
                Rvalue::Use(Operand::Copy(
                    values.clone().project(Projection::Index(index)),
                ))
            }
        }
    }
}

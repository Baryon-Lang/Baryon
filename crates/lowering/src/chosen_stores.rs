//! Assigning to the elements or rows a mask or positions choose from an `Array` of rank 2 or
//! more (roadmap 1.14.18), by row 1.14.11's rule for a rank-1 array, as `NumPy` does:
//!
//! - `m[choice] = value` sets every chosen element to one value, computed first.
//! - `m[choice] = values` gives each chosen unit its own: an element, for a mask of `m`'s
//!   shape, whose `values` is a rank-1 array, or a row, for a rank-1 mask or positions.
//!   `values` broadcasts over the chosen units as `NumPy`'s does (roadmap 1.14.20): its
//!   lengths line up with the last ones of the chosen units' shape, and each is that length
//!   or 1, so `m[rows] = row` writes one rank-1 `row` into every chosen row. Any other length
//!   panics before anything is written.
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
pub(crate) enum Source<'db> {
    /// One value for all of them.
    One(Local),
    /// An array of values that broadcasts over the chosen units, and one step for each of its
    /// dimensions: 1, or 0 where its length is 1 and so serves every position along it. Its
    /// dimensions are the last ones of the chosen units' shape.
    Each(Place, Vec<Operand<'db>>),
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
        let element = self.element(ty);
        if !self.is_stored_array(value, element) {
            let stored = self.temporary(element, value);
            let operand = self.operand_as(value, element);
            self.assign(Place::from(stored), Rvalue::Use(operand), value);
            let destination = self.borrow(array);
            let source = Source::One(stored);
            if self.chooses_beside(target) {
                let crossing = self.crossing(&destination, ty, index);
                return self.scatter_crossed(&destination, &crossing, &source, target);
            }
            let choice = self.choice_of_rank(&destination, ty, index);
            return self.scatter(&destination, &choice, &source, target);
        }
        let (mut values, values_type) = self.stored_values(value, target);
        let destination = self.borrow(array);
        if values.local == destination.local {
            values = self.array_copied(&values, values_type, value);
        }
        if self.chooses_beside(target) {
            let crossing = self.crossing(&destination, ty, index);
            let steps = self.broadcast_steps(&crossing.shape, (&values, values_type), value);
            let source = Source::Each(values, steps);
            return self.scatter_crossed(&destination, &crossing, &source, target);
        }
        let choice = self.choice_of_rank(&destination, ty, index);
        let steps = self.fitted(&choice, (&values, values_type), value);
        self.scatter(&destination, &choice, &Source::Each(values, steps), target);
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
        let gathered_type = self.ty(target);
        let gathered = self.temporary(gathered_type, statement);
        let one = Operand::Constant(Constant::integer(self.int_type(), 1));
        let steps = vec![one; self.rank(gathered_type) as usize];
        let source = Source::Each(Place::from(gathered), steps);
        if self.chooses_beside(target) {
            let crossing = self.crossing(&destination, ty, index);
            self.gather_crossed(gathered, &destination, &crossing, statement);
            self.drop_later(gathered);
            let place = Place::from(gathered);
            self.augmented_array(place, gathered_type, operator, value, statement);
            return self.scatter_crossed(&destination, &crossing, &source, statement);
        }
        let choice = self.choice_of_rank(&destination, ty, index);
        self.gather(gathered, &destination, &choice, statement);
        self.drop_later(gathered);
        let place = Place::from(gathered);
        self.augmented_array(place, gathered_type, operator, value, statement);
        self.scatter(&destination, &choice, &source, statement);
    }

    /// Whether the value `value` stored into a choice of an array of `element`s gives each
    /// chosen element its own: an array, or a `list` of numbers, nested or not, which is read
    /// as the array it would build, `a[mask] = [1.0, 2.0]` (roadmap 1.14.22). A value of the
    /// element type itself is one element, stored in each place, even when it is a `Fixed`
    /// array (roadmap 1.9.872): read as an array of elements, it was passed where the library
    /// takes an `Array`, which read its bytes as one.
    pub(crate) fn is_stored_array(&self, value: NodeId, element: Type<'db>) -> bool {
        let ty = self.ty(value);
        ty != element && (self.is_array(ty) || matches!(ty.kind(self.db), TypeKind::List(_)))
    }

    /// The array the value `value` of a store into the choice `target` gives, and its type:
    /// the array itself, borrowed, or, for a `list`, a new array built from it as
    /// `Array(value)` builds one and dropped when the statement ends.
    pub(crate) fn stored_values(&mut self, value: NodeId, target: NodeId) -> (Place, Type<'db>) {
        let mut ty = self.ty(value);
        let mut rank = 0;
        while let TypeKind::List(inner) = *ty.kind(self.db) {
            (ty, rank) = (inner, rank + 1);
        }
        if rank == 0 {
            return (self.borrow(value), ty);
        }
        let array = Type::new(self.db, TypeKind::Array { element: ty, rank });
        let built = self.temporary(array, value);
        // A list whose element can raise, `[[fail()]]`, is marked before it is built, so the
        // error drops the array already allocated for it (roadmap 1.9.1073, Neon's issue
        // #1475); any other is marked once built, as `build_temporary` does.
        let raises = self.raises_while_built(value);
        if raises {
            self.drop_later(built);
        }
        // `Array(value)` reads its type from the call; here `target` stands in for the call.
        self.retyped = Some((target, array));
        self.array_from_list(&Place::from(built), value, target);
        self.retyped = None;
        if !raises {
            self.drop_later(built);
        }
        (Place::from(built), array)
    }

    /// A new array of type `ty` with the lengths and elements of the array at `source`, dropped
    /// when the statement ends.
    pub(crate) fn array_copied(&mut self, source: &Place, ty: Type<'db>, node: NodeId) -> Place {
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

    /// Checks that the array `values` broadcasts over the units `choice` makes, and gives the
    /// step each of its dimensions is read with. Its lengths line up with the last ones of the
    /// chosen units' shape: the number chosen, then, for rows, the array's other lengths. Each
    /// must be that length or 1, or the store panics before anything is written, naming the
    /// dimension, where `NumPy` raises `ValueError`.
    fn fitted(
        &mut self,
        choice: &Choice<'db>,
        (values, ty): (&Place, Type<'db>),
        node: NodeId,
    ) -> Vec<Operand<'db>> {
        let int = self.int_type();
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
        let mut shape = vec![count];
        if choice.rows {
            shape.extend_from_slice(&choice.lengths[1..]);
        }
        self.broadcast_steps(&shape, (values, ty), node)
    }

    /// Checks that the array `values` of type `ty` broadcasts over `shape`, its lengths lined up
    /// with the last ones, and gives the step each of its dimensions is read with.
    pub(crate) fn broadcast_steps(
        &mut self,
        shape: &[Operand<'db>],
        (values, ty): (&Place, Type<'db>),
        node: NodeId,
    ) -> Vec<Operand<'db>> {
        let skipped = shape.len().saturating_sub(self.rank(ty) as usize);
        (0_u32..)
            .zip(&shape[skipped..])
            .map(|(dimension, expected)| {
                let found = self.length(values, ty, dimension, node);
                let shown = dimension.saturating_add(u32::try_from(skipped).unwrap_or(0));
                self.broadcast_step(shown, expected.clone(), found, node)
            })
            .collect()
    }

    /// Checks that `found`, a length of the values, is `expected`, the chosen units' length in
    /// dimension `dimension`, or 1, and gives the step the values are read with along it: 0
    /// for a length of 1, which serves every position, and 1 otherwise.
    pub(crate) fn broadcast_step(
        &mut self,
        dimension: u32,
        expected: Operand<'db>,
        found: Operand<'db>,
        node: NodeId,
    ) -> Operand<'db> {
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let one = Operand::Constant(Constant::integer(int, 1));
        let (each, single) = (self.temporary(boolean, node), self.temporary(boolean, node));
        let compared = Rvalue::Binary(Equal, expected.clone(), found.clone());
        self.assign(Place::from(each), compared, node);
        let compared = Rvalue::Binary(Equal, found.clone(), one.clone());
        self.assign(Place::from(single), compared, node);
        let fits = self.temporary(boolean, node);
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let either = Rvalue::Binary(BinaryOperator::BitOr, copy(each), copy(single));
        self.assign(Place::from(fits), either, node);
        let check = Check::SameLength {
            dimension,
            expected,
            found,
        };
        self.then(node, |target| TerminatorKind::Assert {
            condition: copy(fits),
            check,
            target,
        });
        let step = self.held(int, one, node);
        let (zero, join) = (self.new_block(), self.new_block());
        self.branch(copy(single), (zero, join), node);
        self.start(zero);
        let nothing = Rvalue::Use(Operand::Constant(Constant::integer(int, 0)));
        self.assign(Place::from(step), nothing, node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
        copy(step)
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
    /// the element of the values whose position in each dimension is that of the unit, then
    /// `inner`, that the dimension lines up with, times the dimension's step.
    pub(crate) fn unit_value(
        &mut self,
        source: &Source<'db>,
        unit: Local,
        inner: &[Local],
        node: NodeId,
    ) -> Rvalue<'db> {
        match source {
            Source::One(value) => Rvalue::Use(Operand::Copy(Place::from(*value))),
            Source::Each(values, steps) => {
                let mut at = vec![unit];
                at.extend_from_slice(inner);
                let skipped = at.len().saturating_sub(steps.len());
                let index = at[skipped..]
                    .iter()
                    .zip(steps)
                    .map(|(&position, step)| {
                        let read = self.temporary(self.int_type(), node);
                        let position = Operand::Copy(Place::from(position));
                        let product =
                            Rvalue::Binary(BinaryOperator::Multiply, position, step.clone());
                        self.assign(Place::from(read), product, node);
                        read
                    })
                    .collect();
                Rvalue::Use(Operand::Copy(
                    values.clone().project(Projection::Index(index)),
                ))
            }
        }
    }
}

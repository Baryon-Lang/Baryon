//! Star targets, `first, *rest = items` (language reference, "Syntax"): the value goes into a tuple
//! with one field for each name, the starred one a new list, which then unpacks as any other.
//!
//! Items of a copy type are read, and the value stays usable. Items that own memory move out of
//! a list: those around the star are taken out, and the list itself, with what is left, becomes
//! the starred name's, so nothing is copied.

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Check, Constant, Local, Operand, Place, Projection, Rvalue,
    TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// The position of the name with a star among `names`, the targets of an assignment.
    pub(crate) fn star_among(&self, names: &[NodeId]) -> Option<usize> {
        names
            .iter()
            .position(|&name| self.tree.kind(name) == SyntaxKind::Starred)
    }

    /// Assigns each field of the tuple at `source`, of type `ty`, to its target in `names`, from
    /// left to right, one of which has a star.
    pub(crate) fn assign_fields(&mut self, names: &[NodeId], source: &Place, ty: Type<'db>) {
        let TypeKind::Tuple(items) = ty.kind(self.db) else {
            return;
        };
        for ((&name, field), &item) in names.iter().zip(0u32..).zip(items) {
            let target = match self.tree.kind(name) {
                SyntaxKind::Starred => self.tree.child(name, Role::Value).unwrap_or(name),
                _ => name,
            };
            let part = source.clone().project(Projection::Field(field));
            self.assign_part(target, part, item);
            self.drop_unused(target);
        }
    }

    /// The value at `source`, of type `ty`, as a tuple with a field for each of the `count` names
    /// of `targets`, that at `star` a list of what the others leave, and the tuple's type. The
    /// scope around it drops the tuple.
    ///
    /// Cost: for items of a copy type, one pass over those under the star and their new list. For
    /// others, one pass over the list for each name before the star.
    pub(crate) fn around_star(
        &mut self,
        targets: NodeId,
        source: &Place,
        ty: Type<'db>,
        (star, count): (usize, usize),
    ) -> Option<(Local, Type<'db>)> {
        let after = count - star - 1;
        let (fields, items) = if let TypeKind::Tuple(items) = ty.kind(self.db) {
            self.split_tuple(targets, source, items, (star, after))?
        } else if let Some(element) = self.counted_element(ty) {
            let mut fields = if self.is_copy(element) {
                self.read_around(targets, source, (ty, element), (star, after))
            } else {
                self.move_around(targets, source, (ty, element), (star, after))
            };
            let list = Type::new(self.db, TypeKind::List(element));
            let mut items = vec![element; count];
            items[star] = list;
            fields.truncate(count);
            (fields, items)
        } else {
            self.unsupported(targets, "a star target for a value of this type");
            return None;
        };
        let whole = Type::new(self.db, TypeKind::Tuple(items));
        let taken = self.temporary(whole, targets);
        self.assign(
            Place::from(taken),
            Rvalue::Aggregate(whole, fields),
            targets,
        );
        self.drop_later(taken);
        Some((taken, whole))
    }

    /// The fields of a tuple of `items` at `source`, with a list of those between the first `star`
    /// and the last `after`, and their types.
    fn split_tuple(
        &mut self,
        targets: NodeId,
        source: &Place,
        items: &[Type<'db>],
        (star, after): (usize, usize),
    ) -> Option<(Vec<Operand<'db>>, Vec<Type<'db>>)> {
        let end = items.len().checked_sub(after)?;
        let element = *items.get(star..end)?.first()?;
        let mut fields: Vec<Operand<'db>> = (0u32..)
            .zip(items)
            .map(|(field, &item)| {
                let part = source.clone().project(Projection::Field(field));
                self.take(part, item)
            })
            .collect();
        let under: Vec<Operand<'db>> = fields.drain(star..end).collect();
        let list = Type::new(self.db, TypeKind::List(element));
        let rest = Place::from(self.temporary(list, targets));
        self.assign(rest.clone(), Rvalue::Aggregate(list, under), targets);
        fields.insert(star, Operand::Move(rest));
        let types = [&items[..star], &[list], &items[end..]].concat();
        Some((fields, types))
    }

    /// Copies of the items of the list or array at `source`, of type `ty`: the first `star`, a list
    /// of those between, empty when its name is `_`, which nothing reads, and the last `after`.
    fn read_around(
        &mut self,
        targets: NodeId,
        source: &Place,
        (ty, element): (Type<'db>, Type<'db>),
        (star, after): (usize, usize),
    ) -> Vec<Operand<'db>> {
        let length = self.checked_length(targets, source, ty, star + after);
        let int = self.int_type();
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let number = |count: usize| {
            Operand::Constant(Constant::integer(
                int,
                i128::try_from(count).unwrap_or(i128::MAX),
            ))
        };
        let mut fields: Vec<Operand<'db>> = (0u64..)
            .take(star)
            .map(|position| Operand::Copy(self.element_at(source, position, targets)))
            .collect();
        let list = Type::new(self.db, TypeKind::List(element));
        let rest = Place::from(self.temporary(list, targets));
        self.assign(rest.clone(), Rvalue::Aggregate(list, Vec::new()), targets);
        let named = self
            .tree
            .children_with(targets, Role::Item)
            .nth(star)
            .and_then(|name| self.tree.child(name, Role::Value));
        if named.is_some_and(|name| self.text_of(name) != "_") {
            let around = number(star + after);
            let under = self.computed(BinaryOperator::Subtract, copy(length), around, targets);
            self.loop_nest(
                &[copy(under)],
                &mut Vec::new(),
                targets,
                &mut |builder, done| {
                    let index =
                        builder.computed(BinaryOperator::Add, number(star), copy(done[0]), targets);
                    let from = source.clone().project(Projection::Index(vec![index]));
                    builder.append_copy(&rest, from, list, targets);
                },
            );
        }
        fields.push(Operand::Move(rest));
        for back in (1..=after).rev() {
            let index = self.computed(
                BinaryOperator::Subtract,
                copy(length),
                number(back),
                targets,
            );
            let from = source.clone().project(Projection::Index(vec![index]));
            fields.push(Operand::Copy(from));
        }
        fields
    }

    /// The items of the list at `source`, of type `ty`, moved out of it: the first `star`, the list
    /// itself with those between, and the last `after`.
    fn move_around(
        &mut self,
        targets: NodeId,
        source: &Place,
        (ty, element): (Type<'db>, Type<'db>),
        (star, after): (usize, usize),
    ) -> Vec<Operand<'db>> {
        self.checked_length(targets, source, ty, star + after);
        let mut ends = Vec::new();
        for _ in 0..after {
            let popped = Place::from(self.temporary(element, targets));
            let list = vec![Argument::InOut(source.clone())];
            self.builtin_call(Builtin::Pop, list, popped.clone(), targets);
            ends.push(Operand::Move(popped));
        }
        let mut fields = Vec::new();
        for _ in 0..star {
            let first = Place::from(self.temporary(element, targets));
            let zero = Operand::Constant(Constant::integer(self.int_type(), 0));
            let position = self.held(self.int_type(), zero, targets);
            self.take_out(
                first.clone(),
                source.clone(),
                (ty, element),
                position,
                targets,
            );
            fields.push(Operand::Move(first));
        }
        fields.push(self.take(source.clone(), ty));
        fields.extend(ends.into_iter().rev());
        fields
    }

    /// The length of the list or array at `source`, of type `ty`, once it is known to hold at least
    /// `least` items; otherwise the program stops with both counts.
    fn checked_length(
        &mut self,
        targets: NodeId,
        source: &Place,
        ty: Type<'db>,
        least: usize,
    ) -> Local {
        let int = self.int_type();
        let found = self.length(source, ty, 0, targets);
        let length = self.held(int, found, targets);
        let wanted = Constant::integer(int, i128::try_from(least).unwrap_or(i128::MAX));
        let enough = self.compare_locals(
            BinaryOperator::GreaterEqual,
            length,
            Some(Operand::Constant(wanted)),
            targets,
        );
        self.then(targets, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(enough)),
            check: Check::UnpackLength {
                expected: u32::try_from(least).unwrap_or(u32::MAX),
                found: Operand::Copy(Place::from(length)),
            },
            target,
        });
        length
    }
}

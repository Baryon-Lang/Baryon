//! Slices of lists (language reference, "Lists"): `xs[i:j:k]` copies part of a list into a new
//! one, `xs[i:j] = ys` replaces part of one, so the list may grow or shrink, and
//! `xs[::2] = ys` writes over the elements the slice takes, in place.
//!
//! The range follows the rules of an array slice (the `slices` module). The elements copied are
//! copy types and `str`s, whose text is copied. The checker refuses a slice of other elements
//! (roadmap 1.7.83), so one reaches here only in a generic function's instance, which is not
//! lowered.

use crate::builder::Builder;
use mir::{
    BinaryOperator, Check, Constant, Local, Operand, Place, Projection, Rvalue, SliceIndex,
    StatementKind, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `xs[i:j:k]` names a slice of a list: a subscript of a list by one slice.
    pub(crate) fn is_list_slice(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Subscript
            && self
                .tree
                .child(node, Role::Index)
                .is_some_and(|index| self.takes_range(index))
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| matches!(self.ty(value).kind(self.db), TypeKind::List(_)))
    }

    /// The list slice `node`, `xs[i:j:k]`, into `place`: a new list holding a copy of each
    /// element the range takes, in order, as Python's list slice is a new list. The range
    /// follows the rules of an array slice: the defaults, a negative literal counted from the
    /// end, a negative step walking backwards, and a panic for a bound outside the list.
    ///
    /// Cost: one pass over the elements taken, with the appends that grow the new list.
    pub(crate) fn list_slice(&mut self, place: &Place, node: NodeId) {
        let (Some(list), Some(slice)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Index),
        ) else {
            return;
        };
        let ty = self.ty(list);
        if !self.copyable_elements(ty, "a slice", node) {
            return;
        }
        let source = self.borrow(list);
        let SliceIndex::Range {
            start,
            length,
            step,
        } = self.slice_range(&source, ty, 0, slice)
        else {
            return;
        };
        self.assign(place.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        self.loop_nest(
            &[Operand::Copy(Place::from(length))],
            &mut Vec::new(),
            node,
            &mut |builder, indices| {
                let index = builder.stepped_index(start, step, indices[0], node);
                let from = source.clone().project(Projection::Index(vec![index]));
                builder.append_copy(place, from, ty, node);
            },
        );
    }

    /// `xs[i:j] = values`, the assignment into the list slice `target`: the elements in the
    /// range are replaced by copies of those of `values`, a list of the same type, which may be
    /// longer or shorter, so the list grows or shrinks as Python's does. The range follows the
    /// rules of a list slice read, [`Self::list_slice`]; an empty one, such as `xs[2:2]`,
    /// inserts at its start. A slice with a step, `xs[::2] = values`, keeps the list's length
    /// ([`Self::stepped_slice_store`]). A step of one is no step, as in Python, also when it is
    /// known only at run time.
    pub(crate) fn list_slice_store(&mut self, target: NodeId, values: NodeId) {
        let (Some(list), Some(slice)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let ty = self.ty(list);
        let Some(element) = self.list_element(ty, target) else {
            return;
        };
        if !self.is_copy(element) && !matches!(element.kind(self.db), TypeKind::Str) {
            let element = element.display(self.db);
            let what = format!("assigning into a slice of a list of `{element}`");
            return self.unsupported(target, &what);
        }
        let source = self.borrow(values);
        let Some(destination) = self.changed_place(list) else {
            return;
        };
        let SliceIndex::Range {
            start,
            length,
            step,
        } = self.slice_range(&destination, ty, 0, slice)
        else {
            return;
        };
        // The step of a `slice` value is known only at run time.
        let constant = if self.tree.kind(slice) == SyntaxKind::Slice {
            let written = self.tree.child(slice, Role::Step);
            written.map_or(Some(1), |node| self.signed_constant(node))
        } else {
            None
        };
        let lists = (&destination, &source);
        match constant {
            Some(1) => self.plain_slice_store(lists, (start, length), ty, target),
            Some(_) => self.stepped_slice_store(lists, (start, length, step), ty, (target, values)),
            None => {
                let one = Operand::Constant(Constant::integer(self.int_type(), 1));
                let plain = self.compare_locals(BinaryOperator::Equal, step, Some(one), target);
                let (whole, spaced, join) = (self.new_block(), self.new_block(), self.new_block());
                self.branch(Operand::Copy(Place::from(plain)), (whole, spaced), target);
                self.start(whole);
                self.plain_slice_store(lists, (start, length), ty, target);
                self.jump(&mut Some(join), target);
                self.start(spaced);
                self.stepped_slice_store(lists, (start, length, step), ty, (target, values));
                self.jump(&mut Some(join), target);
                self.start(join);
            }
        }
    }

    /// Replaces the `length` elements from `start` of the list `destination`, of type `ty`, with
    /// copies of all those of the list `source`, as `xs[i:j] = values` does.
    ///
    /// The new contents are built in a new list, from the elements before the range, the
    /// values, and the elements after it, which then replaces the old one, dropping it. Reading
    /// everything before writing anything makes `xs[1:2] = xs` correct.
    ///
    /// Cost: one pass over the list and the values, with the appends that grow the new list.
    fn plain_slice_store(
        &mut self,
        (destination, source): (&Place, &Place),
        (start, length): (Local, Local),
        ty: Type<'db>,
        target: NodeId,
    ) {
        let int = self.int_type();
        let copy = |local: Local| Operand::Copy(Place::from(local));
        // The first index after the range, and how many elements follow it.
        let (after, rest) = (self.temporary(int, target), self.temporary(int, target));
        let end = Rvalue::Binary(BinaryOperator::Add, copy(start), copy(length));
        self.assign(Place::from(after), end, target);
        let total = self.length(destination, ty, 0, target);
        let remaining = Rvalue::Binary(BinaryOperator::Subtract, total, copy(after));
        self.assign(Place::from(rest), remaining, target);
        let count = self.length(source, ty, 0, target);
        let result = self.temporary(ty, target);
        self.assign(
            Place::from(result),
            Rvalue::Aggregate(ty, Vec::new()),
            target,
        );
        let parts = [
            (destination.clone(), None, copy(start)),
            (source.clone(), None, count),
            (destination.clone(), Some(after), copy(rest)),
        ];
        for (from, offset, count) in parts {
            self.loop_nest(
                &[count],
                &mut Vec::new(),
                target,
                &mut |builder, indices| {
                    let index = match offset {
                        Some(offset) => {
                            let index = builder.temporary(int, target);
                            let at =
                                Rvalue::Binary(BinaryOperator::Add, copy(indices[0]), copy(offset));
                            builder.assign(Place::from(index), at, target);
                            index
                        }
                        None => indices[0],
                    };
                    let element = from.clone().project(Projection::Index(vec![index]));
                    builder.append_copy(&Place::from(result), element, ty, target);
                },
            );
        }
        self.replace(
            destination.clone(),
            Operand::Move(Place::from(result)),
            target,
        );
    }

    /// Replaces the `length` elements at `start`, `start + step` and so on of the list
    /// `destination`, of type `ty`, with copies of those of the list `source`, as
    /// `xs[::2] = values` does. Panics when `source` has another length, where Python raises a
    /// `ValueError`: elements between the ones taken could not move.
    ///
    /// A list assigned to a slice of itself, `xs[::-1] = xs`, is copied first, so every element
    /// is read before one is written.
    ///
    /// Cost: one pass over the values, in place.
    fn stepped_slice_store(
        &mut self,
        (destination, source): (&Place, &Place),
        (start, length, step): (Local, Local, Local),
        ty: Type<'db>,
        (target, values): (NodeId, NodeId),
    ) {
        let Some(element) = self.list_element(ty, target) else {
            return;
        };
        let int = self.int_type();
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let count = self.temporary(int, target);
        let found = self.length(source, ty, 0, target);
        self.assign(Place::from(count), Rvalue::Use(found), target);
        let same = self.compare_locals(BinaryOperator::Equal, count, Some(copy(length)), target);
        self.then(target, |next| TerminatorKind::Assert {
            condition: copy(same),
            check: Check::SteppedSliceLength {
                expected: copy(length),
                found: copy(count),
            },
            target: next,
        });
        // A conditional expression, or a part of one, may lend the list assigned into.
        let shares = source.local == destination.local
            || self.body.lent.contains(&source.local)
            || self.tree.kind(values) == SyntaxKind::Conditional;
        let copied = shares.then(|| {
            let whole = Place::from(self.temporary(ty, target));
            self.assign(whole.clone(), Rvalue::Aggregate(ty, Vec::new()), target);
            self.loop_nest(
                &[copy(count)],
                &mut Vec::new(),
                target,
                &mut |builder, at| {
                    let from = source.clone().project(Projection::Index(at.to_vec()));
                    builder.append_copy(&whole, from, ty, target);
                },
            );
            whole
        });
        let source = copied.as_ref().unwrap_or(source);
        self.loop_nest(
            &[copy(count)],
            &mut Vec::new(),
            target,
            &mut |builder, at| {
                let index = builder.stepped_index(start, step, at[0], target);
                let from = source.clone().project(Projection::Index(at.to_vec()));
                let value = builder.element_copy(from, element, target);
                let to = destination.clone().project(Projection::Index(vec![index]));
                if builder.is_copy(element) {
                    builder.assign(to, Rvalue::Use(value), target);
                } else {
                    builder.replace(to, value, target);
                }
            },
        );
        if let Some(copied) = copied {
            self.push(StatementKind::Drop(copied), target);
        }
    }

    /// The index `start + at * step` of the element a slice takes at position `at`, into a new
    /// `int` local. It is inside the list, so nothing overflows.
    fn stepped_index(&mut self, start: Local, step: Local, at: Local, node: NodeId) -> Local {
        let int = self.int_type();
        let offset = self.binary_locals(BinaryOperator::Multiply, (at, step), int, node);
        self.binary_locals(BinaryOperator::Add, (offset, start), int, node)
    }
}

//! Parts of a tuple read as new values (language reference, "Tuples", roadmap 1.9.2257): the item
//! `t[i]` at a position known only when the program runs, and the slice `t[1:]`. A slice is a tuple
//! with the types of the items the range takes, so the numbers of the range must be known when the
//! program is built. The item `t[0]` at a constant position is the `indices` module's.

use super::Body;
use super::dicts::copies_out;
use syntax::{NodeId, Role};
use types::{Primitive, Type, TypeKind, Value};

impl<'db> Body<'db> {
    /// The type of the item `node` of a tuple of `items`, whose position `index` is known only
    /// when the program runs: the one type that all the items have. The item is copied, so it must
    /// be of a type that copies without being asked.
    pub(super) fn tuple_item_at_run_time(
        &mut self,
        node: NodeId,
        items: &[Type<'db>],
        index: NodeId,
    ) -> Type<'db> {
        // An index of the wrong type has had its error.
        if !self.is_integer_value(index) {
            return self.lowerer.unknown();
        }
        let Some(&first) = items.first() else {
            return self.lowerer.error(
                index,
                "an empty tuple holds no items",
                "nothing to read",
                None,
            );
        };
        if items.iter().any(|&item| item != first)
            || matches!(first.kind(self.db), TypeKind::Unpacked(_))
        {
            return self.lowerer.error(
                index,
                "an item of a tuple of several types needs a position written out",
                "known only when the program runs",
                Some("write the number, `t[0]`, or unpack the tuple: `a, b = t`"),
            );
        }
        if !copies_out(self.db, first) {
            let message = format!(
                "`{}` would copy an item of type `{}`, which owns memory",
                self.tree.text(node, self.text),
                self.show(first)
            );
            let hint = "keep the items in a list, whose items are read in place: `[a, b]`";
            return self
                .lowerer
                .error(node, &message, "not copied unasked", Some(hint));
        }
        self.copied_items.insert(node);
        first
    }

    /// Whether the checked expression `node` is an integer.
    fn is_integer_value(&self, node: NodeId) -> bool {
        self.typed.expression(node).is_some_and(|ty| {
            matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Integer(_)))
        })
    }

    /// The type of the slice `node` of a tuple of `items`, `slice` being its range `i:j:k`. The
    /// items are copied, so they must be of types that copy without being asked. As for a list, a
    /// number of the range that lies past either end is an error.
    pub(super) fn tuple_sliced(
        &mut self,
        node: NodeId,
        items: &[Type<'db>],
        slice: NodeId,
    ) -> Type<'db> {
        if items
            .iter()
            .any(|item| matches!(item.kind(self.db), TypeKind::Unpacked(_)))
        {
            return self.lowerer.error(
                node,
                "a tuple with an unpacked part cannot be sliced",
                "its length is known only at each call",
                Some("take the items as parameters of their own"),
            );
        }
        let Some(positions) = self.positions_taken(slice, items.len()) else {
            return self.lowerer.unknown();
        };
        let taken: Vec<Type<'db>> = positions.into_iter().map(|at| items[at]).collect();
        if let Some(&item) = taken.iter().find(|&&item| !copies_out(self.db, item)) {
            let message = format!(
                "a slice of a tuple would copy an item of type `{}`, which owns memory",
                self.show(item)
            );
            let hint = "unpack the tuple, and write the new one out: `a, b, c = t`, then `(b, c)`";
            return self
                .lowerer
                .error(node, &message, "not copied unasked", Some(hint));
        }
        self.copied_items.insert(node);
        Type::new(self.db, TypeKind::Tuple(taken))
    }

    /// The positions that `slice`, `i:j:k`, takes from `count` items, in order; `None` after the
    /// error for a number that is not known or that lies past either end.
    fn positions_taken(&mut self, slice: NodeId, count: usize) -> Option<Vec<usize>> {
        let length = i128::try_from(count).ok()?;
        let stride = self.range_number(slice, Role::Step)?.unwrap_or(1);
        if stride == 0 {
            self.lowerer.error(
                slice,
                "the step of a slice cannot be 0",
                "a step of 0",
                None,
            );
            return None;
        }
        let mut bounds = [None; 2];
        for (bound, role) in bounds.iter_mut().zip([Role::Lower, Role::Upper]) {
            let Some(written) = self.range_number(slice, role)? else {
                continue;
            };
            if !(-length..=length).contains(&written) {
                let plural = if count == 1 { "" } else { "s" };
                let label = format!("the tuple holds {count} item{plural}");
                self.lowerer.error(
                    self.tree.child(slice, role)?,
                    "a slice of a tuple reaches past its end",
                    &label,
                    None,
                );
                return None;
            }
            *bound = Some(if written < 0 {
                length + written
            } else {
                written
            });
        }
        let (first, end) = if stride > 0 {
            (0, length)
        } else {
            (length - 1, -1)
        };
        let [start, stop] = bounds;
        // Backwards, `t[3::-1]` of three items starts at the last one, as in Python.
        let start = start.map_or(
            first,
            |start| {
                if stride < 0 { start.min(first) } else { start }
            },
        );
        let stop = stop.unwrap_or(end);
        let mut positions = Vec::new();
        let mut at = start;
        while (stride > 0 && at < stop) || (stride < 0 && at > stop) {
            positions.push(usize::try_from(at).ok()?);
            at = at.saturating_add(stride);
        }
        Some(positions)
    }

    /// The number that `slice` has at `role`, or `Some(None)` where it leaves it out. `None` after
    /// the error for one that is only known when the program runs.
    #[expect(
        clippy::option_option,
        reason = "a number left out differs from one that is not known"
    )]
    fn range_number(&mut self, slice: NodeId, role: Role) -> Option<Option<i128>> {
        let Some(number) = self.tree.child(slice, role) else {
            return Some(None);
        };
        if let Some(Value::Integer(value)) = self.lowerer.evaluate_quietly(number) {
            return Some(Some(value.into()));
        }
        // A value of the wrong type has had its error from the check of the index.
        if self.is_integer_value(number) {
            self.lowerer.error(
                number,
                "a slice of a tuple takes numbers known when the program is built",
                "the number of items is part of the type",
                Some("write the number, `t[1:]`, or use a list, whose length may change"),
            );
        }
        None
    }
}

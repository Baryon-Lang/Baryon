//! `enumerate` of what a loop goes through one value after another: a `dict` or one of its views,
//! a file, and an iterator class, `for i, (key, value) in enumerate(d.items()):`.
//!
//! `enumerate`, `zip` and `reversed` read a sequence by position, which these have none of (the
//! `collections` module). `enumerate` alone needs no position: the loop goes over the `dict` or
//! the file as it does without `enumerate`, with a count beside it. That is what lowering writes
//! when the loop's target takes the two apart, `for i, line in enumerate(file):`, so nothing is
//! ever made of the pair. A target that keeps the pair, and `enumerate` inside `zip`, are still
//! errors that say what to write.

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};
use types::{StandardType, TypeKind};

impl Body<'_> {
    /// The sequence of `enumerate(sequence)`, the iterator `iterator` of the loop or
    /// comprehension clause `statement`, when the loop goes over it alone with a count beside
    /// it. `None` for any other iterator. The sequence has been typed already.
    pub(super) fn numbered_sequence(&self, statement: NodeId, iterator: NodeId) -> Option<NodeId> {
        if self.tree.child(statement, Role::Iterator) != Some(iterator)
            || !self.calls_builtin(iterator, "enumerate")
        {
            return None;
        }
        let arguments = self.arguments(iterator);
        let (&sequence, starts) = arguments.positional.split_first()?;
        // The count starts before the sequence is computed, so a start that does more than read a
        // value would run too early.
        let plain = |&start: &NodeId| {
            matches!(
                self.tree.kind(start),
                SyntaxKind::Integer | SyntaxKind::Name
            )
        };
        let keywords = arguments.keywords.iter().map(|&(_, value)| value);
        if !starts
            .iter()
            .copied()
            .chain(keywords)
            .all(|start| plain(&start))
        {
            return None;
        }
        let target = self.tree.child(statement, Role::Target)?;
        let parts: Vec<NodeId> = self.tree.children_with(target, Role::Item).collect();
        let [count, _] = parts.as_slice() else {
            return None;
        };
        if !matches!(self.tree.kind(target), SyntaxKind::Tuple | SyntaxKind::List)
            || self.tree.kind(*count) != SyntaxKind::Name
            || self.stores_into_place(target)
        {
            return None;
        }
        self.goes_one_by_one(sequence).then_some(sequence)
    }

    /// Whether a loop over `sequence` steps from one value to the next, with no position to read
    /// each at: a `dict`, one of its views, a file, or an iterator class.
    fn goes_one_by_one(&self, sequence: NodeId) -> bool {
        self.dict_view_receiver(sequence).is_some()
            || self.typed.expression(sequence).is_some_and(|ty| {
                matches!(
                    ty.kind(self.db),
                    TypeKind::Dict { .. } | TypeKind::Standard(StandardType::File)
                ) || self.iterator_class(ty)
            })
    }
}

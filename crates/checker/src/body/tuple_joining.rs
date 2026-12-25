//! Joining and repeating tuples, `(1, "a") + (2,)` and `(0,) * 3` (language reference, "Tuples",
//! roadmap 1.9.2253). The result is a tuple with the types of all the items, so how often one is
//! repeated must be written out.

use super::Body;
use super::dicts::copies_out;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Type, TypeKind};

/// The most items a repeated tuple may have: each is a field of its type.
const MOST_ITEMS: usize = 256;

impl<'db> Body<'db> {
    /// The type of `left operator right` at `node` where it joins two tuples or repeats one. The
    /// items are copied, so they must be of types that copy without being asked. `None` for any
    /// other operation, which other rules judge.
    pub(super) fn tuples_joined(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        let items = match (operator, left.kind(self.db), right.kind(self.db)) {
            (Operator::Add, TypeKind::Tuple(first), TypeKind::Tuple(second)) => {
                [first.as_slice(), second].concat()
            }
            (Operator::Multiply, TypeKind::Tuple(items), _) if self.is_count(right) => {
                // The number of `t *= 1` is the statement's value.
                let count = self
                    .tree
                    .child(node, Role::Right)
                    .or_else(|| self.tree.child(node, Role::Value));
                self.repeated_items(node, items, count)
            }
            (Operator::Multiply, _, TypeKind::Tuple(items)) if self.is_count(left) => {
                let count = self.tree.child(node, Role::Left);
                self.repeated_items(node, items, count)
            }
            _ => return None,
        };
        if let Some(&item) = items.iter().find(|&&item| !copies_out(self.db, item)) {
            let message = format!(
                "`{}` of tuples would copy an item of type `{}`, which owns memory",
                operator.symbol(),
                self.show(item)
            );
            let hint = "unpack the tuples, and write the new one out: `a, b = pair`, then \
                        `(a, b, c)`";
            return Some(
                self.lowerer
                    .error(node, &message, "not copied unasked", Some(hint)),
            );
        }
        Some(Type::new(self.db, TypeKind::Tuple(items)))
    }

    /// `items`, those of a tuple, as often as the number `count` says, or no items after the error
    /// for one that is not written out: the type of the result depends on it.
    fn repeated_items(
        &mut self,
        node: NodeId,
        items: &[Type<'db>],
        count: Option<NodeId>,
    ) -> Vec<Type<'db>> {
        let times = count
            .filter(|&count| self.tree.kind(count) == SyntaxKind::Integer)
            .and_then(|count| self.tree.text(count, self.text).parse::<usize>().ok())
            .filter(|times| times.saturating_mul(items.len()) <= MOST_ITEMS);
        if let Some(times) = times {
            return items.repeat(times);
        }
        self.lowerer.error(
            node,
            "a tuple is repeated a small number of times, written out",
            "the number of items is part of the type",
            Some("write the number, `(0, 0) * 3`, or repeat a list: `[0, 0] * n`"),
        );
        Vec::new()
    }
}

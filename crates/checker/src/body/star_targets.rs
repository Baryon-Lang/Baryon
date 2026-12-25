//! Star targets, `first, *rest = items`: the names around the star take an item each, and the
//! starred one a new list of the items between them, as in Python.

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether one of `targets`, the names a value is unpacked into, has a star.
    pub(super) fn has_star(&self, targets: &[NodeId]) -> bool {
        targets
            .iter()
            .any(|&target| self.tree.kind(target) == SyntaxKind::Starred)
    }

    /// Binds the parts of a value of type `ty` to `targets`, the names in `whole`, one of which has
    /// a star. The value is a list or a rank-1 array, whose length is checked when the program
    /// runs, or a tuple whose items under the star share one type.
    /// `alone` says that `whole` is the target of an assignment: a loop, whose items stay in what
    /// it reads, has no star targets yet, and nor do names inside others.
    pub(super) fn bind_starred(
        &mut self,
        whole: NodeId,
        targets: &[NodeId],
        ty: Type<'db>,
        alone: bool,
    ) {
        let is_star = |&target: &NodeId| self.tree.kind(target) == SyntaxKind::Starred;
        let star = targets.iter().position(is_star).unwrap_or_default();
        let after = targets.len() - star - 1;
        let refusal = if let Some(&second) = targets[star + 1..].iter().find(|&at| is_star(at)) {
            let message = "only one name of an assignment may have a star";
            Some((second, message, "a second star", None))
        } else if alone {
            None
        } else {
            let message = "a star target works only in the outer names of an assignment";
            let hint = "name the whole item, and unpack it on a line of its own: \
                        `first, *rest = item`";
            Some((targets[star], message, "not built yet", Some(hint)))
        };
        if let Some((at, message, label, hint)) = refusal {
            self.lowerer.error(at, message, label, hint);
            return self.bind_unknown(targets);
        }
        let list = |element| Type::new(self.db, TypeKind::List(element));
        let items: Option<Vec<Type<'db>>> = match ty.kind(self.db) {
            &TypeKind::List(element) => Some(vec![element; targets.len()]),
            &TypeKind::Array { element, rank: 1 } if !self.moves(element) => {
                Some(vec![element; targets.len()])
            }
            TypeKind::Tuple(items) => {
                let rest = items
                    .len()
                    .checked_sub(after)
                    .and_then(|end| items.get(star..end));
                rest.and_then(|rest| {
                    let (first, others) = rest.split_first()?;
                    others.iter().all(|item| item == first).then_some(*first)
                })
                .map(|element| {
                    let tail = &items[items.len() - after..];
                    [&items[..star], &[element], tail].concat()
                })
            }
            _ => None,
        };
        let Some(mut items) = items else {
            if !super::relations::is_unknown(self.db, ty) {
                let message = format!(
                    "a value of type `{}` cannot be unpacked into names with a star",
                    self.show(ty)
                );
                let hint = "a star takes the items of a list or of an `Array` of rank 1, or at least \
                            one item of a tuple, all of one type";
                self.lowerer
                    .error(whole, &message, "does not match the value", Some(hint));
            }
            return self.bind_unknown(targets);
        };
        items[star] = list(items[star]);
        for (&target, item) in targets.iter().zip(items) {
            self.bind(self.unstarred(target), item, None);
        }
    }

    /// Reports `target`, a name with a star that stands alone, `*rest = items`, as Python does.
    pub(super) fn lone_star(&mut self, target: NodeId) {
        self.lowerer.error(
            target,
            "a star target stands beside other names",
            "nothing to divide the value with",
            Some("`first, *rest = items` takes the first item apart; `rest = items` takes all"),
        );
    }

    /// Binds each of `targets` to a value of unknown type, after an error.
    fn bind_unknown(&mut self, targets: &[NodeId]) {
        for &target in targets {
            let unknown = self.lowerer.unknown();
            self.bind(self.unstarred(target), unknown, None);
        }
    }

    /// The name behind the star of `target`, or `target` itself without one.
    fn unstarred(&self, target: NodeId) -> NodeId {
        if self.tree.kind(target) != SyntaxKind::Starred {
            return target;
        }
        self.tree.child(target, Role::Value).unwrap_or(target)
    }
}

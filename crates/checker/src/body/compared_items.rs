//! The items of a list or a tuple that `==`, `in` and `count` do not compare yet: a compile error
//! that names their type (language reference, "Comparing tuples and lists", roadmap 1.9.1442).

use super::{Body, relations};
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports `asked`, such as `==` or `count`, at `node` when it compares an item of the first
    /// type of `items` with one of the second and their values are not compared inside a list or a
    /// tuple yet. Returns whether it did.
    pub(super) fn uncompared_item(
        &mut self,
        node: NodeId,
        asked: &str,
        items: (Type<'db>, Type<'db>),
    ) -> bool {
        let Some(uncompared) = self.uncompared(items.0, items.1) else {
            return false;
        };
        let shown = self.show(uncompared);
        let message = format!("`{asked}` does not compare `{shown}` values inside a list or tuple");
        let hint = match uncompared.kind(self.db) {
            TypeKind::Struct(_) if self.dunder_method(uncompared, "__eq__").is_some() => {
                "compare the items in a loop: `==` on two of them calls `__eq__`"
            }
            TypeKind::Struct(_) => "compare a field of each item in a loop",
            _ => "loop over the items and compare what each one holds",
        };
        self.lowerer
            .error(node, &message, "not compared yet", Some(hint));
        true
    }

    /// The first type inside `left` and `right` whose values lowering does not compare: a struct
    /// other than a path, a dict, an array or a union. `None` when there is
    /// none, beside a `None`, which is compared with whether a value is there, and for a type
    /// parameter, which each instance settles.
    fn uncompared(&self, left: Type<'db>, right: Type<'db>) -> Option<Type<'db>> {
        let (left, right) = (self.value_type(left), self.value_type(right));
        if relations::is_open(self.db, left) || relations::is_open(self.db, right) {
            return None;
        }
        match (left.kind(self.db), right.kind(self.db)) {
            (TypeKind::None, _) | (_, TypeKind::None) => None,
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => a
                .iter()
                .zip(b)
                .find_map(|(&left, &right)| self.uncompared(left, right)),
            (&TypeKind::List(a), &TypeKind::List(b)) => self.uncompared(a, b),
            _ => [left, right].into_iter().find(|&ty| self.is_uncompared(ty)),
        }
    }

    /// Whether the values of `ty`, which holds no `None`, are not compared as items.
    fn is_uncompared(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Str | TypeKind::Tuple(_) | TypeKind::List(_) => false,
            TypeKind::Struct(_) => !self.is_path(ty),
            TypeKind::Union(_) | TypeKind::Fixed { .. } => true,
            _ => self.moves(ty),
        }
    }
}

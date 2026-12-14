//! Fields that cannot be moved out on their own, for the `moves` module: a field of a list or
//! array element, `people[0].name`, and a field of a value whose class has `__del__`, which
//! needs the whole value when it runs (decision 0063, part 6), at any depth: `o.inner.s` is
//! part of `o` (roadmap 1.9.924).

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Key, TypeKind};

impl Body<'_> {
    /// Whether the field access `node` reads a field of an element, as `people[0].name` and
    /// `grid[i].cell.label` do: whether a subscript sits between it and its variable.
    pub(super) fn inside_element(&self, node: NodeId) -> bool {
        let mut place = node;
        while let Some(value) = self.tree.child(place, Role::Value) {
            match self.tree.kind(value) {
                SyntaxKind::Subscript => return true,
                SyntaxKind::Attribute => place = value,
                _ => return false,
            }
        }
        false
    }

    /// Whether the field access `node` reads a field of a value whose class has `__del__`, or
    /// of an embedded struct with `__del__` that the field was found through, which needs the
    /// whole value when it runs (decision 0063, part 6). Every value up the chain counts:
    /// `o.inner.s` is part of `o`, whose `__del__` reads it (roadmap 1.9.924). Before, only
    /// `o.inner`'s class was asked, and moving `o.inner.s` out let `Outer.__del__` read it
    /// after it was freed and free it again.
    pub(super) fn field_of_destructor(&self, node: NodeId) -> bool {
        let mut place = node;
        loop {
            if self.field_of_own_destructor(place) {
                return true;
            }
            match self.tree.child(place, Role::Value) {
                Some(value) if self.tree.kind(value) == SyntaxKind::Attribute => place = value,
                _ => return false,
            }
        }
    }

    /// Whether the field access `node` reads a field of its value directly, or through the
    /// embedded structs it was found through, where that value's class has `__del__`.
    fn field_of_own_destructor(&self, node: NodeId) -> bool {
        let Some(value) = self.tree.child(node, Role::Value) else {
            return false;
        };
        let Some(ty) = self.typed.expressions.get(&Key(value)).copied() else {
            return false;
        };
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return false;
        };
        let package = self.lowerer.package;
        let mut current = nominal.clone();
        if crate::destructors::own_destructor(self.db, package, &current).is_some() {
            return true;
        }
        // `o.items` found through `inner: Embed[Inner]` is a field of `Inner` too, so moving
        // it out is moving out of an `Inner` whose `__del__` needs it (roadmap 1.9.148).
        for &position in self.typed.promotion(node) {
            let Some((_, inner)) = crate::embed::embedded(self.db, package, &current)
                .into_iter()
                .find(|&(index, _)| index == position)
            else {
                return false;
            };
            if crate::destructors::own_destructor(self.db, package, &inner).is_some() {
                return true;
            }
            current = inner;
        }
        false
    }
}

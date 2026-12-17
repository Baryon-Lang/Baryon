//! `name in f`, `name in group` and `name in obj.attrs` on `h5by` files: whether a file or
//! group holds a member, or an object an attribute, by name. The name is checked before the
//! file or group, as the comparison computes it first (roadmap 1.9.1145).

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, Role};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// `name in f`, `name in group` or `name in obj.attrs`, the comparison `node` whose one
    /// comparator is `in` or `not in`: a `bool`. `None` for any other comparison.
    pub(super) fn h5by_contains(&mut self, node: NodeId) -> Option<Type<'db>> {
        let left = self.tree.child(node, Role::Left)?;
        let comparators: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let [comparator] = comparators[..] else {
            return None;
        };
        let right = self.tree.child(comparator, Role::Right)?;
        let negated = match self.tree.node(comparator).operator() {
            syntax::Operator::In => false,
            syntax::Operator::NotIn => true,
            _ => return None,
        };
        let (owner, attributes) = match self.attrs_owner(right) {
            Some(owner) => (owner, true),
            None => (right, false),
        };
        self.names_h5by(owner)?;
        // The name is checked before the group, as the comparison computes it first (roadmap
        // 1.9.1145).
        self.check_early(left, Some(Type::new(self.db, TypeKind::Str)));
        let ty = self.h5by_membership(node, (left, owner), attributes, negated);
        self.forget_early(&[left]);
        ty
    }

    /// [`h5by_contains`](Self::h5by_contains) once its name `left` is checked: `owner`, the
    /// file, group or object whose `attrs` hold the name, and the library call.
    fn h5by_membership(
        &mut self,
        node: NodeId,
        (left, owner): (NodeId, NodeId),
        attributes: bool,
        negated: bool,
    ) -> Option<Type<'db>> {
        let base = self.h5by_value(owner, if attributes { "Dataset" } else { "Group" });
        let class = self.h5by_class(base)?;
        let function = match (class, attributes) {
            ("File", false) => "_contains".to_owned(),
            ("Group", false) => "_group_contains".to_owned(),
            (class, true) => format!("{}_attrs_contains", Self::prefix(class)),
            (class, false) => return Some(self.not_a_group(node, owner, class)),
        };
        let function = if negated {
            function.replacen("contains", "lacks", 1)
        } else {
            function
        };
        let arguments = Arguments {
            positional: vec![left],
            keywords: Vec::new(),
        };
        Some(self.library_method(node, ("h5by", class, &function), (owner, base), &arguments))
    }
}

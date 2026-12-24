//! Swaps: `names[i], names[j] = names[j], names[i]`, and the same with fields, as in
//! `node.left, node.right = node.right, node.left` (language reference, "Values and
//! references", "Moves", roadmap 1.7.84).
//!
//! A value that is not a copy type cannot be moved out of an element, because the container
//! would keep a freed value. In a swap both places are filled again by the same statement, so
//! nothing is left empty or freed, whichever elements the indices pick: when `i == j` the value
//! goes back where it was. Three places or more have no such guarantee when two of the indices
//! are equal, `xs[i], xs[j], xs[k] = xs[j], xs[k], xs[i]`, so they stay an error that suggests
//! copies.

use super::Body;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `value`, assigned to `targets`, which moves what it keeps: every part of a
    /// display but the two places of a swap, which trade their values.
    pub(super) fn swap_or_value(
        &mut self,
        targets: &[NodeId],
        value: NodeId,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        self.swapped = self.swapped_places(targets, value);
        let ty = self.expression(value, expected);
        if let Some(places) = self.swapped.take()
            && !self.trades(places)
        {
            for place in places {
                if let Some(part) = self.typed.expression(place) {
                    self.consume(place, part);
                }
            }
        }
        ty
    }

    /// The two places the value of `targets = value` names, when the statement swaps them: the
    /// value is the targets in the other order, both are elements or fields, and working out
    /// where they are calls nothing the program defines, so it finds the same places twice.
    fn swapped_places(&self, targets: &[NodeId], value: NodeId) -> Option<[NodeId; 2]> {
        let &[target] = targets else {
            return None;
        };
        let items = |node: NodeId| -> Option<[NodeId; 2]> {
            if self.tree.kind(node) != SyntaxKind::Tuple {
                return None;
            }
            let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
            items.try_into().ok()
        };
        let ([first, second], values) = (items(target)?, items(value)?);
        let text = |node| self.tree.text(node, self.text);
        let places = [first, second, values[0], values[1]]
            .into_iter()
            .all(|node| {
                matches!(
                    self.tree.kind(node),
                    SyntaxKind::Attribute | SyntaxKind::Subscript
                )
            });
        (places && text(first) == text(values[1]) && text(second) == text(values[0]))
            .then_some(values)
    }

    /// Whether the two `places` a statement swaps, now typed, can trade their values as they
    /// lie in memory: they have one type, each is reached through lists and fields alone, and
    /// neither holds the other.
    fn trades(&self, places: [NodeId; 2]) -> bool {
        let [Some(first), Some(second)] = places.map(|node| self.place(node)) else {
            return false;
        };
        let nested = first.1.len() != second.1.len() && self.overlaps(places[0], places[1]);
        let types = places.map(|node| self.typed.expression(node));
        types[0] == types[1]
            && !nested
            && places
                .into_iter()
                .all(|node| self.held_plainly(node, places))
    }

    /// Whether the place `node` is a variable, or a field of a struct or an element of a list
    /// that is itself such a place, with indices that [stay put](Self::index_stays) while the
    /// statement fills `swapped`.
    fn held_plainly(&self, node: NodeId, swapped: [NodeId; 2]) -> bool {
        let kind = self.tree.kind(node);
        if kind == SyntaxKind::Name {
            return matches!(self.lowerer.definition(node), Some(Definition::Local(_)));
        }
        let Some(holder) = self.tree.child(node, Role::Value) else {
            return false;
        };
        let held = self.typed.expression(holder).map(|ty| ty.kind(self.db));
        let plain = match (kind, held) {
            (SyntaxKind::Attribute, Some(TypeKind::Struct(_))) => !self.is_property_read(node),
            (SyntaxKind::Subscript, Some(TypeKind::List(_))) => self
                .tree
                .child(node, Role::Index)
                .is_some_and(|index| self.index_stays(index, swapped)),
            _ => false,
        };
        plain && self.held_plainly(holder, swapped)
    }

    /// Whether the index `node` gives the same number each time it is worked out, before and
    /// after the statement fills the places `swapped`: a number, a variable, field or element
    /// outside those places, the length of one, and arithmetic of these.
    fn index_stays(&self, node: NodeId, swapped: [NodeId; 2]) -> bool {
        // The number in `-1` has no type of its own.
        if self.tree.kind(node) == SyntaxKind::Integer {
            return true;
        }
        let integer = self.typed.expression(node).is_some_and(|ty| {
            matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Integer(_)))
        });
        if !integer {
            return false;
        }
        match self.tree.kind(node) {
            SyntaxKind::UnaryOperation | SyntaxKind::BinaryOperation => self
                .tree
                .children(node)
                .all(|operand| self.index_stays(operand, swapped)),
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript => {
                self.held_plainly(node, swapped)
                    && !swapped.iter().any(|&place| self.overlaps(node, place))
            }
            SyntaxKind::Call => self.length_stays(node, swapped),
            _ => false,
        }
    }

    /// Whether the call `node` is `len(xs)` of a list that holds the places `swapped` or is
    /// apart from them: filling an element changes no length but that element's own.
    fn length_stays(&self, node: NodeId, swapped: [NodeId; 2]) -> bool {
        let builtin = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.lowerer.definition(function));
        let arguments: Vec<NodeId> = self
            .tree
            .child(node, Role::Arguments)
            .map(|arguments| self.tree.children(arguments).collect())
            .unwrap_or_default();
        let (Some(Definition::Builtin("len")), &[list]) = (builtin, arguments.as_slice()) else {
            return false;
        };
        let steps = |place| self.place(place).map_or(0, |(_, steps)| steps.len());
        matches!(
            self.typed.expression(list).map(|ty| ty.kind(self.db)),
            Some(TypeKind::List(_))
        ) && self.held_plainly(list, swapped)
            && !swapped
                .iter()
                .any(|&place| self.overlaps(list, place) && steps(list) >= steps(place))
    }
}

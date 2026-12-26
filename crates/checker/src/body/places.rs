//! Places: a variable followed by `.field` and `[...]` steps, and when two of them overlap, which
//! the exclusivity check (the `exclusive` module), the loops and the moves ask (language
//! reference, "Values and references").
//!
//! An expression usually is one place or none. A part of a conditional, `(a if c else b).name`,
//! is one of several, `a.name` or `b.name`, since the conditional lends whichever branch runs
//! (roadmap 1.7.53), so a change of either overlaps it.

use super::Body;
use crate::embed;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::TypeKind;

/// One step of a place after its variable.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Step<'text> {
    /// `.name`.
    Field(&'text str),
    /// `[...]`, whatever the indices.
    Index,
    /// `[...]` on a struct, by the `Name` node of the `__getitem__` it calls (decision 0101). The
    /// method may read, or hand out, any part of the struct, and its signature does not say
    /// which, so this step may reach the same value as any other step from the same struct.
    Item(NodeId),
}

impl Step<'_> {
    /// Whether the step reaches an element, `[...]`, rather than a field.
    pub(super) fn is_element(&self) -> bool {
        !matches!(self, Self::Field(_))
    }
}

/// Whether two places of one variable overlap: one's steps are a prefix of the other's, or may be,
/// where they part at a struct's `x[i]`, whose method may still reach the other's.
pub(super) fn meet(first: &[Step<'_>], second: &[Step<'_>]) -> bool {
    let parted = first.iter().zip(second).find(|(a, b)| a != b);
    parted.is_none_or(|(a, b)| matches!(a, Step::Item(_)) || matches!(b, Step::Item(_)))
}

impl<'db> Body<'db> {
    /// Whether the places `first` and `second` overlap: they start at the same variable, and
    /// their steps [`meet`]. Not a place, such as `x + 1`, overlaps nothing.
    pub(super) fn overlaps(&self, first: NodeId, second: NodeId) -> bool {
        let others = self.places(second);
        self.places(first).iter().any(|(root, steps)| {
            (others.iter()).any(|(other, other_steps)| root == other && meet(steps, other_steps))
        })
    }

    /// The variable a place such as `atoms.forces[i]` starts at, and its steps; `None` when
    /// `node` is not one place, such as `x + 1` or a conditional.
    pub(super) fn place(&self, node: NodeId) -> Option<(NodeId, Vec<Step<'_>>)> {
        if self.lending_conditional(node).is_some() {
            return None;
        }
        self.places(node).pop()
    }

    /// Every place `node` may be: one for a place, and one for each branch of a conditional it
    /// is or is a part of, `a.name` and `b.name` for `(a if c else b).name`, since the
    /// conditional lends whichever branch runs. Empty when `node` is not a place.
    pub(super) fn places(&self, node: NodeId) -> Vec<(NodeId, Vec<Step<'_>>)> {
        let value = self.tree.child(node, Role::Value);
        let through = |value: Option<NodeId>| value.map_or_else(Vec::new, |it| self.places(it));
        if self.is_array_view(node) {
            // `a.T` and `a.reshape(...)` share every element of `a`, in another order, so a
            // view is the place of its base: it overlaps whatever `a` overlaps.
            return through(match self.tree.kind(node) {
                SyntaxKind::Call => (self.tree.child(node, Role::Function))
                    .and_then(|function| self.tree.child(function, Role::Value)),
                _ => value,
            });
        }
        let mut places = match self.tree.kind(node) {
            SyntaxKind::Name => {
                return match self.lowerer.definition(node) {
                    Some(&Definition::Local(binding)) => vec![(binding, Vec::new())],
                    _ => Vec::new(),
                };
            }
            SyntaxKind::Conditional => {
                let branches = self.branches(node).into_iter();
                return branches.flat_map(|branch| self.places(branch)).collect();
            }
            // A property, `b.key`, calls a getter that reads the whole receiver: it is no place
            // of its own, and its receiver is a use (roadmap 1.9.1101, Neon's issue #1516).
            // As a field step it overlapped nothing, and `d[b.key] = take(b.s)` read `b.s`
            // after the move freed it.
            // The value a `@cached_property` keeps is part of its struct, and any change of the
            // struct drops it, so it is the place of the whole struct.
            SyntaxKind::Attribute if self.is_kept_read(node) => return through(value),
            SyntaxKind::Attribute if self.is_property_read(node) => return Vec::new(),
            SyntaxKind::Attribute | SyntaxKind::Subscript => through(value),
            _ => return Vec::new(),
        };
        let steps = self.last_steps(node);
        for (_, taken) in &mut places {
            taken.extend(&steps);
        }
        places
    }

    /// The steps the attribute or subscript `node` adds to the place it is taken of.
    fn last_steps(&self, node: NodeId) -> Vec<Step<'_>> {
        if self.tree.kind(node) == SyntaxKind::Subscript {
            // `df["price"]` is the same column as `df.price`, so both are one field step
            // (roadmap 1.9.109).
            let column = self
                .is_column_read(node)
                .then(|| self.tree.child(node, Role::Index))
                .flatten()
                .and_then(|index| self.literal_text(index));
            let element = self.item_method(node).map_or(Step::Index, Step::Item);
            return vec![column.map_or(element, Step::Field)];
        }
        // `a.unchecked[i]` is `a[i]` with no bounds check: the same element, so the same
        // place (roadmap 1.9.143, Neon's 1.9.975). As a field step it overlapped nothing,
        // and `f(a[0], a.unchecked[0])` gave the backend two `noalias` pointers to one
        // element. A quantity's `q.value` is its number, the same place as `q` too
        // (roadmap 1.9.1106).
        if self.is_unchecked(node) || self.is_quantity_value(node) {
            return Vec::new();
        }
        let (Some(value), Some(field)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Attribute),
        ) else {
            return Vec::new();
        };
        // A field found through embedded fields (decision 0031) is spelled out, so
        // `o.items` is `o.inner.items` (roadmap 1.9.148).
        let promoted = self.promoted(node, value).into_iter();
        promoted
            .chain([self.tree.text(field, self.text)])
            .map(Step::Field)
            .collect()
    }

    /// The names of the embedded fields the attribute `node` on `value` was found through,
    /// outermost first: `["inner"]` for `o.items` with `inner: Embed[Inner]`, and none for a
    /// struct's own field.
    pub(super) fn promoted(&self, node: NodeId, value: NodeId) -> Vec<&'db str> {
        let path = self.typed.promotion(node);
        if path.is_empty() {
            return Vec::new();
        }
        let Some(TypeKind::Struct(nominal)) =
            self.typed.expression(value).map(|ty| ty.kind(self.db))
        else {
            return Vec::new();
        };
        embed::embedded_names(self.db, self.lowerer.package, nominal, path).unwrap_or_default()
    }

    /// Whether `node` is `a.unchecked` on an `Array` or a `Fixed` (the reference, "Unchecked
    /// access"), or on a quantity of one, whose number it reads (roadmap 1.9.1106, Neon's
    /// issue #1524).
    pub(super) fn is_unchecked(&self, node: NodeId) -> bool {
        self.tree
            .child(node, Role::Attribute)
            .is_some_and(|name| self.tree.text(name, self.text) == "unchecked")
            && self
                .tree
                .child(node, Role::Value)
                .and_then(|value| self.typed.expression(value))
                .is_some_and(|ty| {
                    matches!(
                        self.unit_view(ty).0.kind(self.db),
                        TypeKind::Array { .. } | TypeKind::Fixed { .. }
                    )
                })
    }
}

//! Indices that are a choice of elements (roadmap 1.9.53). The `index` check lets a list or
//! array of integers or `bool`s through, since an `Array` takes one as a choice of elements,
//! `a[mask]` or `a[positions]` (the `selection` module). Everywhere else, such an index would
//! reach the backend, so it is reported here; every other type that is not an integer is
//! reported by `index` itself (roadmap 1.9.426):
//!
//! ```text
//! error: an index must be an integer, found `list[i64]`
//! ```
//!
//! A constant index of a tuple names one of its items, so one past either end is reported
//! here too, as Python raises `IndexError` when it runs (roadmap 1.9.442):
//!
//! ```text
//! error: tuple index out of range
//! ```
//!
//! So is a constant index into a `Fixed` array past its dimension's length, which Python's
//! `NumPy` raises as `IndexError` and which, unchecked, would write past the array (roadmap
//! 1.9.878):
//!
//! ```text
//! error: index 5 is out of range for dimension 0 of length 3
//! ```

use super::Body;
use syntax::{Flags, NodeId, Role, SyntaxKind};
use types::{Type, TypeKind, Value};

impl<'db> Body<'db> {
    /// The error for the first of `indices` that is a choice of elements, such as a list in
    /// `xs[[0, 2]]` or an array in `grid[picks, 0]`, after `index` let it through for a choice of
    /// elements; `None` when each is an integer, a slice, a `None` new axis or of unknown type.
    pub(super) fn whole_indices(&mut self, indices: &[NodeId]) -> Option<Type<'db>> {
        let found = indices.iter().find_map(|&index| {
            let ty = self.typed.expression(index)?;
            // Every other type is reported where the index is checked (`Body::index`).
            let choice = matches!(
                ty.kind(self.db),
                TypeKind::List(_) | TypeKind::Array { .. } | TypeKind::OptionalArray(_)
            );
            choice.then_some((index, ty))
        })?;
        let (index, ty) = found;
        let message = format!("an index must be an integer, found `{}`", self.show(ty));
        Some(self.lowerer.error(
            index,
            &message,
            "not an integer",
            Some("only an `Array` takes a choice of elements, `a[mask]` or `a[positions]`"),
        ))
    }

    /// Checks `indices` of a value whose type `base` is unknown, and returns whether it is. What
    /// it takes as an index is unknown too, so its own error stands alone: `df["mag"]` after a
    /// failed import is not also "an index must be an integer" (roadmap 1.7.90).
    pub(super) fn unknown_item(&mut self, base: Type<'db>, indices: &[NodeId]) -> bool {
        let unknown = super::relations::is_unknown(self.db, base);
        if unknown {
            for &index in indices {
                if !matches!(self.tree.kind(index), SyntaxKind::None | SyntaxKind::Slice) {
                    self.expression(index, None);
                }
            }
        }
        unknown
    }

    /// The item `node` of a tuple of `items` that the constant `index` names, counting from the end
    /// when it is negative, as in Python (roadmap 1.9.442); an error when the constant is past
    /// either end. An `index` that is no constant is the `items_of_tuples` module's. A
    /// negative index on a tuple with an unpacked part, `tuple[f64, *Ts]`, is an error too.
    pub(super) fn item_at(
        &mut self,
        node: NodeId,
        items: &[Type<'db>],
        index: NodeId,
    ) -> Type<'db> {
        let Some(Value::Integer(position)) = self.lowerer.evaluate_quietly(index) else {
            return self.tuple_item_at_run_time(node, items, index);
        };
        let mut packs = items
            .iter()
            .filter(|item| matches!(item.kind(self.db), TypeKind::Unpacked(_)));
        if position < 0
            && let Some(pack) = packs.next()
        {
            // Where the end is depends on each call's `*Ts`: counted on the items as written,
            // `t[-1]` of `tuple[f64, *Ts]` read the `f64` (roadmap 1.9.884).
            let label = format!(
                "`{}` has a length known only at each call",
                self.show(*pack)
            );
            let hint = "count from the start, or take the items as a parameter of their own";
            return self.lowerer.error(
                index,
                "a negative index cannot count from the end of a tuple with an unpacked part",
                &label,
                Some(hint),
            );
        }
        let count = i64::try_from(items.len()).unwrap_or(i64::MAX);
        let at = if position < 0 {
            count + position
        } else {
            position
        };
        let item = usize::try_from(at).ok().and_then(|at| items.get(at));
        if let Some(item) = item {
            return *item;
        }
        let label = match count {
            0 => "an empty tuple holds no items".to_owned(),
            _ => format!("a tuple of {count} holds items 0 to {}", count - 1),
        };
        self.lowerer
            .error(index, "tuple index out of range", &label, None)
    }

    /// The error for the first constant among `indices`, one per dimension of a `Fixed` array
    /// of `lengths` once `None` new axes are left out, that is past its dimension's length,
    /// counting from the end when negative; `None` when every constant index is in range or
    /// there are too many indices, which `array_index` reports.
    pub(super) fn fixed_constant_indices(
        &mut self,
        lengths: &[u64],
        indices: &[NodeId],
    ) -> Option<Type<'db>> {
        let dimensions: Vec<NodeId> = indices
            .iter()
            .copied()
            .filter(|&index| self.tree.kind(index) != SyntaxKind::None)
            .collect();
        if dimensions.len() > lengths.len() {
            return None;
        }
        for (dimension, (&index, &length)) in dimensions.iter().zip(lengths).enumerate() {
            if self.tree.kind(index) == SyntaxKind::Slice {
                continue;
            }
            let Some(Value::Integer(position)) = self.lowerer.evaluate_quietly(index) else {
                continue;
            };
            let length = i64::try_from(length).unwrap_or(i64::MAX);
            let at = if position < 0 {
                length + position
            } else {
                position
            };
            if (0..length).contains(&at) {
                continue;
            }
            let message = format!(
                "index {position} is out of range for dimension {dimension} of length {length}"
            );
            let label = match length {
                0 => "this dimension holds no elements".to_owned(),
                _ => format!("an index from {} to {} fits", -length, length - 1),
            };
            return Some(self.lowerer.error(index, &message, &label, None));
        }
        None
    }

    /// Whether the subscript `node` indexes an `Array` or a `Fixed` array, with a unit or not,
    /// by fewer indices than it has dimensions, so that it names a view: `m[0]`, the first row
    /// of a matrix, and `c[0]`, the first image of a stack (roadmap 1.14.39). `m[order]` and
    /// `m[mask]` choose elements instead (the `selection` module).
    pub(super) fn leaves_dimensions(&self, node: NodeId) -> bool {
        let (Some(value), Some(index)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Index),
        ) else {
            return false;
        };
        let Some(base) = self.typed.expression(value) else {
            return false;
        };
        let rank = match self.unit_view(base).0.kind(self.db) {
            TypeKind::Array { rank, .. } => *rank as usize,
            TypeKind::Fixed { shape, .. } => shape.rank(),
            _ => return false,
        };
        let several = self.tree.kind(index) == SyntaxKind::Tuple
            && !self.tree.node(index).flags().contains(Flags::PARENTHESIZED);
        let taken = if several {
            self.tree
                .children_with(index, Role::Item)
                .filter(|&item| self.tree.kind(item) != SyntaxKind::None)
                .count()
        } else {
            usize::from(self.tree.kind(index) != SyntaxKind::None)
        };
        taken < rank && !self.is_selection(node)
    }
}

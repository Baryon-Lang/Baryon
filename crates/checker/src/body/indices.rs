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

use super::Body;
use syntax::NodeId;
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

    /// The item of a tuple of `items` that the constant `index` names, counting from the end
    /// when it is negative, as in Python (roadmap 1.9.442); an error when the constant is past
    /// either end, and the unknown type when `index` is no constant, which lowering reports.
    pub(super) fn item_at(&mut self, items: &[Type<'db>], index: NodeId) -> Type<'db> {
        let Some(Value::Integer(position)) = self.lowerer.evaluate_quietly(index) else {
            return self.lowerer.unknown();
        };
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
}

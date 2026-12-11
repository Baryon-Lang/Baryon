//! Indices that are a choice of elements (roadmap 1.9.53). The `index` check lets a list or
//! array of integers or `bool`s through, since an `Array` takes one as a choice of elements,
//! `a[mask]` or `a[positions]` (the `selection` module). Everywhere else, such an index would
//! reach the backend, so it is reported here; every other type that is not an integer is
//! reported by `index` itself (roadmap 1.9.426):
//!
//! ```text
//! error: an index must be an integer, found `list[i64]`
//! ```

use super::Body;
use syntax::NodeId;
use types::{Type, TypeKind};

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
}

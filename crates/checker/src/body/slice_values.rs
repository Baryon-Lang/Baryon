//! The `slice` type (decision 0101, roadmap 3.34.3): the range `1:3` as a value.
//!
//! - In the index of a struct of the program's own, `x[1:3]`, the range is a `slice`, which
//!   `__getitem__` and the other methods take as they take an index of any other type.
//! - A value of type `slice` indexes a list, a `str`, an array or a frame, `self.items[index]`,
//!   and gives what the range written in its place would.
//!
//! [`Body::takes_range`] answers for both, so every rule about a range, such as that it gives a
//! view of an array and a new list, holds for a `slice` value too.

use super::Body;
use syntax::{NodeId, SyntaxKind};
use types::{Key, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of the range `node`, `1:3` or `::2`, as a value: the library's `slice`, once its
    /// parts are checked to be integers; the unknown type after an error in one.
    pub(super) fn slice_value(&mut self, node: NodeId) -> Type<'db> {
        let before = self.lowerer.diagnostics.len();
        self.index(node);
        if self.lowerer.diagnostics.len() > before {
            return self.lowerer.unknown();
        }
        self.library_class("slice")
            .unwrap_or_else(|| self.lowerer.unknown())
    }

    /// Whether `ty` is the library's `slice`.
    pub(super) fn is_slice(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Struct(_)) && self.library_class("slice") == Some(ty)
    }

    /// Whether the index `node`, once checked, takes a range of a dimension: `1:3` as written,
    /// or a value of type `slice`.
    pub(super) fn takes_range(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Slice
            || self
                .typed
                .expressions
                .get(&Key(node))
                .is_some_and(|&ty| self.is_slice(ty))
    }

    /// Reports the first of `indices` that is a value of type `slice` where `base`, the type
    /// indexed, takes only a written range yet, such as a tuple, or takes none, as a number; `None` otherwise.
    pub(super) fn unbuilt_slice_index(
        &mut self,
        base: Type<'db>,
        indices: &[NodeId],
    ) -> Option<Type<'db>> {
        if matches!(
            base.kind(self.db),
            TypeKind::Unknown
                | TypeKind::List(_)
                | TypeKind::Str
                | TypeKind::Array { .. }
                | TypeKind::Fixed { .. }
                | TypeKind::TextArray
                | TypeKind::OptionalArray(_)
        ) {
            return None;
        }
        let &index = indices.iter().find(|&&index| {
            self.tree.kind(index) != SyntaxKind::Slice && self.takes_range(index)
        })?;
        let message = format!("a `slice` value cannot index `{}`", self.show(base));
        let hint = "a `slice` value indexes a list, a `str`, an array, a frame, or a class \
                    whose `__getitem__` takes one; elsewhere write the range: `x[1:3]`";
        Some(
            self.lowerer
                .error(index, &message, "a `slice` value", Some(hint)),
        )
    }
}

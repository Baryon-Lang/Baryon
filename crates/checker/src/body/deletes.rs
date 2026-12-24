//! `del` of one subscript (language reference, "Lists" and "Dictionaries"): `del d[k]`, `del xs[i]`,
//! `del xs[i:j]` (roadmap 1.7.121.2), and `del x[i]` of a class with `__delitem__`.

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};
use types::TypeKind;

impl Body<'_> {
    /// `del target`, which changes the value that `target` is a subscript of: an entry leaves a
    /// `dict`, and an element or a range of them leaves a `list`. What leaves is dropped. The
    /// syntax check allows `del` only on one subscript, and an array keeps its length.
    pub(super) fn delete(&mut self, statement: NodeId) {
        let Some(target) = self.tree.child(statement, Role::Target) else {
            return;
        };
        let (Some(receiver), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        if self.environ_changed(target) {
            return;
        }
        let base = self.expression(receiver, None);
        if self.class_delete(target, (receiver, base), index) {
            return;
        }
        match *base.kind(self.db) {
            TypeKind::Dict { key, .. } => {
                let found = self.expression(index, Some(key));
                if base.set_item(self.db).is_some() {
                    let hint = "remove an element with `s.remove(x)`";
                    let message = "`del` removes a dict entry, not an element of a set";
                    self.lowerer
                        .error(target, message, "not a dict", Some(hint));
                    return;
                }
                self.expect(index, key, found, "the dict's keys are");
            }
            TypeKind::List(_) => {
                self.list_position(index);
                self.stepped_delete(index);
            }
            TypeKind::Unknown => {
                self.expression(index, None);
                return;
            }
            _ => {
                self.expression(index, None);
                let message = format!("`del` cannot remove an element of `{}`", self.show(base));
                let hint = self.class_hint(base, "__delitem__").unwrap_or(
                    "it removes an entry of a `dict`, `del d[k]`, or elements of a `list`, \
                     `del xs[i]`; an array keeps its length, so choose the elements to keep, \
                     `a[mask]`",
                );
                self.lowerer
                    .error(target, &message, "not a dict or a list", Some(hint));
                return;
            }
        }
        self.change(receiver);
        // `del xs[i]` shortens the list and moves the elements after `i`, so it writes `xs`,
        // which `change` recorded: its `xs[i]` is no worker's own.
        if matches!(base.kind(self.db), TypeKind::List(_)) {
            return;
        }
        // The parallel-loop rule reads writes off the places it visits, and it visits `d[k]`,
        // not the `d` inside it, so the entry removed is the write it sees (roadmap 1.9.875).
        // Before, `del d[k]` in a `prange` or `simd` loop counted as a read of `d`, and the
        // workers removed entries of one dict at once.
        for parallel in &mut self.parallel {
            parallel.writes.insert(target);
        }
    }

    /// Reports a `del xs[index]` whose range has a step, or may have one because it is a `slice`
    /// value, which is not built.
    fn stepped_delete(&mut self, index: NodeId) {
        let value = (self.typed.expression(index)).is_some_and(|ty| self.is_slice(ty));
        let step = if self.tree.kind(index) == SyntaxKind::Slice {
            self.tree.child(index, Role::Step)
        } else {
            value.then_some(index)
        };
        let Some(step) = step else {
            return;
        };
        let (label, hint) = if value {
            ("a `slice` value", "write the range: `del xs[1:3]`")
        } else {
            (
                "a step",
                "keep the others: `xs = [x for i, x in enumerate(xs) if i % 2 != 0]`",
            )
        };
        self.lowerer.error(
            step,
            "`del` of a slice with a step is not built yet",
            label,
            Some(hint),
        );
    }
}

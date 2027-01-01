//! An item of a struct of the program's own as a target that is given a part: `x[0], y = pair`,
//! `first, x[1:] = halves` and `for x[i] in values` (decision 0101, point 1; roadmap 3.34.6).
//!
//! Each is a call of `__setitem__`, as `x[i] = v` is, in the order Python makes them: the value
//! is computed first, then each target from left to right, its struct and its index and then the
//! call. The value has no expression of its own, so the target stands for it among the call's
//! arguments and is recorded with the part's type.

use super::Body;
use super::relations;
use syntax::NodeId;
use types::{Key, Mode, Type, TypeKind};

impl<'db> Body<'db> {
    /// Checks the store of a part of type `ty` in `target` when that is `x[i]` on a struct of the
    /// program's own, recording the call of `__setitem__` at `target`. `named` says that the value
    /// is that of an expression kept under this name, as by `with make() as x[i]`, which is not
    /// built. Returns `false`, doing nothing, for any other target.
    pub(super) fn class_part_store(&mut self, target: NodeId, ty: Type<'db>, named: bool) -> bool {
        let Some(((receiver, base), index)) = self.stored_item(target) else {
            return false;
        };
        if named {
            let message = "storing an item of a class this way is not built yet";
            let hint = "assign it on its own, `x[i] = value`";
            self.lowerer
                .error(target, message, "not built yet", Some(hint));
            return true;
        }
        self.expression(receiver, None);
        if self.unbuilt_index(index).is_some() {
            return true;
        }
        self.checked_early.insert(target, ty);
        let method = self.store_method(target, base, (index, target));
        self.forget_early(&[target]);
        let Some(method) = method else {
            self.expression(index, None);
            return true;
        };
        let parameters = method.1.parameters.clone();
        let found = self.argument(index, &parameters[1], false, None);
        let takes = &parameters[2];
        if matches!(ty.kind(self.db), TypeKind::Unknown) {
            return true;
        }
        if takes.mode == Mode::InOut {
            let message = "this form of `__setitem__` is not built yet";
            let hint = "it takes the value to store as it is, or as `Owned`";
            self.lowerer
                .error(target, message, "not built yet", Some(hint));
            return true;
        }
        if !relations::compatible(self.db, takes.ty, ty) {
            let message = format!(
                "`__setitem__` takes `{}`, but this part is `{}`",
                self.show(takes.ty),
                self.show(ty)
            );
            self.lowerer.error(target, &message, "stored here", None);
            return true;
        }
        self.typed.expressions.insert(Key(target), ty);
        self.written_through(target);
        let arguments = [(index, found), (target, ty)];
        self.class_change(target, "__setitem__", method, (receiver, base), &arguments);
        true
    }
}

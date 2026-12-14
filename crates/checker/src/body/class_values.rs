//! A generic class given type arguments but not called, `mk = Box[f64]`: a class is not yet a
//! value a program can hold (roadmap 1.9.897, Neon's issue #1355). The checker gave it no type
//! and said nothing, so lowering stopped on it with an error about indexing strings.

use super::Body;
use crate::outline::{Kind, outline};
use database::Definition;
use syntax::{NodeId, Role};
use types::Type;

impl<'db> Body<'db> {
    /// Reports the subscript `node` when what it indexes is a class, `Box[f64]` outside a call
    /// or an annotation, and returns the error type; `None` for any other subscript.
    pub(super) fn class_subscripted(&mut self, node: NodeId) -> Option<Type<'db>> {
        let value = self.tree.child(node, Role::Value)?;
        let &Definition::Item(file, name) = self.lowerer.definition(value)? else {
            return None;
        };
        let Some(Kind::Class(_)) = outline(self.db, file).get(name).map(|entry| &entry.kind) else {
            return None;
        };
        let shown = self.tree.text(node, self.text).to_owned();
        let message = format!("the class `{shown}` cannot be used as a value yet");
        let hint = format!(
            "call it where the value is made, `{shown}(...)`, or name the type at module level, \
             `Alias = {shown}`, and call that"
        );
        Some(
            self.lowerer
                .error(node, &message, "a class, not called", Some(&hint)),
        )
    }
}

//! `raise ValueError`, the class of an error with nothing after it (roadmap 1.7.121.3).

use super::Body;
use super::calls::Arguments;
use crate::outline::{Base, Kind, outline};
use database::Definition;
use syntax::{NodeId, SyntaxKind};
use types::{Key, Type};

impl<'db> Body<'db> {
    /// The type of the error that `raise value` builds when `value` is the name of an error
    /// class, `raise StopIteration`, and `None` for any other value.
    ///
    /// Python calls such a class with no arguments, so this is `raise StopIteration()`: a field
    /// with no default is reported as that call reports it.
    pub(super) fn raised_class(&mut self, value: NodeId) -> Option<Type<'db>> {
        if !matches!(
            self.tree.kind(value),
            SyntaxKind::Name | SyntaxKind::Attribute
        ) {
            return None;
        }
        let &Definition::Item(file, name) = self.lowerer.definition(value)? else {
            return None;
        };
        let Some(Kind::Class(class)) = outline(self.db, file).get(name).map(|entry| &entry.kind)
        else {
            return None;
        };
        if class.base != Base::Error {
            return None;
        }
        let callee = self.tree.text(value, self.text).to_owned();
        let arguments = Arguments {
            positional: Vec::new(),
            keywords: Vec::new(),
        };
        let ty = self.call_item(value, &callee, file, name, &arguments);
        self.typed.expressions.insert(Key(value), ty);
        Some(ty)
    }
}

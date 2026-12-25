//! The rarer methods of `str`, which are functions of the standard library's `text_methods.byn`
//! (roadmap 1.7.156): `isascii`, `isprintable` and `istitle`, `expandtabs`,
//! `translate`, `startswith` and `endswith` between two positions, and `str.maketrans`. A call of
//! one is a call of that function with the text as its first argument, so lowering has nothing to
//! learn.

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use syntax::NodeId;
use types::{Callee, Declaration, Item, Type};

/// The library file that holds the methods.
const FILE: &str = "text_methods";

impl<'db> Body<'db> {
    /// The type of the call `node` of `text.name(arguments)` when `name` is a function of the
    /// library, `receiver` being the text. `None` for any other method.
    pub(super) fn library_text_method(
        &mut self,
        node: NodeId,
        receiver: Passed<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let between = arguments.positional.len() + arguments.keywords.len() > 1;
        let built = match name {
            "isascii" | "isprintable" | "istitle" | "expandtabs" | "translate" => true,
            "startswith" | "endswith" => between,
            _ => false,
        };
        let (file, function) = self.library_function(FILE, name).filter(|_| built)?;
        let item = Item::new(self.db, self.lowerer.package, file, function);
        let Declaration::Function(signature) = self.db.declaration(item).declaration.clone() else {
            return None;
        };
        let callee = Callee::Function(item);
        Some(self.check_call(node, name, &signature, Some(receiver), callee, arguments))
    }

    /// The type of `str.maketrans(arguments)`, the call `node`: the table that `translate` reads.
    pub(super) fn maketrans(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        match self.library_function(FILE, "maketrans") {
            Some((file, function)) => {
                self.call_item(node, "str.maketrans", file, function, arguments)
            }
            None => self.untyped(arguments),
        }
    }
}

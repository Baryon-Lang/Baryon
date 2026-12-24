//! `df.info()` (roadmap 3.13.39): prints a line for each column of a frame, with how many of its
//! values are there and its type, as pandas does.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// The call `node` of `info` with `arguments`, of which there are none: `None`, since it
    /// prints. No type, with nothing checked, when `callee` is any other method.
    pub(super) fn info_method(
        &mut self,
        node: NodeId,
        callee: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if callee != "info" {
            return None;
        }
        if !arguments.positional.is_empty() || !arguments.keywords.is_empty() {
            self.untyped(arguments);
            return Some(self.lowerer.error(
                node,
                "`info` of a `DataFrame` takes no arguments",
                "wrong arguments",
                Some("`df.info()` prints a line for every column"),
            ));
        }
        Some(Type::new(self.db, TypeKind::None))
    }
}

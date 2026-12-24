//! Arguments passed in a way the function's definition rules out, as in Python: by name for a
//! parameter written before `/`, or by position for one written after `*`.
//!
//! ```text
//! def area(width: f64, /, height: f64, *, scale: f64 = 1.0) -> f64: ...
//!
//! area(width=2.0, height=3.0)  # error: `width` is passed by position only
//! area(2.0, 3.0, 4.0)          # error: `scale` is passed by name only
//! ```

use super::Body;
use super::calls::Arguments;
use crate::passing::one_way;
use syntax::NodeId;
use types::{Callee, Item, Parameter, Type};

impl<'db> Body<'db> {
    /// Reports each of `arguments`, given for `parameters` in the call of `target`, named
    /// `callee`, that is passed in the way its parameter does not take.
    pub(super) fn passed_the_wrong_way(
        &mut self,
        callee: &str,
        target: &Callee<'db>,
        parameters: &[Parameter<'db>],
        arguments: &Arguments,
    ) {
        let (Callee::Function(item) | Callee::Method(item)) = *target else {
            return;
        };
        let ways = one_way(self.db, item);
        for (&argument, parameter) in arguments.positional.iter().zip(parameters) {
            let name = &parameter.name;
            if ways.by_name(name) {
                self.lowerer.error(
                    argument,
                    &format!("`{name}` of `{callee}` is passed by name only"),
                    "passed by position",
                    Some(&format!(
                        "it stands after `*` in the definition: write `{name}=` before the value"
                    )),
                );
            }
        }
        for &(name, _) in &arguments.keywords {
            let written = self.tree.text(name, self.text);
            if ways.by_position(written) {
                self.lowerer.error(
                    name,
                    &format!("`{written}` of `{callee}` is passed by position only"),
                    "passed by name",
                    Some(
                        "it stands before `/` in the definition: write the value alone, in its \
                         place among the arguments",
                    ),
                );
            }
        }
    }

    /// Reports the function `item`, read as a value at `node`, when it needs a parameter passed by
    /// name only: the arguments of a value's call have no names, so no call could give it. One
    /// with a default is left out by every such call. The type to use in its place, when it was
    /// reported.
    pub(super) fn named_parameter_in_value(
        &mut self,
        node: NodeId,
        item: Item<'db>,
    ) -> Option<Type<'db>> {
        let name = one_way(self.db, item).required_by_name()?.to_owned();
        let shown = self.tree.text(node, self.text);
        Some(self.lowerer.error(
            node,
            &format!("`{shown}` needs `{name}` by name, so it cannot be used as a value"),
            "a function, not called",
            Some(
                "a call of a value passes every argument by position; use a function without `*` \
                 that calls this one",
            ),
        ))
    }
}

//! The functions a call passes to `Callable` parameters, as the implicit type arguments that
//! follow the written ones (decision 0026): the function each argument names, or, where the
//! call leaves the argument out, the module-level function the parameter defaults to (the
//! decision 0026 amendment of 2026-12-20, roadmap 1.7.36), so the call inside the callee stays
//! direct either way.

use crate::builder::Builder;
use crate::constants::DefaultArgument;
use syntax::NodeId;
use types::{Item, Mode, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Appends to `type_arguments` the type of the function passed to each `Callable`
    /// parameter of `item` among `parameters`, in order: the type of the argument written, or,
    /// for one the call `node` leaves out, the type of the module-level function the parameter
    /// defaults to (the decision 0026 amendment of 2026-12-20), as if the call had written it.
    /// Returns `false` after reporting a default lowering cannot build.
    pub(crate) fn callable_arguments(
        &mut self,
        item: Item<'db>,
        arguments: &[Option<NodeId>],
        parameters: &[(Mode, Type<'db>)],
        type_arguments: &mut Vec<Type<'db>>,
        node: NodeId,
    ) -> bool {
        for (position, (&argument, &(_, ty))) in arguments.iter().zip(parameters).enumerate() {
            if !matches!(ty.kind(self.db), TypeKind::Callable { .. }) {
                continue;
            }
            let Some(argument) = argument else {
                match self.default_value(item, (position, ty), node) {
                    Some(DefaultArgument::Constant(constant))
                        if matches!(constant.ty.kind(self.db), TypeKind::Function { .. }) =>
                    {
                        type_arguments.push(constant.ty);
                    }
                    _ => {
                        self.unsupported(node, "this default for a `Callable`");
                        return false;
                    }
                }
                continue;
            };
            // A function's own type, or the `Callable` type of a parameter this body received
            // and passes on, which monomorphization replaces by the function the instance
            // received (`monomorphize::forward_callables`).
            type_arguments.push(self.ty(argument));
        }
        true
    }
}

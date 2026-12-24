//! The types that a function's type parameters stand for while the body of one instance is
//! checked (the `instances` module, roadmap 1.7.32). Everywhere else each parameter means itself.

use crate::body::relations::substitute;
use crate::lower::Lowerer;
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Lowerer<'db> {
    /// Makes each of `parameters`, the type parameters in scope, stand for the type at the same
    /// position in `arguments` from here on, in `Self` too.
    pub(crate) fn fix(&mut self, parameters: &[NodeId], arguments: &[Type<'db>]) {
        self.self_type = self
            .self_type
            .map(|ty| substitute(self.db, ty, self.file, parameters, arguments));
        self.fixed = parameters
            .iter()
            .copied()
            .zip(arguments.iter().copied())
            .collect();
    }

    /// Whether [`fix`](Self::fix) has made a type parameter in scope stand for `ty`.
    pub(crate) fn fixes(&self, ty: Type<'db>) -> bool {
        self.fixed.iter().any(|&(_, fixed)| fixed == ty)
    }

    /// Whether [`fix`](Self::fix) has given a type parameter in scope a type.
    pub(crate) fn is_instance(&self) -> bool {
        !self.fixed.is_empty()
    }

    /// The type that the type parameter in scope whose `Name` node is `name` means: itself, or
    /// the type [`fix`](Self::fix) gave it.
    pub(crate) fn type_parameter(&self, name: NodeId) -> Type<'db> {
        let fixed = self.fixed.iter().find(|&&(parameter, _)| parameter == name);
        fixed.map_or_else(
            || {
                let file = self.file;
                Type::new(self.db, TypeKind::Parameter { file, name })
            },
            |&(_, ty)| ty,
        )
    }
}

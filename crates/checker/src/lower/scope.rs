//! What is in scope around an expression, for the body of a lambda, which is a function of its
//! own: the type parameters it may use, the class it is in and the variables it reads.

use super::Lowerer;
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Lowerer<'db> {
    /// Every type parameter in scope, as a type: the class's, then the function's, in order.
    pub(crate) fn parameters_in_scope(&self) -> Vec<Type<'db>> {
        let file = self.file;
        self.type_parameters
            .iter()
            .map(|&name| Type::new(self.db, TypeKind::Parameter { file, name }))
            .collect()
    }

    /// The `Name` node of the enclosing class, if any.
    pub(crate) fn class(&self) -> Option<NodeId> {
        match self.self_type?.kind(self.db) {
            TypeKind::Struct(nominal) | TypeKind::Enum(nominal) => Some(nominal.name),
            TypeKind::Parameter { name, .. } => Some(*name),
            _ => None,
        }
    }

    /// The names bound around the lambda `lambda` that it reads, each with its first use there
    /// ([`database::Resolution::captured`]).
    pub(crate) fn captured(&self, lambda: NodeId) -> Vec<(NodeId, NodeId)> {
        self.resolution.captured(self.tree, lambda)
    }
}

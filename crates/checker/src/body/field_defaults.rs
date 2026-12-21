//! The default value of a struct field (decision 0097), `radius: f64 = 3.0`, checked as the
//! body of a function with no parameters that returns the field's type, so its expression is
//! typed exactly as a parameter's default is: a literal takes the field's type, and a default
//! of another type is an error at the default. A default may not read another field, since
//! it is computed before the struct exists, as a parameter's default may not read another
//! parameter.

use super::Body;
use database::{Definition, File, Package};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Signature, TypedBody};

/// Checks the default of the field the `AnnotatedAssign` `statement` declares, in the class
/// whose `Name` node is `class`, against `signature`, whose return type is the field's.
pub(crate) fn check<'db>(
    db: &'db dyn types::TypeDb,
    (package, file): (Package, File),
    class: NodeId,
    statement: NodeId,
    signature: &Signature<'db>,
) -> TypedBody<'db> {
    let mut body = Body::start(db, (package, file), Some(class), statement, signature);
    if let Some(value) = body.tree.child(statement, Role::Value) {
        body.fields_read(value);
        let ty = signature.returns;
        let found = body.expression(value, Some(ty));
        body.expect(value, ty, found, "the field's type is");
    }
    let mut typed = body.typed;
    typed.locals = body
        .locals
        .into_iter()
        .map(|(binding, ty)| (types::Key(binding), ty))
        .collect();
    typed.diagnostics = body.lowerer.diagnostics;
    typed
}

impl Body<'_> {
    /// When the body checked is a field's default, reports `message`, that `node` can raise the
    /// error type `shown`: a default has no signature to declare an error in. Whether it was.
    pub(super) fn field_default_fails(&mut self, node: NodeId, message: &str, shown: &str) -> bool {
        if self.tree.kind(self.function) != SyntaxKind::AnnotatedAssign {
            return false;
        }
        let hint = "a constructor raises nothing, so a field's default cannot fail; compute the \
                    value where the struct is built and pass it";
        let label = format!("can fail with `{shown}`");
        self.lowerer.error(node, message, &label, Some(hint));
        true
    }

    /// Reports each name in the default `node` that reads a field of the struct being built:
    /// `w: int = z + 1` beside the field `z`. The class body binds its fields' names, so the
    /// resolver finds them, but no struct exists yet when a default is computed.
    fn fields_read(&mut self, node: NodeId) {
        if self.tree.kind(node) == SyntaxKind::Name
            && let Some(Definition::Local(binding)) = self.lowerer.definition(node)
            && self.is_field(*binding)
        {
            let name = self.tree.text(node, self.text);
            let message = format!("a field's default cannot read the field `{name}`");
            self.lowerer.error(
                node,
                &message,
                "another field",
                Some(
                    "a default is computed before the struct exists; use a `Final` constant, or \
                     pass the value when building it",
                ),
            );
            return;
        }
        let children: Vec<NodeId> = self.tree.children(node).collect();
        for child in children {
            self.fields_read(child);
        }
    }

    /// Whether `binding` is the `Name` node a field of a class is declared by.
    fn is_field(&self, binding: NodeId) -> bool {
        self.tree
            .children_with(self.tree.root(), Role::Body)
            .filter(|&statement| self.tree.kind(statement) == SyntaxKind::ClassDefinition)
            .flat_map(|class| self.tree.children_with(class, Role::Body))
            .filter(|&statement| self.tree.kind(statement) == SyntaxKind::AnnotatedAssign)
            .any(|statement| self.tree.child(statement, Role::Target) == Some(binding))
    }
}

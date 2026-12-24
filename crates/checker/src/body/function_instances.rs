//! A generic function given its type arguments as a value, `residuals[M]` (decision 0092): one
//! instance of the function, passed where a `Callable` is expected as decision 0026 passes a
//! plain function. Only a standard-library file may write it; a program's own file gets an
//! error, so every program a user writes stays readable as Python.

use super::Body;
use super::relations::substitute_signature;
use crate::outline::{Kind, outline};
use crate::packs::is_pack;
use database::{Definition, LIBRARY_ROOT};
use syntax::{NodeId, Role};
use types::{Declaration, Item, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of the subscript `node` when what it indexes is a generic module-level
    /// function: that function's instance for the type arguments written, its own
    /// [`TypeKind::Function`] whose `Callable` is the signature with the arguments put in.
    /// Reports a program's own file, the wrong number of arguments, a `*Ts` function and an
    /// argument outside its bound, and returns the error type then. `None` for any other
    /// subscript.
    pub(super) fn function_instance(&mut self, node: NodeId) -> Option<Type<'db>> {
        let value = self.tree.child(node, Role::Value)?;
        let &Definition::Item(file, name) = self.lowerer.definition(value)? else {
            return None;
        };
        let Some(Kind::Function) = outline(self.db, file).get(name).map(|entry| &entry.kind) else {
            return None;
        };
        let item = Item::new(self.db, self.lowerer.package, file, name);
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        if signature.type_parameters.is_empty() {
            return None;
        }
        let signature = signature.clone();
        let shown = self.tree.text(value, self.text).to_owned();
        if !self
            .lowerer
            .file
            .source(self.db)
            .name()
            .starts_with(LIBRARY_ROOT)
        {
            let message =
                format!("a generic function with its type arguments, `{shown}[...]`, is a value");
            return Some(self.lowerer.error(
                node,
                &format!("{message} in the standard library only"),
                "not in a program's own file",
                Some(
                    "Python cannot run this form on a function (decision 0092); pass a \
                     function that is not generic, which may call this one",
                ),
            ));
        }
        let parameters: Vec<NodeId> = signature
            .type_parameters
            .iter()
            .filter_map(|ty| match ty.kind(self.db) {
                TypeKind::Parameter { name, .. } => Some(*name),
                _ => None,
            })
            .collect();
        if parameters
            .iter()
            .any(|&parameter| is_pack(self.db, file, parameter))
        {
            let message = format!("the generic function `{shown}` takes a `*Ts`");
            return Some(self.lowerer.error(
                node,
                &message,
                "not built as a value",
                Some("decision 0092 passes a function whose type parameters are all single types"),
            ));
        }
        let written = self.lowerer.arguments(node);
        if written.len() != parameters.len() {
            return Some(
                self.lowerer
                    .arity(node, &shown, parameters.len(), written.len()),
            );
        }
        let arguments: Vec<Type<'db>> = written
            .iter()
            .map(|&argument| self.lowerer.lower(argument))
            .collect();
        let reported = self.lowerer.diagnostics.len();
        self.lowerer
            .written_bounds(node, &shown, file, &parameters, &arguments);
        if self.lowerer.diagnostics.len() > reported {
            // The bound error is the one to read; the instance's signature would only add a
            // second error at the same place.
            return Some(self.lowerer.unknown());
        }
        let instance = substitute_signature(self.db, &signature, file, &parameters, &arguments);
        let callable = Type::new(
            self.db,
            TypeKind::Callable {
                parameters: instance.parameters.iter().map(|p| p.ty).collect(),
                modes: instance.parameters.iter().map(|p| p.mode).collect(),
                returns: instance.returns,
            },
        );
        if let Some(error) = self.named_parameter_in_value(node, item) {
            return Some(error);
        }
        Some(Type::new(
            self.db,
            TypeKind::Function {
                item,
                type_arguments: arguments,
                callable,
                captures: Vec::new(),
            },
        ))
    }
}

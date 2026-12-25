//! Calls of a class whose struct defines `__init__` (decision 0068, roadmap 1.7.17): the call
//! is checked against `__init__`'s parameters after `self`, and gives the struct.
//!
//! A generic struct's `__init__` is generic in the class's type parameters, then its own. Called
//! as `Grid(xs)`, the class's type arguments are found from the arguments, as a call of the
//! constructor `Pair(x, x)` finds them; written as `Grid[f64](xs)`, they are substituted into
//! `__init__`'s parameters first, so `Grid[f64]([])` makes the `[]` a `list[f64]`. A class type
//! parameter no argument fixes takes the class's `@default_types` (decision 0091), or is an
//! error that asks for it to be written:
//!
//! ```text
//! error: `Grid` does not say what `T` is from its arguments
//! ```
//!
//! Either way the call records only `__init__`'s own type arguments, and its type is the struct
//! with the class's, where lowering reads them, as it does for a class function
//! (`class_functions` module).

use super::Body;
use super::calls::Arguments;
use super::default_calls::Settled;
use super::relations;
use crate::embed::{self, Own};
use crate::outline::{Kind, outline};
use crate::receivers;
use database::File;
use syntax::NodeId;
use types::{Callee, Declaration, Item, Key, Nominal, Parameter, Signature, Type, TypeKind};

impl<'db> Body<'db> {
    /// The call `node` of the struct `name` of `file`, written `callee`, which calls its
    /// `__init__`, `initializer`, with no type arguments written: a generic struct's are found
    /// from the arguments.
    pub(super) fn initialized(
        &mut self,
        node: NodeId,
        callee: &str,
        (file, name): (File, NodeId),
        initializer: Item<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let Declaration::Function(signature) = &self.db.declaration(initializer).declaration else {
            return self.untyped(arguments);
        };
        // `self: Box[f64]` decides the struct's type arguments (decision 0087), and
        // `self: Position[f64, U]` those it does not leave open (decision 0124).
        let written = receivers::receiver_arguments(self.db, initializer);
        let open = |ty: &Type<'db>| relations::is_open(self.db, *ty);
        if let Some(written) = written.filter(|written| !written.iter().any(open)) {
            let built = Type::new(
                self.db,
                TypeKind::Struct(Nominal {
                    file,
                    name,
                    arguments: written.to_vec(),
                }),
            );
            let class = (file, name);
            return self.written_initialized(node, (callee, built), class, initializer, arguments);
        }
        let parameters = self.class_type_parameters(file, name);
        let class = self.type_parameters(file, &parameters);
        let settled = match written {
            Some(written) => Settled::written(written, open),
            None => self.settled_arguments((file, name), &class, signature, arguments),
        };
        if let Some(defaults) = settled.complete() {
            let built = Type::new(
                self.db,
                TypeKind::Struct(Nominal {
                    file,
                    name,
                    arguments: defaults,
                }),
            );
            let class = (file, name);
            return self.written_initialized(node, (callee, built), class, initializer, arguments);
        }
        let signature = settled.signature(self.db, (file, &parameters), &class, signature);
        let before = self.lowerer.diagnostics.len();
        let entered = self
            .lowerer
            .has_defaults(file, name)
            .then(|| self.entered());
        let method = Callee::Method(initializer);
        let returns = self.check_call(node, callee, &signature, None, method, arguments);
        if parameters.is_empty() {
            return returns;
        }
        let Some(call) = self.typed.calls.get_mut(&Key(node)) else {
            return returns;
        };
        // Lowering finds the class's type arguments in the struct the call gives.
        let found = settled.take(&mut call.type_arguments);
        let unfixed = parameters
            .iter()
            .zip(&found)
            .find(|(_, ty)| relations::is_unknown(self.db, **ty));
        if unfixed.is_some()
            && let Some(filled) = self.lowerer.filled_arguments((file, name), &found)
        {
            // The class's `@default_types` say what the arguments left open (decision 0091):
            // the call is checked again as `Class[filled](...)`, and
            // the first check is undone, so an `Owned` argument moves once. What the arguments
            // fixed is checked against its bounds here, as that error is undone too.
            self.undo_call(node, before, entered);
            self.lowerer
                .written_bounds(node, callee, file, &parameters, &found);
            let built = Type::new(
                self.db,
                TypeKind::Struct(Nominal {
                    file,
                    name,
                    arguments: filled,
                }),
            );
            let class = (file, name);
            return self.written_initialized(node, (callee, built), class, initializer, arguments);
        }
        match unfixed {
            Some((&parameter, _)) if self.lowerer.diagnostics.len() == before => {
                let tree = self.db.parse(file).tree();
                let written = tree.text(parameter, file.source(self.db).text());
                let message =
                    format!("`{callee}` does not say what `{written}` is from its arguments");
                let hint = format!("write it on the class, for example `{callee}[f64](...)`");
                self.lowerer
                    .error(node, &message, "type argument not found", Some(&hint))
            }
            _ => returns,
        }
    }

    /// `Grid[f64](xs)`: the call `node` of the generic struct `name` of `file`, written
    /// `callee`, with its type arguments written, so the struct is `built`. It calls the
    /// struct's `__init__`, `initializer`, whose parameters have those type arguments in place.
    pub(super) fn written_initialized(
        &mut self,
        node: NodeId,
        (callee, built): (&str, Type<'db>),
        (file, name): (File, NodeId),
        initializer: Item<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let (Declaration::Function(signature), TypeKind::Struct(nominal)) = (
            &self.db.declaration(initializer).declaration,
            built.kind(self.db),
        ) else {
            return self.untyped(arguments);
        };
        let parameters = self.class_type_parameters(file, name);
        let parameters = signature
            .parameters
            .iter()
            .map(|parameter| Parameter {
                ty: relations::substitute(
                    self.db,
                    parameter.ty,
                    file,
                    &parameters,
                    &nominal.arguments,
                ),
                ..parameter.clone()
            })
            .collect();
        // An `__init__` that raises keeps its errors (the 0068 amendment).
        let returns = match signature.returns.kind(self.db) {
            TypeKind::Fallible { errors, .. } => Type::new(
                self.db,
                TypeKind::Fallible {
                    value: built,
                    errors: errors.clone(),
                },
            ),
            _ => built,
        };
        let signature = Signature {
            parameters,
            returns,
            ..signature.clone()
        };
        let method = Callee::Method(initializer);
        self.check_call(node, callee, &signature, None, method, arguments)
    }

    /// The type parameters the class `name` of `file` declares, each by its `Name` node.
    pub(super) fn class_type_parameters(&self, file: File, name: NodeId) -> Vec<NodeId> {
        match outline(self.db, file).get(name).map(|entry| &entry.kind) {
            Some(Kind::Class(class)) => class.type_parameters.clone(),
            _ => Vec::new(),
        }
    }

    /// [`initialized`](Self::initialized) for the `__init__` of `name` of `file` that the
    /// call `node` picks, `first` when the class defines one (decision 0086).
    pub(super) fn overloaded_initialized(
        &mut self,
        node: NodeId,
        callee: &str,
        class: (File, NodeId),
        first: Item<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        match self.chosen_initializer(node, (callee, None), class, first, arguments) {
            Ok(initializer) => self.initialized(node, callee, class, initializer, arguments),
            Err(error) => error,
        }
    }

    /// The `__init__` the call `node` of the class `name` of `file`, written `callee`, runs:
    /// `first` when the class defines one, and otherwise the overload its arguments pick
    /// (decision 0086). `built` is the struct with its type arguments when they are written,
    /// `Grid[f64](...)`, and `None` when the call finds them. `Err` holds the type to give the
    /// call after an error.
    pub(super) fn chosen_initializer(
        &mut self,
        node: NodeId,
        (callee, built): (&str, Option<Type<'db>>),
        (file, name): (File, NodeId),
        first: Item<'db>,
        arguments: &Arguments,
    ) -> Result<Item<'db>, Type<'db>> {
        let nominal = match built.map(|built| built.kind(self.db)) {
            Some(TypeKind::Struct(nominal)) => nominal.clone(),
            _ => Nominal {
                file,
                name,
                arguments: Vec::new(),
            },
        };
        let overloads = embed::own_methods(self.db, self.lowerer.package, &nominal, "__init__");
        if overloads.len() < 2 {
            return Ok(first);
        }
        let parameters = self.class_type_parameters(file, name);
        let candidates: Vec<(Item<'db>, Signature<'db>)> = overloads
            .into_iter()
            .filter_map(|own| {
                let Own::Method { item, .. } = own else {
                    return None;
                };
                let Declaration::Function(signature) = &self.db.declaration(item).declaration
                else {
                    return None;
                };
                let signature = if nominal.arguments.is_empty() {
                    signature.clone()
                } else {
                    relations::substitute_signature(
                        self.db,
                        signature,
                        file,
                        &parameters,
                        &nominal.arguments,
                    )
                };
                Some((item, signature))
            })
            .collect();
        match self.choose_method(node, callee, &candidates, 0, arguments) {
            Ok((item, _)) => Ok(item),
            Err(error) => {
                self.untyped(arguments);
                Err(error)
            }
        }
    }
}

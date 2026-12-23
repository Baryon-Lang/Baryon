//! Methods of a struct called through its class: `Point.origin()` or `Point.norm(p)`, a
//! generic struct's with its type arguments written, `Pair[f64].both(1.5)`, and one with no
//! type arguments written, `Pair.both(1.5)` or `Pair.total(p)`, whose type arguments are found
//! from the arguments, as a call of its constructor `Pair(x, x)` finds them (the `generics`
//! module), or, where they leave one open, from the class's `@default_types` (decision 0091).

use super::calls::Arguments;
use super::flow::State;
use super::members::Member;
use super::operator_methods::Method;
use super::{Body, relations};
use crate::properties::is_property;
use database::File;
use std::collections::BTreeMap;
use syntax::NodeId;
use types::{Callee, Declaration, Key, Nominal, Type, TypeKind, UnitStep};

/// What a check of a call changes besides its errors and its own record, kept from before the
/// check so it can be undone.
pub(super) struct Entered<'db> {
    /// Which variables are assigned, narrowed and moved.
    state: State<'db>,
    /// The conversions recorded for quantities.
    units: BTreeMap<Key, UnitStep>,
}

impl<'db> Body<'db> {
    /// `Pair.both(1.5)`: a method of the generic struct `name`, declared in `file` with the
    /// type parameters `parameters`, called through its class `value` with no type arguments
    /// written. The method is checked as a generic function whose type parameters are the
    /// class's, then its own, so each takes the type of the first argument that fixes it,
    /// exactly as the constructor's do. A class type parameter no argument fixes takes the
    /// class's default, `@default_types(f64)`, or is an error that asks for it to be written,
    /// `Pair[f64].empty()`.
    ///
    /// The checker records the class with the type arguments found as the type of `value`,
    /// where lowering reads them (`types::Call`), and the method's own type arguments in the
    /// call.
    pub(super) fn generic_struct_function(
        &mut self,
        node: NodeId,
        (value, file, name, parameters): (NodeId, File, NodeId, &[NodeId]),
        attribute: NodeId,
        arguments: &Arguments,
    ) -> Type<'db> {
        let class_parameters = self.type_parameters(file, parameters);
        let nominal = Nominal {
            file,
            name,
            arguments: class_parameters.clone(),
        };
        let callee = self.tree.text(attribute, self.text).to_owned();
        let (item, signature) = match self.called_definition(node, attribute, &nominal, arguments) {
            Ok(found) => found,
            Err(error) => return error,
        };
        let signature = &signature;
        let settled = self.settled_arguments((file, name), &class_parameters, signature, arguments);
        if let Some(defaults) = settled.complete() {
            let nominal = Nominal {
                file,
                name,
                arguments: defaults,
            };
            let ty = Type::new(self.db, TypeKind::Struct(nominal.clone()));
            self.typed.expressions.insert(Key(value), ty);
            return self.struct_function(node, (&nominal, ty), attribute, arguments);
        }
        let signature =
            settled.signature(self.db, (file, parameters), &class_parameters, signature);
        let before = self.lowerer.diagnostics.len();
        let entered = self
            .lowerer
            .has_defaults(file, name)
            .then(|| self.entered());
        let returns = self.check_call(
            node,
            &callee,
            &signature,
            None,
            Callee::Method(item),
            arguments,
        );
        let Some(call) = self.typed.calls.get_mut(&Key(node)) else {
            return returns;
        };
        let found = settled.take(&mut call.type_arguments);
        let unfixed = parameters
            .iter()
            .zip(&found)
            .find(|(_, ty)| matches!(ty.kind(self.db), TypeKind::Unknown));
        if unfixed.is_some()
            && let Some(filled) = self.lowerer.filled_arguments((file, name), &found)
        {
            // The class's `@default_types` say what its arguments left open (decision 0091):
            // the call is checked again as `Class[filled].function(...)`, and
            // the first check is undone, so an `Owned` argument moves once. What the arguments
            // fixed is checked against its bounds here, as that error is undone too.
            self.undo_call(node, before, entered);
            self.lowerer
                .written_bounds(node, &callee, file, parameters, &found);
            let nominal = Nominal {
                file,
                name,
                arguments: filled,
            };
            let ty = Type::new(self.db, TypeKind::Struct(nominal.clone()));
            self.typed.expressions.insert(Key(value), ty);
            return self.struct_function(node, (&nominal, ty), attribute, arguments);
        }
        if let Some((&parameter, _)) = unfixed {
            let tree = self.db.parse(file).tree();
            let written = tree.text(parameter, file.source(self.db).text());
            let class = self.tree.text(value, self.text);
            let message =
                format!("`{class}.{callee}` does not say what `{written}` is from its arguments");
            let hint = format!("write it on the class, for example `{class}[f64].{callee}(...)`");
            return self
                .lowerer
                .error(node, &message, "type argument not found", Some(&hint));
        }
        let class = Nominal {
            file,
            name,
            arguments: found,
        };
        let class = Type::new(self.db, TypeKind::Struct(class));
        self.typed.expressions.insert(Key(value), class);
        returns
    }

    /// The definition of the class function `attribute` that the call `node` runs, on `class`
    /// with its type parameters open, or the error type after an error. Of several definitions
    /// it is the one whose parameters the arguments fit, where one naming a type parameter
    /// fits what its bound takes (roadmap 1.9.2121).
    fn called_definition(
        &mut self,
        node: NodeId,
        attribute: NodeId,
        class: &Nominal<'db>,
        arguments: &Arguments,
    ) -> Result<Method<'db>, Type<'db>> {
        let ty = Type::new(self.db, TypeKind::Struct(class.clone()));
        let callee = self.tree.text(attribute, self.text).to_owned();
        let item = match self.member(attribute, class, ty, attribute) {
            Some(Member::Method { item, .. }) if self.typed.promotion(attribute).is_empty() => item,
            Some(Member::Method { .. } | Member::Field(_) | Member::Copy) => {
                self.untyped(arguments);
                let message = format!("`{callee}` is not a function of `{}`", self.show(ty));
                return Err(self.lowerer.error(
                    attribute,
                    &message,
                    "not defined by this class",
                    Some("a class's own methods can be called through it, as `Point.origin()`"),
                ));
            }
            None => return Err(self.untyped(arguments)),
        };
        let overloads = self.operator_methods(ty, &callee);
        if overloads.len() > 1 {
            let chosen = self.choose_method(node, &callee, &overloads, 0, arguments);
            return chosen.inspect_err(|_| {
                self.untyped(arguments);
            });
        }
        match &self.db.declaration(item).declaration {
            Declaration::Function(signature) => Ok((item, signature.clone())),
            _ => Err(self.untyped(arguments)),
        }
    }

    /// What [`undo_call`](Self::undo_call) puts back, as it is before a call is checked.
    pub(super) fn entered(&self) -> Entered<'db> {
        Entered {
            state: self.state.clone(),
            units: self.typed.units.clone(),
        }
    }

    /// Undoes a check of the call `node`, to check it again at other type arguments: the errors
    /// after the first `reported` go, the variables it moved are as in `entered` again, and so
    /// are the units its quantities convert to, or each would be converted twice.
    pub(super) fn undo_call(
        &mut self,
        node: NodeId,
        reported: usize,
        entered: Option<Entered<'db>>,
    ) {
        self.lowerer.diagnostics.truncate(reported);
        self.typed.calls.remove(&Key(node));
        if let Some(entered) = entered {
            self.state = entered.state;
            self.typed.units = entered.units;
        }
    }

    /// `Point.origin()` or `Point.at(2.5)`: a method of the struct `nominal`, of type `ty`,
    /// called through its class, as Python calls a function found on a class. No receiver is
    /// passed, so each argument goes to the parameter at its position, `self` included when
    /// the method has one: `Point.norm(p)` is `p.norm()`. The struct's type arguments, written
    /// as in `Pair[f64].both(1.5)`, are substituted into the method's signature. A method
    /// reached through an embedded struct is reported, since its class is not the one named.
    pub(super) fn struct_function(
        &mut self,
        node: NodeId,
        (nominal, ty): (&Nominal<'db>, Type<'db>),
        attribute: NodeId,
        arguments: &Arguments,
    ) -> Type<'db> {
        let callee = self.tree.text(attribute, self.text).to_owned();
        let (item, parameters, type_arguments) =
            match self.member(attribute, nominal, ty, attribute) {
                Some(Member::Method {
                    item,
                    parameters,
                    arguments,
                    ..
                }) if self.typed.promotion(attribute).is_empty() => (item, parameters, arguments),
                Some(Member::Method { .. } | Member::Field(_) | Member::Copy) => {
                    self.untyped(arguments);
                    let message = format!("`{callee}` is not a function of `{}`", self.show(ty));
                    return self.lowerer.error(
                        attribute,
                        &message,
                        "not defined by this class",
                        Some("a class's own methods can be called through it, as `Point.origin()`"),
                    );
                }
                None => return self.untyped(arguments),
            };
        if is_property(self.db, item) {
            // A property through its class is Python's `property` object, which cannot be
            // called; it ran as a method instead (roadmap 1.9.895).
            self.untyped(arguments);
            let message =
                format!("`{callee}` is a property, which cannot be called through its class");
            let hint = format!("read it from a value: `value.{callee}`");
            return self
                .lowerer
                .error(attribute, &message, "a property", Some(&hint));
        }
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return self.untyped(arguments);
        };
        // Through the class, each argument is matched from `self` on (decision 0086, point 6).
        let overloads = self.operator_methods(ty, &callee);
        let (item, signature) = if overloads.len() > 1 {
            match self.choose_method(node, &callee, &overloads, 0, arguments) {
                Ok(chosen) => chosen,
                Err(error) => {
                    self.untyped(arguments);
                    return error;
                }
            }
        } else {
            let signature = relations::substitute_signature(
                self.db,
                signature,
                nominal.file,
                &parameters,
                &type_arguments,
            );
            (item, signature)
        };
        self.check_call(
            node,
            &callee,
            &signature,
            None,
            Callee::Method(item),
            arguments,
        )
    }
}

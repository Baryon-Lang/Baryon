//! Calls of a value rather than a named function: a `Callable` parameter or a local holding a
//! function (decision 0026), and a struct with `__call__` (decision 0058), whether the value is
//! a name, a field or the result of another call. A `T | None` called is reported as a value
//! that may be `None`, and anything else called is an error that names the expression and its
//! type. A call of an attribute that names no function goes to a method from here.

use super::calls::Arguments;
use super::{Body, relations};
use crate::passing::one_way;
use syntax::NodeId;
use types::{Callee, Mode, Parameter, Signature, Type, TypeKind};

impl<'db> Body<'db> {
    /// The call of an attribute that names no item, `function`: a class method of `fits`, a
    /// reduction of a grouping, work on a column of text, or else a method of the value before the
    /// dot.
    pub(super) fn attribute_call(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        if let Some(table) = self.fits_from_columns(node, function, arguments) {
            return table;
        }
        let grouped = self.grouped_call(node, function, arguments);
        let known = grouped
            .or_else(|| self.text_column_call(node, function, arguments))
            .or_else(|| self.window_call(node, function, arguments));
        known.unwrap_or_else(|| self.method_call(node, function, arguments, expected))
    }

    /// A call to a value, such as a `Callable` parameter or a struct with `__call__`. `node` is
    /// the call and `function` the expression called.
    pub(super) fn call_value(
        &mut self,
        (node, function): (NodeId, NodeId),
        callee: &str,
        ty: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        if let TypeKind::Function {
            item,
            type_arguments,
            callable,
            ..
        } = ty.kind(self.db)
        {
            let defaults = relations::defaulted(self.db, (*item, type_arguments, *callable));
            if let (
                Some(defaults),
                TypeKind::Callable {
                    parameters,
                    modes,
                    returns,
                },
            ) = (defaults, callable.kind(self.db))
                && self.starred(arguments).is_none()
            {
                // A function held in a value is called as the function: a parameter with a
                // default may be left out, as in a direct call (roadmap 1.9.1212).
                let mut signature = value_signature(parameters, modes, *returns);
                for (parameter, default) in signature.parameters.iter_mut().zip(defaults) {
                    parameter.default = default;
                }
                // Those after `*` keep their defaults, since a value's arguments have no names.
                let by_name = one_way(self.db, *item).count_by_name();
                signature
                    .parameters
                    .truncate(signature.parameters.len().saturating_sub(by_name));
                return self.check_call(node, callee, &signature, None, Callee::Value, arguments);
            }
            return self.call_value((node, function), callee, *callable, arguments);
        }
        if let Some(star) = self.starred(arguments)
            && !matches!(
                ty.kind(self.db),
                TypeKind::Callable { .. } | TypeKind::Unknown
            )
        {
            return self.misplaced_star(arguments.positional[star], arguments);
        }
        match ty.kind(self.db) {
            TypeKind::Callable {
                parameters,
                modes,
                returns,
            } => {
                let signature = value_signature(parameters, modes, *returns);
                if let Some(star) = self.starred(arguments) {
                    return self.spread_call(node, callee, &signature, arguments, star);
                }
                // Each argument is checked by its mode, as a direct call's is (decision 0077).
                self.check_call(node, callee, &signature, None, Callee::Value, arguments)
            }
            TypeKind::Struct(_) => self.called_struct((node, function), callee, ty, arguments),
            _ if relations::is_open(self.db, ty)
                || matches!(ty.kind(self.db), TypeKind::Union(_) | TypeKind::Unknown) =>
            {
                self.untyped(arguments)
            }
            // A `T | None` field called without a check reached lowering, which failed on it
            // as on a value of no known kind (roadmap 1.9.927).
            TypeKind::Optional(_) => {
                self.untyped(arguments);
                self.maybe_none(function, ty);
                self.lowerer.unknown()
            }
            _ => {
                self.untyped(arguments);
                let message = format!(
                    "`{callee}` has type `{}`, which cannot be called",
                    self.show(ty)
                );
                self.lowerer.error(node, &message, "not a function", None)
            }
        }
    }
}

/// The signature a call through a `Callable` value checks its arguments against: its
/// `parameters` with their `modes`, named by position since a `Callable` names none.
pub(super) fn value_signature<'db>(
    parameters: &[Type<'db>],
    modes: &[Mode],
    returns: Type<'db>,
) -> Signature<'db> {
    Signature {
        type_parameters: Vec::new(),
        parameters: parameters
            .iter()
            .zip(modes)
            .enumerate()
            .map(|(index, (&ty, &mode))| Parameter {
                name: format!("argument {}", index + 1),
                ty,
                mode,
                default: false,
            })
            .collect(),
        returns,
        borrows: false,
    }
}

//! Calls through a trait that leave out an argument its implementer has no default for.
//!
//! A trait's method may give a parameter a default, and a call through the trait then takes the
//! default of the method that implements it (issue #2729). A method without one is a mistake only
//! where such a call reaches it, which is known once the generic function that makes the call is
//! compiled for the type, so the error comes from here rather than from the checker.

use diagnostics::Diagnostic;
use mir::{Body, Callee, TerminatorKind};
use types::{Declaration, Item, Type, TypeDb, TypeKind};

/// An error for each call of a trait's method in `body`, and in its outlined `prange` bodies, that
/// leaves out an argument for which the method that implements it, by `implementation`, has no
/// default. `body` is an instance whose trait calls still name the trait's own methods.
pub(super) fn check<'db>(
    db: &'db dyn TypeDb,
    body: &Body<'db>,
    implementation: &monomorphize::Implementation<'_, 'db>,
) -> Vec<Diagnostic> {
    let mut errors: Vec<Diagnostic> = body
        .outlined
        .iter()
        .flat_map(|outlined| check(db, outlined, implementation))
        .collect();
    for block in &body.blocks {
        let TerminatorKind::Call {
            callee:
                Callee::Function {
                    item,
                    type_arguments,
                },
            arguments,
            ..
        } = &block.terminator.kind
        else {
            continue;
        };
        let Some(&receiver) = type_arguments.first() else {
            continue;
        };
        // Nearly every call gives all its arguments, so none looks for its implementer here.
        let Declaration::Function(asked) = &db.declaration(*item).declaration else {
            continue;
        };
        if arguments.len() >= asked.parameters.len() {
            continue;
        }
        let implementers: &[Type<'db>] = match receiver.kind(db) {
            TypeKind::Union(members) => members,
            _ => &type_arguments[..1],
        };
        for &implementer in implementers {
            let Some((method, ..)) = implementation(*item, implementer) else {
                continue;
            };
            let Some(parameter) = without_default(db, method, arguments.len()) else {
                continue;
            };
            let implementer = implementer.display(db);
            let defined = db.parse(method.file(db)).tree().span(method.name(db));
            errors.push(
                Diagnostic::error(format!(
                    "this call leaves out `{parameter}`, which has no default in `{implementer}`"
                ))
                .with_primary(block.terminator.span, format!("`{parameter}` is left out"))
                .with_secondary(defined, "defined here")
                .with_note(format!(
                    "a call through a trait takes the defaults of the type that implements it: \
                     give `{parameter}` a default there, or give the argument here"
                )),
            );
        }
    }
    errors
}

/// The name of the first parameter of `method` past the first `given` that has no default.
fn without_default<'db>(db: &'db dyn TypeDb, method: Item<'db>, given: usize) -> Option<&'db str> {
    let Declaration::Function(signature) = &db.declaration(method).declaration else {
        return None;
    };
    let left_out = signature.parameters.get(given..)?;
    let parameter = left_out.iter().find(|parameter| !parameter.default)?;
    Some(&parameter.name)
}

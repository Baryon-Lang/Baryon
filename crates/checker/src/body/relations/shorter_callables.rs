//! A function whose parameters past a `Callable`'s all have defaults fits that shorter
//! `Callable`, as in Python (the decision 0026 amendment of 2026-12-20, card 201, roadmap
//! 1.7.36): Photutils passes `centroid_com(data, mask=None)` where a `Callable` takes only the
//! data. A call through the `Callable` passes the defaults of the parameters it leaves out,
//! which monomorphization adds once it knows the function (`monomorphize::extra_defaults`), so
//! the call stays direct.

use crate::passing::one_way;
use types::{Declaration, Item, Mode, Type, TypeDb, TypeKind};

/// The signature `function`, a function's own type, shows where `expected` is wanted, as
/// [`fitting`] gives it; `function` itself for any other type.
pub(crate) fn shown<'db>(
    db: &'db dyn TypeDb,
    expected: Type<'db>,
    function: Type<'db>,
) -> Type<'db> {
    match function.kind(db) {
        TypeKind::Function {
            item,
            type_arguments,
            callable,
            ..
        } => fitting(db, expected, (*item, type_arguments, *callable)),
        _ => function,
    }
}

/// Which parameters of the function `item` a call through a value holding it may leave out:
/// those with a default, under the conditions [`fitting`] cuts a signature by, so a call
/// `f(5)` of a local `f = target` passes `target`'s defaults as `target(5)` does (roadmap
/// 1.9.1212), and monomorphization adds them as it does for a shorter `Callable`. None for a
/// generic function's instance.
pub(crate) fn defaulted<'db>(
    db: &'db dyn TypeDb,
    (item, type_arguments, callable): (Item<'db>, &[Type<'db>], Type<'db>),
) -> Option<Vec<bool>> {
    if !type_arguments.is_empty() || !matches!(callable.kind(db), TypeKind::Callable { .. }) {
        return None;
    }
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return None;
    };
    Some(
        signature
            .parameters
            .iter()
            .map(|parameter| parameter.default && parameter.mode != Mode::InOut)
            .collect(),
    )
}

/// The signature a function's own type shows where `expected` is wanted: its whole signature,
/// `callable`, without the parameters after `*`, which a call of a value cannot name; or, when `expected` is a `Callable` that takes fewer parameters and every
/// parameter of `item` past them has a default, the signature cut to the `Callable`'s length.
///
/// Not cut, so not fitting, when a parameter left out is `InOut`, whose change a caller could
/// never see; and for a generic function's instance (decision 0092), whose defaults may name its
/// type parameters. An error that a default raises reaches the caller as one of the function's
/// own does (roadmap 1.7.49).
fn fitting<'db>(
    db: &'db dyn TypeDb,
    expected: Type<'db>,
    (item, type_arguments, callable): (Item<'db>, &[Type<'db>], Type<'db>),
) -> Type<'db> {
    let TypeKind::Callable {
        parameters: wanted, ..
    } = expected.kind(db)
    else {
        return callable;
    };
    let TypeKind::Callable {
        parameters,
        modes,
        returns,
    } = callable.kind(db)
    else {
        return callable;
    };
    let unpacked = wanted
        .iter()
        .any(|ty| matches!(ty.kind(db), TypeKind::Unpacked(_)));
    let shortened = |length: usize| {
        Type::new(
            db,
            TypeKind::Callable {
                parameters: parameters[..length].to_vec(),
                modes: modes[..length].to_vec(),
                returns: *returns,
            },
        )
    };
    let by_position = parameters
        .len()
        .saturating_sub(one_way(db, item).count_by_name());
    if by_position < parameters.len() && wanted.len() > by_position {
        return shortened(by_position);
    }
    if unpacked || !type_arguments.is_empty() || parameters.len() <= wanted.len() {
        return callable;
    }
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return callable;
    };
    let left_out = signature.parameters.get(wanted.len()..).unwrap_or_default();
    if left_out.len() + wanted.len() != parameters.len()
        || !left_out
            .iter()
            .all(|parameter| parameter.default && parameter.mode != Mode::InOut)
    {
        return callable;
    }
    shortened(wanted.len())
}

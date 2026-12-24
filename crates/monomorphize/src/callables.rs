//! `Callable` values an instance passes on (decision 0026, roadmap 1.9.18): a `Callable`
//! parameter copied into a local, and one passed on to another call, each resolved to the
//! function the instance received.
//!
//! A `Callable` type alone cannot say which function a value holds: two parameters of one
//! signature may receive different functions, and a local of that signature may hold a function
//! no parameter received, as `h = square` in a function that received `cube` does. So these
//! passes follow the values instead: each parameter's local already has its own function's
//! type, a copy gives the copy's local the same type, and a `prange` loop gives its outlined
//! body's parameter the type of the local it passes.

use crate::substitution::Substitution;
use mir::{
    Argument, Body, Callee, LocalDeclaration, LocalKind, Operand, Place, Projection, Rvalue,
    StatementKind, TerminatorKind,
};
use types::{Item, Type, TypeKind};

/// Gives each local of `body` that `generic` declares at a `Callable` type that type again,
/// after `substitution` replaced it by the function a parameter of the signature received: the
/// local may hold another function, which [`copied`] finds from its assignments (roadmap
/// 1.9.491 and 1.9.492). The parameters of the instance itself, `outermost`, hold what they
/// received and are left alone; those of an outlined `prange` body are found by [`shared`].
///
/// Cost: one look at each local of the generic body.
pub(crate) fn reopen<'db>(
    substitution: &Substitution<'_, 'db>,
    generic: &Body<'db>,
    body: &mut Body<'db>,
    outermost: bool,
) {
    for (generic, outlined) in generic.outlined.iter().zip(&mut body.outlined) {
        reopen(substitution, generic, outlined, false);
    }
    for (declared, local) in generic.locals.iter().zip(&mut body.locals) {
        if matches!(declared.ty.kind(substitution.db), TypeKind::Callable { .. })
            && !(outermost && matches!(local.kind, LocalKind::Parameter { .. }))
        {
            local.ty = substitution.signature(declared.ty);
        }
    }
}

/// Gives each local of `body` that is assigned only one function value, copied as in
/// `h = g` where `g` holds `cube`, or named as in `h = cube`, that function's own type, so a
/// call of the local becomes a direct call. A local assigned two different functions, as in
/// `h = f if flag else g` when `f` and `g` received different functions, keeps its `Callable`
/// type: it would need a function value at run time, which version 0 does not have, and the
/// backend refuses it.
///
/// Cost: one visit of the body's statements per local resolved, at most.
pub(crate) fn copied<'db>(db: &'db dyn salsa::Database, body: &mut Body<'db>) {
    for outlined in &mut body.outlined {
        copied(db, outlined);
    }
    loop {
        // For each local still of a `Callable` type: the one function copied into it so far,
        // or `None` once two different ones are.
        let mut found: Vec<Option<Option<Type<'db>>>> = vec![None; body.locals.len()];
        for block in &body.blocks {
            for statement in &block.statements {
                let StatementKind::Assign(target, Rvalue::Use(value)) = &statement.kind else {
                    continue;
                };
                let Some(target) = whole(target) else {
                    continue;
                };
                if !matches!(body.locals[target].ty.kind(db), TypeKind::Callable { .. }) {
                    continue;
                }
                // A copy of a local not resolved yet leaves the target open for this round.
                let function = held(db, body, value);
                found[target] = match (found[target], function) {
                    (None, Some(function)) => Some(Some(function)),
                    (Some(Some(earlier)), Some(function)) if earlier == function => {
                        Some(Some(function))
                    }
                    _ => Some(None),
                };
            }
        }
        let mut changed = false;
        for (local, function) in body.locals.iter_mut().zip(found) {
            if let Some(Some(function)) = function {
                local.ty = function;
                changed = true;
            }
        }
        if !changed {
            return;
        }
    }
}

/// Gives each local of `body` that a tuple display fills the type of the functions its items
/// are, run once [`copied`] has found what each local holds. An item that may be one of two
/// functions, as `h` after `h = g` and `h = square`, stays a `Callable`, which the backend
/// refuses, where substitution named the function a parameter received (roadmap 1.9.492).
///
/// Cost: one visit of the body's statements.
pub(crate) fn displayed<'db>(db: &'db dyn salsa::Database, body: &mut Body<'db>) {
    for outlined in &mut body.outlined {
        displayed(db, outlined);
    }
    let mut retyped = Vec::new();
    for statement in body.blocks.iter().flat_map(|block| &block.statements) {
        let StatementKind::Assign(target, Rvalue::Aggregate(_, operands)) = &statement.kind else {
            continue;
        };
        let Some(target) = whole(target) else {
            continue;
        };
        let TypeKind::Tuple(items) = body.locals[target].ty.kind(db) else {
            continue;
        };
        let mut found = items.clone();
        for (item, operand) in found.iter_mut().zip(operands) {
            if let Operand::Copy(place) | Operand::Move(place) = operand
                && matches!(item.kind(db), TypeKind::Function { .. })
                && let Some(ty) = place_type(db, &body.locals, place)
            {
                *item = ty;
            }
        }
        if found != *items {
            retyped.push((target, Type::new(db, TypeKind::Tuple(found))));
        }
    }
    for (local, ty) in retyped {
        body.locals[local].ty = ty;
    }
}

/// Gives each lambda that `body` makes, and the local it goes into, the types of the functions held
/// by the `Callable` variables it reads, as `f` in `lambda x: -f(x)`. They are the last type
/// arguments of the lambda's function, in the order it reads them, so it is compiled once for each
/// function `f` holds and calls it directly. `generic` is the body before substitution, whose
/// locals still say which variables were `Callable`.
///
/// Cost: one visit of the body's statements.
pub(crate) fn read_by_lambdas<'db>(
    db: &'db dyn salsa::Database,
    generic: &Body<'db>,
    body: &mut Body<'db>,
) {
    for block in &mut body.blocks {
        for statement in &mut block.statements {
            let StatementKind::Assign(target, Rvalue::Aggregate(ty, operands)) =
                &mut statement.kind
            else {
                continue;
            };
            let Some(target) = whole(target) else {
                continue;
            };
            let (
                Some(TypeKind::Function { captures: open, .. }),
                TypeKind::Function {
                    item,
                    type_arguments,
                    callable,
                    captures,
                },
            ) = (
                generic.locals.get(target).map(|local| local.ty.kind(db)),
                ty.kind(db),
            )
            else {
                continue;
            };
            let read: Vec<usize> = (0..open.len())
                .filter(|&position| matches!(open[position].kind(db), TypeKind::Callable { .. }))
                .collect();
            let (mut type_arguments, mut captures) = (type_arguments.clone(), captures.clone());
            let first = type_arguments.len() - read.len();
            for (offset, position) in read.into_iter().enumerate() {
                if let Some(Operand::Copy(place) | Operand::Move(place)) = operands.get(position)
                    && let Some(function) = place_type(db, &body.locals, place)
                {
                    type_arguments[first + offset] = function;
                    captures[position] = function;
                }
            }
            *ty = Type::new(
                db,
                TypeKind::Function {
                    item: *item,
                    type_arguments,
                    callable: *callable,
                    captures,
                },
            );
            body.locals[target].ty = *ty;
        }
    }
}

/// Gives each parameter of an outlined `prange` body that a [`ParallelFor`] passes a function
/// value, such as `f` in `for i in prange(n): out[i] = f(x[i])`, the own type of the function
/// the passed local holds, then resolves the outlined body's own copies. Substitution leaves a
/// `Callable` type alone when two parameters of that signature received different functions,
/// so the outlined body only learns which function each one holds from the loop's arguments.
///
/// Run after the enclosing body's locals are resolved by [`copied`]. The outlined body's
/// parameters are its return value's local, the iteration number, then one per argument in
/// order (the [`ParallelFor`] documentation).
///
/// Cost: one visit of the body's terminators, and of each outlined body it resolves.
///
/// [`ParallelFor`]: TerminatorKind::ParallelFor
pub(crate) fn shared<'db>(db: &'db dyn salsa::Database, body: &mut Body<'db>) {
    let mut resolved = Vec::new();
    for block in &body.blocks {
        let TerminatorKind::ParallelFor {
            body: outlined,
            arguments,
            ..
        } = &block.terminator.kind
        else {
            continue;
        };
        for (position, argument) in arguments.iter().enumerate() {
            let (Argument::Borrow(place)
            | Argument::InOut(place)
            | Argument::Spread(place)
            | Argument::Owned(Operand::Copy(place) | Operand::Move(place))) = argument
            else {
                continue;
            };
            if let Some(function) = function_of(db, body, place) {
                resolved.push((*outlined as usize, position + 2, function));
            }
        }
    }
    for (outlined, local, function) in resolved {
        if let Some(local) = body
            .outlined
            .get_mut(outlined)
            .and_then(|outlined| outlined.locals.get_mut(local))
            && matches!(local.ty.kind(db), TypeKind::Callable { .. })
        {
            local.ty = function;
        }
    }
    for outlined in &mut body.outlined {
        copied(db, outlined);
        shared(db, outlined);
    }
}

/// Replaces each type argument of a call in `body` that stands for a `Callable` parameter of
/// the callee by the own type of the function the call passes, so the callee's instance is the
/// one for that function. `callables(item)` lists the positions of `item`'s `Callable`
/// parameters among its parameters, the receiver first for a method, in order. Their type
/// arguments are the last ones of the call, one per parameter in that order (decision 0026).
///
/// Run after [`instantiate`](crate::instantiate), whose parameter locals already hold their
/// functions' types. A call that passes a function by name already has its type argument;
/// this matters for a `Callable` the instance received and passes on.
///
/// Cost: one visit of the body's calls, and one call of `callables` per call of a function.
pub fn forward_callables<'db>(
    db: &'db dyn salsa::Database,
    body: &mut Body<'db>,
    callables: &dyn Fn(Item<'db>) -> Vec<usize>,
) {
    for outlined in &mut body.outlined {
        forward_callables(db, outlined, callables);
    }
    let mut resolved = Vec::new();
    for (index, block) in body.blocks.iter().enumerate() {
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
        let positions = callables(*item);
        let Some(first) = type_arguments.len().checked_sub(positions.len()) else {
            continue;
        };
        for (offset, &position) in positions.iter().enumerate() {
            let function = match arguments.get(position) {
                Some(
                    Argument::Borrow(place)
                    | Argument::InOut(place)
                    | Argument::Spread(place)
                    | Argument::Owned(Operand::Copy(place) | Operand::Move(place)),
                ) => place_type(db, &body.locals, place).filter(|ty| {
                    // A place that may hold two functions keeps its `Callable` type, so the
                    // instance it is passed to is refused, not compiled at a function that
                    // happens to share the signature (roadmap 1.9.492).
                    matches!(
                        ty.kind(db),
                        TypeKind::Function { .. } | TypeKind::Callable { .. }
                    )
                }),
                Some(Argument::Owned(Operand::Constant(constant))) => {
                    matches!(constant.ty.kind(db), TypeKind::Function { .. }).then_some(constant.ty)
                }
                None => None,
            };
            if let Some(function) = function {
                resolved.push((index, first + offset, function));
            }
        }
    }
    for (block, position, function) in resolved {
        if let TerminatorKind::Call {
            callee: Callee::Function { type_arguments, .. },
            ..
        } = &mut body.blocks[block].terminator.kind
        {
            type_arguments[position] = function;
        }
    }
}

/// The types of the arguments that the `Callable` parameters of a function with the signature
/// `callable` receive at a call with `arguments`, in parameter order: the implicit type
/// arguments that call compiles the function at (decision 0026). A parameter that took a
/// function the caller received has that function's own type after substitution, so a
/// function passed as a value that takes a `Callable` itself gets one instance per function
/// it is handed (decision 0095). `locals` are the calling body's.
///
/// Cost: one look at each parameter of the signature.
pub(crate) fn received<'db>(
    db: &'db dyn salsa::Database,
    locals: &[LocalDeclaration<'db>],
    callable: Type<'db>,
    arguments: &[Argument<'db>],
) -> Vec<Type<'db>> {
    let TypeKind::Callable { parameters, .. } = callable.kind(db) else {
        return Vec::new();
    };
    parameters
        .iter()
        .zip(arguments)
        // Substitution may already have replaced a `Callable` parameter's type with the one
        // function every caller's argument of that type holds.
        .filter(|(parameter, _)| {
            matches!(
                parameter.kind(db),
                TypeKind::Callable { .. } | TypeKind::Function { .. }
            )
        })
        .map(|(&parameter, argument)| argument_type(db, locals, argument).unwrap_or(parameter))
        .collect()
}

/// The type of the value `argument` passes, when it is a constant, a local, or a field of a
/// tuple local, as a spread `*args` passes each item.
fn argument_type<'db>(
    db: &'db dyn salsa::Database,
    locals: &[LocalDeclaration<'db>],
    argument: &Argument<'db>,
) -> Option<Type<'db>> {
    let place = match argument {
        Argument::Owned(Operand::Constant(constant)) => return Some(constant.ty),
        Argument::Borrow(place)
        | Argument::InOut(place)
        | Argument::Spread(place)
        | Argument::Owned(Operand::Copy(place) | Operand::Move(place)) => place,
    };
    place_type(db, locals, place)
}

/// The type of the value at `place`, when it is a local, or is reached from one through fields of
/// tuples and items of lists, as `h` in `for h, n in pairs` is (roadmap 1.9.1380). The type of a
/// struct's field needs its declaration, which this crate does not see.
pub(crate) fn place_type<'db>(
    db: &'db dyn salsa::Database,
    locals: &[LocalDeclaration<'db>],
    place: &Place,
) -> Option<Type<'db>> {
    let mut ty = locals.get(place.local.index())?.ty;
    for projection in &place.projections {
        ty = match (projection, ty.kind(db)) {
            (Projection::Field(position), TypeKind::Tuple(items)) => {
                *items.get(*position as usize)?
            }
            (Projection::Index(_), TypeKind::List(item)) => *item,
            _ => return None,
        };
    }
    Some(ty)
}

/// The local `place` names when it is a whole local, with no field or index.
fn whole(place: &Place) -> Option<usize> {
    place.projections.is_empty().then_some(place.local.index())
}

/// The own type of the function `value` is: one named, or the one a local or a field of a tuple
/// local holds.
fn held<'db>(
    db: &'db dyn salsa::Database,
    body: &Body<'db>,
    value: &Operand<'db>,
) -> Option<Type<'db>> {
    match value {
        Operand::Constant(constant) => {
            matches!(constant.ty.kind(db), TypeKind::Function { .. }).then_some(constant.ty)
        }
        Operand::Copy(place) | Operand::Move(place) => function_of(db, body, place),
    }
}

/// The own type of the function `place` holds, when it is a local, or a field of a tuple
/// local, of such a type.
fn function_of<'db>(
    db: &'db dyn salsa::Database,
    body: &Body<'db>,
    place: &Place,
) -> Option<Type<'db>> {
    let ty = place_type(db, &body.locals, place)?;
    matches!(ty.kind(db), TypeKind::Function { .. }).then_some(ty)
}

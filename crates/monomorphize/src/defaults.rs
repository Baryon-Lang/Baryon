//! The defaults a call through a shorter `Callable` leaves out (the decision 0026 amendment of
//! 2026-12-20, card 201, roadmap 1.7.36). A function whose parameters past a `Callable`'s all
//! have defaults may be passed where that `Callable` is expected; a call of it through the
//! `Callable` passes only the `Callable`'s arguments. Once [`direct_calls`](crate::direct_calls)
//! has made that call direct, this pass adds the rest: each left-out parameter's default, from
//! the function that computes it (decision 0027), called before the call into a temporary that
//! is passed in the parameter's mode and dropped after it. A `Callable` parameter's default
//! that names a function is passed as that function, a constant, and becomes a type argument
//! of the call, as at a direct call.

use mir::{
    Argument, BasicBlock, BlockId, Body, Callee, Constant, ConstantValue, ErrorEdge, Local,
    LocalKind, Operand, Place, StatementKind, Terminator, TerminatorKind,
};
use source::Span;
use types::{Item, Mode, Type};

/// One parameter of a function, as [`extra_defaults`] needs it.
#[derive(Clone, Copy, Debug)]
pub struct Defaulted<'db> {
    /// The function that computes the parameter's default (decision 0027), or `None` when the
    /// parameter has none.
    pub default: Option<Item<'db>>,
    /// The parameter's type.
    pub ty: Type<'db>,
    /// How the argument is passed.
    pub mode: Mode,
    /// For a `Callable` parameter whose default names a module-level function, that
    /// function's own type: the call passes it as a constant and compiles the function at it,
    /// as a direct call that leaves the argument out does (decision 0026), rather than calling
    /// the default's function for a `Callable` value no backend can call (roadmap 1.9.1209).
    pub function: Option<Type<'db>>,
}

/// Adds the left-out defaults to each direct call in `body`, and its outlined `prange` bodies,
/// that passes fewer arguments than its function takes: a call through a shorter `Callable`.
/// `parameters` gives a function's parameters in order. The checker lets a function fit a
/// shorter `Callable` only when every parameter left out has a default and is not `InOut`. A
/// default's function raises what the function called declares, in the same order (lowering's
/// `defaults` module), so an error in one takes the call's own error path.
///
/// Cost: one visit of the body's calls, and one call of `parameters` per call that is short.
pub fn extra_defaults<'db>(
    body: &mut Body<'db>,
    parameters: &dyn Fn(Item<'db>) -> Vec<Defaulted<'db>>,
) {
    for outlined in &mut body.outlined {
        extra_defaults(outlined, parameters);
    }
    for index in 0..body.blocks.len() {
        let TerminatorKind::Call {
            callee: Callee::Function { item, .. },
            arguments,
            ..
        } = &body.blocks[index].terminator.kind
        else {
            continue;
        };
        let all = parameters(*item);
        if arguments.len() >= all.len() {
            continue;
        }
        let left_out = all[arguments.len()..].to_vec();
        add_defaults(body, index, &left_out);
    }
}

/// Puts a call of each of `left_out`'s default functions before the call that ends block
/// `index`, and passes and drops their values. When a default raises, those computed before it
/// are dropped on the way to where the call's own error goes, and the call is not made.
fn add_defaults<'db>(body: &mut Body<'db>, index: usize, left_out: &[Defaulted<'db>]) {
    let span = body.blocks[index].terminator.span;
    let unreachable = Terminator {
        kind: TerminatorKind::Unreachable,
        span,
    };
    // The original call moves to a block of its own, reached after every default is computed.
    let call = std::mem::replace(&mut body.blocks[index].terminator, unreachable.clone());
    let edge = match &call.kind {
        TerminatorKind::Call { error, .. } => error.clone(),
        _ => None,
    };
    let mut temporaries: Vec<Local> = Vec::new();
    let mut current = index;
    let mut extra = Vec::new();
    let mut functions = Vec::new();
    for parameter in left_out {
        if let Some(function) = parameter.function {
            extra.push(Argument::Owned(Operand::Constant(Constant {
                ty: function,
                value: ConstantValue::None,
            })));
            functions.push(function);
            continue;
        }
        let Some(default) = parameter.default else {
            body.blocks[current].terminator = call;
            return;
        };
        let temporary = body.push_local(parameter.ty, LocalKind::Temporary, span);
        let error = edge
            .as_ref()
            .map(|edge| dropped_first(body, &temporaries, edge, span));
        let next = body.push_block(unreachable.clone());
        body.blocks[current].terminator = Terminator {
            kind: TerminatorKind::Call {
                callee: Callee::Function {
                    item: default,
                    type_arguments: Vec::new(),
                },
                arguments: Vec::new(),
                destination: Place::from(temporary),
                target: next,
                error,
            },
            span,
        };
        temporaries.push(temporary);
        extra.push(match parameter.mode {
            Mode::Owned => Argument::Owned(Operand::Move(Place::from(temporary))),
            Mode::Borrow | Mode::InOut => Argument::Borrow(Place::from(temporary)),
        });
        current = next.index();
    }
    let Terminator {
        kind:
            TerminatorKind::Call {
                mut callee,
                mut arguments,
                destination,
                target,
                error,
            },
        ..
    } = call
    else {
        return;
    };
    arguments.extend(extra);
    // The functions passed for `Callable` parameters follow the type arguments of those the
    // call wrote, in parameter order, as at a direct call.
    if let Callee::Function { type_arguments, .. } = &mut callee {
        type_arguments.extend(functions);
    }
    // Each value is dropped on the way out, whichever way the call ends; one moved into an
    // `Owned` parameter is not dropped again (a `Drop` of a moved value does nothing before
    // drop elaboration).
    let after = drops(body, &temporaries, target, span);
    let error = error.map(|edge| dropped_first(body, &temporaries, &edge, span));
    body.blocks[current].terminator = Terminator {
        kind: TerminatorKind::Call {
            callee,
            arguments,
            destination,
            target: after,
            error,
        },
        span,
    };
}

/// The error path `edge` with `temporaries` dropped on the way.
fn dropped_first(
    body: &mut Body<'_>,
    temporaries: &[Local],
    edge: &ErrorEdge,
    span: Span,
) -> ErrorEdge {
    ErrorEdge {
        error: edge.error,
        target: drops(body, temporaries, edge.target, span),
    }
}

/// A new block that drops `temporaries` and goes on to `target`.
fn drops(body: &mut Body<'_>, temporaries: &[Local], target: BlockId, span: Span) -> BlockId {
    body.blocks.push(BasicBlock {
        statements: temporaries
            .iter()
            .map(|&temporary| mir::Statement {
                kind: StatementKind::Drop(Place::from(temporary)),
                span,
            })
            .collect(),
        terminator: Terminator {
            kind: TerminatorKind::Goto(target),
            span,
        },
    });
    BlockId::new(body.blocks.len() - 1)
}

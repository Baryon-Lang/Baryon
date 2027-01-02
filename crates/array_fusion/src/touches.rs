//! What a statement or a terminator does to one array: whether it reads it, drops or replaces it,
//! or leaves it alone. The `handed_on` module asks this to find the last read of an array.

use mir::{
    Argument, BasicBlock, BlockId, Callee, Elementwise, Local, Operand, Place, Rvalue,
    StatementKind, TerminatorKind,
};

/// What a statement or a terminator does to an array.
pub(crate) enum Touch {
    /// Nothing.
    None,
    /// It reads or changes the array, or a part of a value that may hold it.
    Use,
    /// It drops or replaces the array.
    End,
}

/// What the statements of `block` from `first` on do to the array at `place`, up to the first
/// that does anything.
pub(crate) fn walk(block: &BasicBlock<'_>, first: usize, place: &Place) -> Touch {
    for statement in block.statements.iter().skip(first) {
        match touch(&statement.kind, place) {
            Touch::None => {}
            found => return found,
        }
    }
    Touch::None
}

/// What `statement` does to the array at `place`.
pub(crate) fn touch(statement: &StatementKind<'_>, place: &Place) -> Touch {
    match statement {
        StatementKind::Drop(gone) if holds(gone, place) => Touch::End,
        StatementKind::Drop(gone) if !shares(gone, place) => Touch::None,
        StatementKind::Assign(into, value) => {
            if reads(value, place) {
                Touch::Use
            } else if holds(into, place) {
                Touch::End
            } else if shares(into, place) {
                Touch::Use
            } else {
                Touch::None
            }
        }
        _ if statement.locals().contains(&place.local) => Touch::Use,
        _ => Touch::None,
    }
}

/// Whether `terminator` uses the array at `place`.
pub(crate) fn uses_at_end(terminator: &TerminatorKind<'_>, place: &Place) -> bool {
    let given = |arguments: &[Argument<'_>]| {
        arguments.iter().any(|argument| match argument {
            Argument::Borrow(given) | Argument::InOut(given) | Argument::Spread(given) => {
                shares(given, place)
            }
            Argument::Owned(given) => names(given, place),
        })
    };
    match terminator {
        TerminatorKind::Call {
            callee,
            arguments,
            destination,
            ..
        } => {
            matches!(callee, Callee::Value(function) if names(function, place))
                || given(arguments)
                || (shares(destination, place) && !holds(destination, place))
        }
        TerminatorKind::ParallelFor {
            count,
            arguments,
            reductions,
            accumulations,
            ..
        } if reductions.is_empty() && accumulations.is_empty() => {
            names(count, place) || given(arguments)
        }
        _ => terminator.locals().contains(&place.local),
    }
}

/// Whether `terminator` puts a new value in the array at `place` on its way to `target`: the
/// result of a call.
pub(crate) fn fills(terminator: &TerminatorKind<'_>, target: usize, place: &Place) -> bool {
    matches!(
        terminator,
        TerminatorKind::Call { destination, target: next, error, .. }
            if holds(destination, place)
                && next.index() == target
                && error.as_ref().is_none_or(|edge| edge.target != *next)
    )
}

/// The blocks that `terminator` goes to.
pub(crate) fn ways_on(terminator: &TerminatorKind<'_>) -> Vec<usize> {
    let targets: Vec<BlockId> = match terminator {
        TerminatorKind::Goto(target) | TerminatorKind::Assert { target, .. } => vec![*target],
        TerminatorKind::Branch {
            then, otherwise, ..
        } => vec![*then, *otherwise],
        TerminatorKind::Switch {
            cases, otherwise, ..
        } => {
            let cases = cases.iter().map(|&(_, target)| target);
            cases.chain([*otherwise]).collect()
        }
        TerminatorKind::Call { target, error, .. }
        | TerminatorKind::ParallelFor {
            target,
            device: error,
            ..
        } => {
            let edge = error.iter().map(|edge| edge.target);
            edge.chain([*target]).collect()
        }
        TerminatorKind::Return | TerminatorKind::Raise(_) | TerminatorKind::Unreachable => {
            Vec::new()
        }
    };
    targets.into_iter().map(BlockId::index).collect()
}

/// Whether `value` reads the array at `place`, or may.
pub(crate) fn reads(value: &Rvalue<'_>, place: &Place) -> bool {
    match value {
        Rvalue::Use(operand) => names(operand, place),
        Rvalue::Aggregate(_, operands) => operands.iter().any(|operand| names(operand, place)),
        Rvalue::Length(read, _) => shares(read, place),
        Rvalue::Elementwise(tree) => tree_reads(tree, place),
        _ => StatementKind::Assign(Local::RETURN.into(), value.clone())
            .locals()
            .contains(&place.local),
    }
}

/// Whether a leaf of the whole-array expression `tree` reads the array at `place`.
pub(crate) fn tree_reads(tree: &Elementwise<'_>, place: &Place) -> bool {
    match tree {
        Elementwise::Leaf(operand) => names(operand, place),
        Elementwise::Unary(_, operand) | Elementwise::Fused(operand, _) => {
            tree_reads(operand, place)
        }
        Elementwise::Binary(_, left, right) => tree_reads(left, place) || tree_reads(right, place),
        Elementwise::Call(call) => call
            .arguments
            .iter()
            .any(|argument| tree_reads(argument, place)),
    }
}

/// Whether `operand` names the array at `place`, a part of it or a value that holds it.
pub(crate) fn names(operand: &Operand<'_>, place: &Place) -> bool {
    match operand {
        Operand::Copy(read) | Operand::Move(read) => shares(read, place),
        Operand::Constant(_) => false,
    }
}

/// Whether `whole` is `place` or a value that holds it.
pub(crate) fn holds(whole: &Place, place: &Place) -> bool {
    whole.local == place.local && place.projections.starts_with(&whole.projections)
}

/// Whether one of the two places is the other or a part of it.
pub(crate) fn shares(one: &Place, other: &Place) -> bool {
    holds(one, other) || holds(other, one)
}

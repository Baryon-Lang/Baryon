//! Finds one temporary that can be fused, and fuses it.

use mir::{
    BasicBlock, Body, Elementwise, Local, LocalKind, Operand, Place, Rvalue, Statement,
    StatementKind, UnaryOperator,
};
use source::Span;
use types::{Primitive, TypeKind};

/// Where a temporary's whole-array expression is, and the statement that stores it.
struct Definition<'db> {
    /// The statements to remove: the one computing the expression, and, when it computes into
    /// an unnamed temporary moved into a named variable, the move, `t = move _8`.
    removed: Vec<usize>,
    /// The expression.
    tree: Elementwise<'db>,
    /// The span of the statement that computes it.
    span: Span,
}

/// Fuses one temporary in `block` into the statement that reads it, and says whether it did.
/// `mentions` counts how often each local of `body` is named anywhere in it.
pub(crate) fn fuse_one(
    db: &dyn salsa::Database,
    body: &mut Body<'_>,
    block: usize,
    mentions: &[usize],
) -> bool {
    let statements = &body.blocks[block].statements;
    for (position, statement) in statements.iter().enumerate() {
        let StatementKind::Assign(_, Rvalue::Elementwise(tree)) = &statement.kind else {
            continue;
        };
        for candidate in whole_leaves(tree) {
            let Some(definition) = definition(db, body, block, position, candidate, mentions)
            else {
                continue;
            };
            replace(&mut body.blocks[block], position, candidate, definition);
            return true;
        }
    }
    false
}

/// The local of every leaf of `tree` that reads a whole local, `copy _5` or `move _5`, outside
/// fused subexpressions.
fn whole_leaves(tree: &Elementwise<'_>) -> Vec<Local> {
    match tree {
        Elementwise::Leaf(Operand::Copy(place) | Operand::Move(place))
            if place.projections.is_empty() =>
        {
            vec![place.local]
        }
        Elementwise::Leaf(_) | Elementwise::Fused(..) => Vec::new(),
        Elementwise::Unary(_, operand) => whole_leaves(operand),
        Elementwise::Binary(_, left, right) => {
            let mut leaves = whole_leaves(left);
            leaves.extend(whole_leaves(right));
            leaves
        }
        Elementwise::Call(call) => call.arguments.iter().flat_map(whole_leaves).collect(),
    }
}

/// Whether `local` is a variable or an unnamed temporary that holds an array of floats or
/// complex numbers, the only locals that are fused.
pub(crate) fn is_fusible(db: &dyn salsa::Database, body: &Body<'_>, local: Local) -> bool {
    body.locals.get(local.index()).is_some_and(|declaration| {
        matches!(
            declaration.kind,
            LocalKind::Variable { .. } | LocalKind::Temporary
        ) && has_float_elements(db, declaration.ty)
    })
}

/// The definition of `temporary`, read by the statement at `use_at` of `block`, when it can be
/// fused there:
///
/// 1. it is a variable or an unnamed temporary of a `float` or `complex` array type, and no
///    operation in its expression works on integers (`can_panic`), so none can panic, and
///    computing its elements later, between the reader's, changes nothing anyone can see;
/// 2. it is assigned once in the whole body, earlier in the same block, a whole-array
///    expression either directly or through an unnamed temporary that holds nothing else;
/// 3. apart from that assignment and its drops, it is named once in the whole body, by the
///    reader, so its value is needed nowhere else;
/// 4. no statement between the assignment and the reader names a local the expression reads,
///    so the expression gives the same elements when the reader computes them. A lent local
///    ([`Body::lent`]) shares its value with a name this cannot see, so it is never moved.
fn definition<'db>(
    db: &dyn salsa::Database,
    body: &Body<'db>,
    block: usize,
    use_at: usize,
    temporary: Local,
    mentions: &[usize],
) -> Option<Definition<'db>> {
    if !is_fusible(db, body, temporary) {
        return None;
    }
    let statements = &body.blocks[block].statements;
    let assigned_at = statements[..use_at]
        .iter()
        .rposition(|statement| assigns(statement, temporary))?;
    let (removed, tree, span) = match &statements[assigned_at].kind {
        StatementKind::Assign(_, Rvalue::Elementwise(tree)) => {
            (vec![assigned_at], tree, statements[assigned_at].span)
        }
        StatementKind::Assign(_, Rvalue::Use(Operand::Move(source)))
            if source.projections.is_empty()
                && body.locals.get(source.local.index())?.kind == LocalKind::Temporary
                && mentions.get(source.local.index()) == Some(&2) =>
        {
            let computed_at = statements[..assigned_at]
                .iter()
                .rposition(|statement| assigns(statement, source.local))?;
            let StatementKind::Assign(_, Rvalue::Elementwise(tree)) = &statements[computed_at].kind
            else {
                return None;
            };
            (
                vec![computed_at, assigned_at],
                tree,
                statements[computed_at].span,
            )
        }
        _ => return None,
    };
    if can_panic(db, body, tree) {
        return None;
    }
    let drops = count_drops(body, temporary);
    if mentions.get(temporary.index()) != Some(&(drops + 2)) {
        return None;
    }
    let read = read_locals(&statements[removed[0]]);
    if read.iter().any(|local| body.lent.contains(local)) {
        return None;
    }
    let untouched = statements[removed[0] + 1..use_at]
        .iter()
        .enumerate()
        .filter(|&(offset, _)| !removed.contains(&(removed[0] + 1 + offset)))
        .all(|(offset, statement)| {
            let named = statement.kind.locals();
            let before_assignment = removed[0] + 1 + offset < assigned_at;
            let drops_old_value = before_assignment && is_drop_of(statement, temporary);
            drops_old_value
                || !named
                    .iter()
                    .any(|local| *local == temporary || read.contains(local))
        });
    untouched.then(|| Definition {
        removed,
        tree: (**tree).clone(),
        span,
    })
}

/// Whether `ty` is a float or complex number.
fn is_float(db: &dyn salsa::Database, ty: types::Type<'_>) -> bool {
    matches!(
        ty.kind(db),
        TypeKind::Primitive(Primitive::Float(_) | Primitive::Complex(_))
    )
}

/// Whether `ty` is an array of floats or complex numbers.
fn has_float_elements(db: &dyn salsa::Database, ty: types::Type<'_>) -> bool {
    let element = match ty.kind(db) {
        TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. } => *element,
        _ => return false,
    };
    is_float(db, element)
}

/// Whether an operation in `tree` may panic: a `+`, `-`, `*`, `//`, `%`, `**` or another
/// operation on integers, or `-x` on one, which can divide by zero or overflow, or a call
/// that converts its float result to an integer, `math.floor(a)`. A float
/// result can hold such a part, `math.sin(a // b)`, and fused it would run only for the
/// reader's elements, never when the reader has none (roadmap 1.9.1133, Neon's issue #1551).
/// An operand whose type is not known here counts as an integer.
fn can_panic<'db>(db: &dyn salsa::Database, body: &Body<'db>, tree: &Elementwise<'db>) -> bool {
    let on_integers = |operand: &Elementwise<'db>| {
        !element_type(body, operand)
            .is_some_and(|ty| has_float_elements(db, ty) || is_float(db, ty))
    };
    match tree {
        Elementwise::Leaf(_) => false,
        Elementwise::Unary(operator, operand) => {
            *operator == UnaryOperator::Negate && on_integers(operand)
                || can_panic(db, body, operand)
        }
        Elementwise::Binary(_, left, right) => {
            on_integers(left) || can_panic(db, body, left) || can_panic(db, body, right)
        }
        Elementwise::Fused(inner, _) => can_panic(db, body, inner),
        // `math.floor(a)` converts each float it computes to an integer, which panics on a NaN,
        // an infinity or a value past the integer's range (roadmap 1.9.471, issue #1625).
        Elementwise::Call(call) => {
            !is_float(db, call.result)
                || call
                    .arguments
                    .iter()
                    .any(|argument| can_panic(db, body, argument))
        }
    }
}

/// The type of the values `tree` works on, an array type or a number type: its first leaf's,
/// or a call's result. `None` for a leaf that reads part of a local.
fn element_type<'db>(body: &Body<'db>, tree: &Elementwise<'db>) -> Option<types::Type<'db>> {
    match tree {
        Elementwise::Leaf(Operand::Constant(constant)) => Some(constant.ty),
        Elementwise::Leaf(Operand::Copy(place) | Operand::Move(place)) => place
            .projections
            .is_empty()
            .then(|| body.locals.get(place.local.index()).map(|local| local.ty))
            .flatten(),
        Elementwise::Unary(_, operand) => element_type(body, operand),
        Elementwise::Binary(_, left, _) => element_type(body, left),
        Elementwise::Fused(inner, _) => element_type(body, inner),
        Elementwise::Call(call) => Some(call.result),
    }
}

/// Whether `statement` assigns the whole of `local`.
pub(crate) fn assigns(statement: &Statement<'_>, local: Local) -> bool {
    matches!(&statement.kind, StatementKind::Assign(place, _) if *place == Place::from(local))
}

/// Whether `statement` drops the whole of `local`.
fn is_drop_of(statement: &Statement<'_>, local: Local) -> bool {
    matches!(&statement.kind, StatementKind::Drop(place) if *place == Place::from(local))
}

/// How many statements of `body` drop the whole of `local`.
fn count_drops(body: &Body<'_>, local: Local) -> usize {
    body.blocks
        .iter()
        .flat_map(|block| &block.statements)
        .filter(|statement| is_drop_of(statement, local))
        .count()
}

/// The locals the statement that computes a temporary reads: every local it names but the
/// temporary it assigns, which comes first.
fn read_locals(statement: &Statement<'_>) -> Vec<Local> {
    statement.kind.locals().into_iter().skip(1).collect()
}

/// Puts `definition`'s expression, fused, in place of the leaf that reads `temporary` in the
/// statement at `use_at`, and removes the statements that computed and stored it.
fn replace<'db>(
    block: &mut BasicBlock<'db>,
    use_at: usize,
    temporary: Local,
    definition: Definition<'db>,
) {
    if let StatementKind::Assign(_, Rvalue::Elementwise(tree)) = &mut block.statements[use_at].kind
    {
        let fused = Elementwise::Fused(Box::new(definition.tree), definition.span);
        substitute(tree, temporary, &mut Some(fused));
    }
    for &position in definition.removed.iter().rev() {
        block.statements.remove(position);
    }
}

/// Replaces the leaf of `tree` that reads the whole of `temporary` with `fused`, taken once.
fn substitute<'db>(
    tree: &mut Elementwise<'db>,
    temporary: Local,
    fused: &mut Option<Elementwise<'db>>,
) {
    match tree {
        Elementwise::Leaf(Operand::Copy(place) | Operand::Move(place))
            if *place == Place::from(temporary) =>
        {
            if let Some(replacement) = fused.take() {
                *tree = replacement;
            }
        }
        Elementwise::Leaf(_) | Elementwise::Fused(..) => {}
        Elementwise::Unary(_, operand) => substitute(operand, temporary, fused),
        Elementwise::Binary(_, left, right) => {
            substitute(left, temporary, fused);
            substitute(right, temporary, fused);
        }
        Elementwise::Call(call) => {
            for argument in &mut call.arguments {
                substitute(argument, temporary, fused);
            }
        }
    }
}

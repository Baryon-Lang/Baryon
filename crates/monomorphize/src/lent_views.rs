//! Views passed as `InOut` arguments without a copy (roadmap 1.9.2261).
//!
//! Lowering passes `a[1:n]` to an `InOut` parameter as a copy of its elements that it writes back
//! after the call, because the callee may give its parameter a whole new array: that frees the
//! array it had, and a view owns no memory to free. Most callees only write elements. For one that
//! never replaces its parameter, and passes it on only to others that do not, the copy has no
//! purpose, and [`lend_views`] passes the view itself, as a read-only argument is passed.
//!
//! No program can tell the two apart by its results. The exclusivity check has already refused a
//! call that reaches the same array another way, so nothing reads the elements between the
//! callee's writes and the end of the call, and an error the callee raises finds the elements it
//! had written in the view either way.
//!
//! A view that takes neighbouring elements is lent; one that skips, such as a column `m[:, j]`,
//! `a[::2]` or `m.T`, is still copied. The copy costs one pass each way, but a function that goes
//! over the elements many times reads several at once from it, which it cannot through a stride:
//! adding to the columns of a matrix 100 times over took 0.09 s with the copies and 0.66 s without.
//!
//! The question is asked of an instance's body, where every call names the function it runs, so a
//! call through a trait or a `Callable` is answered as any other. [`parameter_use`] reads one body;
//! the driver follows the calls it reports, since only an application knows every function.

use mir::{
    Argument, BlockId, Body, Callee, ConstantValue, Elementwise, Local, LocalKind, Operand, Place,
    Projection, Rvalue, SliceIndex, StatementKind, TerminatorKind,
};
use types::{Item, Type};

/// A parameter of an instance: the function, its type arguments, and the parameter's position.
pub type Parameter<'db> = (Item<'db>, Vec<Type<'db>>, usize);

/// Whether an instance may give one of its `InOut` parameters a whole new array, itself or through
/// a function it passes the parameter on to. The application builds it from [`parameter_use`].
pub type Replaces<'a, 'db> = dyn Fn(&Parameter<'db>) -> bool + 'a;

/// What a body does with one of its `InOut` parameters as a whole.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub enum ParameterUse<'db> {
    /// It may give the parameter another array, or move the one it has away.
    Replaced,
    /// It only reads and writes elements, and passes the parameter whole to these parameters.
    PassedTo(Vec<Parameter<'db>>),
}

/// What `body` does with its parameter at `position`, counted from 0. Assigning, moving or
/// dropping the parameter replaces it, and so does passing it whole to a function the language
/// provides, which may count on an array of its own. `body` is an instance's, after
/// [`trait_calls`](crate::trait_calls) and [`direct_calls`](crate::direct_calls) and before drop
/// elaboration.
///
/// Cost: one pass over the body and its `prange` bodies that take the parameter.
///
/// ```
/// use mir::{Body, LocalKind, Operand, Place, Rvalue, Statement, StatementKind, Terminator,
///     TerminatorKind};
/// use monomorphize::{ParameterUse, parameter_use};
/// use source::{FileId, Span};
/// use types::{Float, Mode, Primitive, Type, TypeKind};
///
/// # #[salsa::db]
/// # #[derive(Clone, Default)]
/// # struct Database { storage: salsa::Storage<Self> }
/// # #[salsa::db]
/// # impl salsa::Database for Database {}
/// let database = Database::default();
/// let span = Span::new(FileId::from_index(0), 0, 1);
/// let element = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
/// let array = Type::new(&database, TypeKind::Array { element, rank: 1 });
/// let mut body = Body::new(Type::new(&database, TypeKind::None), span);
/// let parameter = |name: &str, mode| LocalKind::Parameter { name: name.into(), mode };
/// let a = body.push_local(array, parameter("a", Mode::InOut), span);
/// let b = body.push_local(array, parameter("b", Mode::Owned), span);
/// let entry = body.push_block(Terminator { kind: TerminatorKind::Return, span });
/// assert_eq!(parameter_use(&body, 0), ParameterUse::PassedTo(Vec::new()));
///
/// // `a = b` gives the parameter another array.
/// let moved = Rvalue::Use(Operand::Move(Place::from(b)));
/// body.blocks[entry.index()].statements.push(Statement {
///     kind: StatementKind::Assign(Place::from(a), moved),
///     span,
/// });
/// assert_eq!(parameter_use(&body, 0), ParameterUse::Replaced);
/// ```
#[must_use]
pub fn parameter_use<'db>(body: &Body<'db>, position: usize) -> ParameterUse<'db> {
    let mut passed = Vec::new();
    if keeps(body, Local::new(position + 1), &mut passed) {
        ParameterUse::PassedTo(passed)
    } else {
        ParameterUse::Replaced
    }
}

/// Whether `body` never replaces the array its local `array` holds, adding to `passed` each
/// parameter it passes the array to whole.
fn keeps<'db>(body: &Body<'db>, array: Local, passed: &mut Vec<Parameter<'db>>) -> bool {
    let whole = |place: &Place| place.local == array && place.projections.is_empty();
    if body.lent.contains(&array) {
        return false;
    }
    for block in &body.blocks {
        for statement in &block.statements {
            let kept = match &statement.kind {
                StatementKind::Assign(place, value) => !whole(place) && !moves(value, array),
                StatementKind::Drop(place) => !whole(place),
                StatementKind::Accumulate { .. } => true,
            };
            if !kept {
                return false;
            }
        }
        match &block.terminator.kind {
            TerminatorKind::Call {
                callee,
                arguments,
                destination,
                error,
                ..
            } => {
                if whole(destination) || error.as_ref().is_some_and(|edge| edge.error == array) {
                    return false;
                }
                for (position, argument) in arguments.iter().enumerate() {
                    match argument {
                        Argument::Owned(Operand::Move(place)) if place.local == array => {
                            return false;
                        }
                        Argument::InOut(place) if whole(place) => {
                            let Callee::Function {
                                item,
                                type_arguments,
                            } = callee
                            else {
                                return false;
                            };
                            passed.push((*item, type_arguments.clone(), position));
                        }
                        _ => {}
                    }
                }
            }
            TerminatorKind::ParallelFor {
                body: outlined,
                arguments,
                accumulations,
                ..
            } => {
                // An accumulated array is combined by the runtime, which this does not follow.
                if accumulations.iter().any(whole) {
                    return false;
                }
                let Some(inner) = body.outlined.get(*outlined as usize) else {
                    return false;
                };
                for (position, argument) in arguments.iter().enumerate() {
                    // The body's first parameter is the iteration number.
                    let kept = match argument {
                        Argument::InOut(place) if whole(place) => {
                            keeps(inner, Local::new(position + 2), passed)
                        }
                        Argument::Owned(Operand::Move(place)) => place.local != array,
                        _ => true,
                    };
                    if !kept {
                        return false;
                    }
                }
            }
            TerminatorKind::Raise(Operand::Move(place)) if place.local == array => return false,
            _ => {}
        }
    }
    true
}

/// Whether computing `value` moves `array`, or makes a second handle on all of it, as lending a
/// branch of a conditional does, which could then be passed on under another name.
fn moves(value: &Rvalue<'_>, array: Local) -> bool {
    let moved =
        |operand: &Operand<'_>| matches!(operand, Operand::Move(place) if place.local == array);
    match value {
        Rvalue::Use(Operand::Copy(place)) => place.local == array && place.projections.is_empty(),
        Rvalue::Use(operand)
        | Rvalue::Unary(_, operand)
        | Rvalue::Convert(operand, _)
        | Rvalue::Reinterpret(operand, _) => moved(operand),
        Rvalue::Binary(_, left, right) | Rvalue::CheckedBinary(_, left, right) => {
            moved(left) || moved(right)
        }
        Rvalue::Aggregate(_, operands)
        | Rvalue::NewArray(_, operands)
        | Rvalue::ZeroedArray(_, operands)
        | Rvalue::Reshaped(_, operands) => operands.iter().any(moved),
        Rvalue::Elementwise(tree) => tree_moves(tree, array),
        Rvalue::Length(..)
        | Rvalue::Stride(..)
        | Rvalue::IsPresent(_)
        | Rvalue::ErrorIndex(_)
        | Rvalue::MemberIndex(_)
        | Rvalue::Format(_) => false,
    }
}

/// Whether a leaf of the whole-array expression `tree` moves `array`.
fn tree_moves(tree: &Elementwise<'_>, array: Local) -> bool {
    match tree {
        Elementwise::Leaf(operand) => {
            matches!(operand, Operand::Move(place) if place.local == array)
        }
        Elementwise::Unary(_, tree) | Elementwise::Fused(tree, _) => tree_moves(tree, array),
        Elementwise::Binary(_, left, right) => tree_moves(left, array) || tree_moves(right, array),
        Elementwise::Call(call) => call.arguments.iter().any(|tree| tree_moves(tree, array)),
    }
}

/// Passes each view that `body` gives an `InOut` parameter as a copy, `write(a[1:n])`, itself,
/// unless it skips elements or `replaces` says that the function may give that parameter another
/// array. The copy, the
/// writing back after the call and the drop are taken out. Run it on an instance's body where
/// [`parameter_use`] is asked, before drop elaboration.
///
/// A view in a `prange` body is passed the same way. Calls of a function held in a value are left
/// as they are.
///
/// Cost: one pass over the calls, and one over the body per view passed.
///
/// ```
/// use mir::{Body, Terminator, TerminatorKind};
/// use source::{FileId, Span};
/// use types::{Type, TypeKind};
///
/// # #[salsa::db]
/// # #[derive(Clone, Default)]
/// # struct Database { storage: salsa::Storage<Self> }
/// # #[salsa::db]
/// # impl salsa::Database for Database {}
/// let database = Database::default();
/// let span = Span::new(FileId::from_index(0), 0, 1);
/// let mut body = Body::new(Type::new(&database, TypeKind::None), span);
/// body.push_block(Terminator { kind: TerminatorKind::Return, span });
///
/// // A body that passes no view is left as it is.
/// let before = body.clone();
/// monomorphize::lend_views(&mut body, &|_| false);
/// assert_eq!(body, before);
/// ```
pub fn lend_views<'db>(body: &mut Body<'db>, replaces: &Replaces<'_, 'db>) {
    for outlined in &mut body.outlined {
        lend_views(outlined, replaces);
    }
    for block in 0..body.blocks.len() {
        let TerminatorKind::Call {
            callee:
                Callee::Function {
                    item,
                    type_arguments,
                },
            arguments,
            ..
        } = &body.blocks[block].terminator.kind
        else {
            continue;
        };
        let lent: Vec<(usize, Local, Place)> = arguments
            .iter()
            .enumerate()
            .filter_map(|(position, argument)| {
                let Argument::InOut(place) = argument else {
                    return None;
                };
                let view = copied_view(body, place, BlockId::new(block))
                    .filter(|view| takes_neighbours(body, view))?;
                let parameter = (*item, type_arguments.clone(), position);
                (!replaces(&parameter)).then_some((position, place.local, view))
            })
            .collect();
        for (position, copy, view) in lent {
            for block in &mut body.blocks {
                block
                    .statements
                    .retain(|statement| !concerns(&statement.kind, copy));
            }
            if let TerminatorKind::Call { arguments, .. } = &mut body.blocks[block].terminator.kind
            {
                arguments[position] = Argument::InOut(view);
            }
        }
    }
}

/// The view that `passed`, an `InOut` argument of the call that ends `call`, stands for: `passed`
/// is an unnamed temporary that one statement fills with the view's elements, that the call takes,
/// and that is otherwise only written back into the same view and dropped. `None` for any other
/// argument.
fn copied_view(body: &Body<'_>, passed: &Place, call: BlockId) -> Option<Place> {
    let copy = passed.local;
    if !passed.projections.is_empty() || body.locals[copy.index()].kind != LocalKind::Temporary {
        return None;
    }
    let mut view: Option<&Place> = None;
    let mut written_back: Vec<&Place> = Vec::new();
    for (id, block) in body.blocks.iter().enumerate() {
        for statement in &block.statements {
            match &statement.kind {
                StatementKind::Assign(place, Rvalue::Elementwise(tree)) => match &**tree {
                    Elementwise::Leaf(Operand::Copy(from))
                        if *place == Place::from(copy) && from.is_view() && view.is_none() =>
                    {
                        view = Some(from);
                        continue;
                    }
                    Elementwise::Leaf(Operand::Copy(from)) if *from == Place::from(copy) => {
                        written_back.push(place);
                        continue;
                    }
                    _ => {}
                },
                StatementKind::Drop(place) if *place == Place::from(copy) => continue,
                _ => {}
            }
            if concerns(&statement.kind, copy) {
                return None;
            }
        }
        let named = block.terminator.kind.locals();
        let expected = usize::from(id == call.index());
        if named.iter().filter(|&&local| local == copy).count() != expected {
            return None;
        }
    }
    let view = view?;
    (!written_back.is_empty() && written_back.iter().all(|&place| place == view))
        .then(|| view.clone())
}

/// Whether the last dimension of `view` takes elements that lie next to each other wherever those
/// of the array it views do: `a[1:n]`, `m[i, :]`, `m[2:4, 1:]` and a reshape, but not `m[:, j]`,
/// `a[::2]`, `a[:, None]` or `m.T`.
fn takes_neighbours(body: &Body<'_>, view: &Place) -> bool {
    view.projections.iter().all(|step| match step {
        Projection::Slice(dimensions) => matches!(
            dimensions.last(),
            Some(SliceIndex::Range { step, .. }) if is_one(body, *step)
        ),
        Projection::Transpose(_) => false,
        _ => true,
    })
}

/// Whether the constant 1 is all that `body` ever assigns to `local`.
fn is_one(body: &Body<'_>, local: Local) -> bool {
    let mut assigned = body
        .blocks
        .iter()
        .flat_map(|block| &block.statements)
        .filter_map(|statement| match &statement.kind {
            StatementKind::Assign(place, value) if *place == Place::from(local) => Some(value),
            _ => None,
        })
        .peekable();
    assigned.peek().is_some()
        && assigned.all(|value| {
            matches!(value, Rvalue::Use(Operand::Constant(constant))
                if constant.value == ConstantValue::Integer(1))
        })
}

/// Whether `statement` names `local`.
fn concerns(statement: &StatementKind<'_>, local: Local) -> bool {
    statement.locals().contains(&local)
}

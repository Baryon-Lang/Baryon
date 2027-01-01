//! Which members of a union a program can hold (roadmap 4.2.19.3): an arm of a `match`, or of a
//! method call on a union, for a struct that no compiled code makes can never run, so what it
//! calls is not compiled. A compound model may hold any of the library's models, for example, and
//! a program that adds two pays for those two alone.
//!
//! The rule errs on the side of compiling. A struct counts as made when compiled code builds one,
//! gives one of its fields a value, or calls a built-in that could give one that it was not
//! passed. Only a switch whose tag is read just before it, from a union whose type is known, loses
//! arms, and an arm that is cut panics if it is reached, so a mistake here stops a program and
//! never makes it read the wrong memory.
//!
//! The writers of pictures that a program cannot ask for go the same way, and some readers (the
//! [`saved_files`] module).

use super::saved_files::{self, Endings};
use mir::{
    Argument, BlockId, Body, Builtin, Callee, Check, Constant, ConstantValue, Operand, Place,
    Projection, Rvalue, StatementKind, Terminator, TerminatorKind,
};
use std::collections::HashSet;
use types::{Declared, Nominal, Primitive, Type, TypeDb, TypeKind};

/// What the panic of an arm that was cut says. No program can reach one unless the rule above has
/// missed a way to make a struct, so it asks for a report.
const LEFT_OUT: &str = "this `match` met a struct the compiler left out; please report this as a \
                        bug in Baryon";

/// What the panic of a writer of pictures that was cut says.
const UNASKED: &str = "this picture's format was left out by the compiler; please report this as a \
                       bug in Baryon";

/// The structs that the code compiled so far makes, and the pictures it saves.
pub(super) struct Made<'a, 'db> {
    /// What reads the types of the places met.
    types: Places<'a, 'db>,
    /// The structs made, each at its type arguments.
    structs: HashSet<Type<'db>>,
    /// The endings of the pictures.
    endings: Endings,
}

/// What one reading of a body found: which of its blocks can run, and what those that cannot are
/// for.
#[derive(Default)]
pub(super) struct Reach<'db> {
    /// Whether each block can run, by its position; the outlined bodies' blocks are not counted.
    pub(super) blocks: Vec<bool>,
    /// The structs that a switch has an arm for and nothing makes, in the order met.
    pub(super) unmade: Vec<Type<'db>>,
    /// The marks of writers of pictures for endings that nothing asks for, in the order met.
    pub(super) unasked: Vec<String>,
}

impl Reach<'_> {
    /// Whether every block can run, whatever else is compiled.
    pub(super) fn is_whole(&self) -> bool {
        self.unmade.is_empty() && self.unasked.is_empty()
    }
}

impl<'a, 'db> Made<'a, 'db> {
    /// Nothing made yet.
    pub(super) fn new(
        db: &'db dyn TypeDb,
        declared: &'a dyn Fn(&Nominal<'db>) -> Declared<'db>,
    ) -> Self {
        Self {
            types: Places { db, declared },
            structs: HashSet::new(),
            endings: Endings::default(),
        }
    }

    /// How many structs are made and endings asked for, which only grows.
    pub(super) fn count(&self) -> usize {
        self.structs.len() + self.endings.count()
    }

    /// The blocks of `body` that can run, given what is made so far.
    pub(super) fn reach(&self, body: &Body<'db>) -> Reach<'db> {
        reach(
            &self.types,
            body,
            &|member| !self.structs.contains(&member),
            &|mark| !self.endings.ask(mark),
        )
    }

    /// Adds what the blocks of `body` that `reach` says can run make, and what its outlined bodies
    /// make.
    pub(super) fn add(&mut self, body: &Body<'db>, reach: &Reach<'db>) {
        for outlined in &body.outlined {
            let all = Reach {
                blocks: vec![true; outlined.blocks.len()],
                ..Reach::default()
            };
            self.add(outlined, &all);
        }
        for (block, _) in body
            .blocks
            .iter()
            .zip(&reach.blocks)
            .filter(|(_, runs)| **runs)
        {
            for statement in &block.statements {
                if let StatementKind::Assign(place, rvalue) = &statement.kind {
                    self.set(body, place);
                    match rvalue {
                        Rvalue::Aggregate(ty, _)
                            if matches!(ty.kind(self.types.db), TypeKind::Struct(_)) =>
                        {
                            self.structs.insert(*ty);
                        }
                        Rvalue::NewArray(ty, _) | Rvalue::Reshaped(ty, _) => self.hold(*ty),
                        _ => {}
                    }
                }
            }
            if let TerminatorKind::Call {
                callee,
                arguments,
                destination,
                error,
                ..
            } = &block.terminator.kind
            {
                self.set(body, destination);
                (self.endings).add(self.types.db, body, &block.terminator.kind);
                if !matches!(
                    callee,
                    Callee::Function { .. } | Callee::Builtin(Builtin::Copy)
                ) {
                    let error = error.as_ref().map(|edge| Place::from(edge.error));
                    self.given(body, arguments, [Some(destination), error.as_ref()]);
                }
            }
        }
    }

    /// Adds each struct a field of which `place` is: one may be built by setting its fields.
    fn set(&mut self, body: &Body<'db>, place: &Place) {
        for (position, projection) in place.projections.iter().enumerate() {
            if matches!(projection, Projection::Field(_))
                && let Some(ty) = self.types.of(body, place, position)
                && matches!(ty.kind(self.types.db), TypeKind::Struct(_))
            {
                self.structs.insert(ty);
            }
        }
    }

    /// Adds the structs that a built-in called with `arguments` may make: those its `results`, or
    /// an argument it may change, can hold and no argument it was passed holds. One that an
    /// argument holds was made before.
    fn given(
        &mut self,
        body: &Body<'db>,
        arguments: &[Argument<'db>],
        results: [Option<&Place>; 2],
    ) {
        let ty = |place: &Place| self.types.of(body, place, place.projections.len());
        let mut passed = HashSet::new();
        let mut made = HashSet::new();
        for argument in arguments {
            match argument {
                Argument::Borrow(place)
                | Argument::Spread(place)
                | Argument::Owned(Operand::Copy(place) | Operand::Move(place)) => {
                    if let Some(ty) = ty(place) {
                        self.types.structs(ty, false, &mut passed);
                    }
                }
                Argument::InOut(place) => {
                    if let Some(ty) = ty(place) {
                        self.types.structs(ty, false, &mut made);
                    }
                }
                Argument::Owned(Operand::Constant(_)) => {}
            }
        }
        for place in results.into_iter().flatten() {
            if let Some(ty) = ty(place) {
                self.types.structs(ty, true, &mut made);
            }
        }
        self.structs
            .extend(made.into_iter().filter(|ty| !passed.contains(ty)));
    }

    /// Adds every struct that a value of type `ty` can hold.
    fn hold(&mut self, ty: Type<'db>) {
        self.types.structs(ty, true, &mut self.structs);
    }
}

/// `body` without the arms for the structs `unmade`, which nothing makes, and without what follows
/// the marks `unasked`: each goes to a block that panics with [`LEFT_OUT`] or [`UNASKED`], and a
/// block that only these reach is empty.
pub(super) fn cut<'db>(
    db: &'db dyn TypeDb,
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
    body: &Body<'db>,
    unmade: &[Type<'db>],
    unasked: &[String],
) -> Body<'db> {
    let types = Places { db, declared };
    let is_unasked = |mark: &str| unasked.iter().any(|other| other == mark);
    let reach = reach(
        &types,
        body,
        &|member| unmade.contains(&member),
        &is_unasked,
    );
    let marks: Vec<bool> = (body.blocks.iter())
        .map(|block| {
            saved_files::mark(db, body, &block.terminator.kind)
                .is_some_and(|mark| is_unasked(&mark))
        })
        .collect();
    let mut body = body.clone();
    let count = body.blocks.len();
    for index in 0..count {
        let block = &mut body.blocks[index];
        if !reach.blocks[index] {
            block.statements.clear();
            block.terminator.kind = TerminatorKind::Unreachable;
        }
    }
    for (index, &is_marked) in marks.iter().enumerate() {
        let targets = successors(&body.blocks[index].terminator.kind);
        if !reach.blocks[index] || targets.iter().all(|target| reach.blocks[target.index()]) {
            continue;
        }
        let span = body.blocks[index].terminator.span;
        let after = body.push_block(Terminator {
            kind: TerminatorKind::Unreachable,
            span,
        });
        let never = Constant {
            ty: Type::new(db, TypeKind::Primitive(Primitive::Bool)),
            value: ConstantValue::Bool(false),
        };
        let message = Operand::Constant(Constant {
            ty: Type::new(db, TypeKind::Str),
            value: ConstantValue::Str(if is_marked { UNASKED } else { LEFT_OUT }.to_owned()),
        });
        let panics = body.push_block(Terminator {
            kind: TerminatorKind::Assert {
                condition: Operand::Constant(never),
                check: Check::Assertion {
                    message: Some(message),
                },
                target: after,
            },
            span,
        });
        if is_marked {
            body.blocks[index].terminator.kind = TerminatorKind::Goto(panics);
        } else if let TerminatorKind::Switch {
            cases, otherwise, ..
        } = &mut body.blocks[index].terminator.kind
        {
            for target in cases
                .iter_mut()
                .map(|(_, target)| target)
                .chain([otherwise])
            {
                if !reach.blocks[target.index()] {
                    *target = panics;
                }
            }
        }
    }
    body
}

/// The blocks of `body` that can run when no struct for which `absent` is true is ever made, and no
/// picture saved for which the mark is `unasked`.
fn reach<'db>(
    types: &Places<'_, 'db>,
    body: &Body<'db>,
    absent: &dyn Fn(Type<'db>) -> bool,
    unasked: &dyn Fn(&str) -> bool,
) -> Reach<'db> {
    let mut found = Reach {
        blocks: vec![false; body.blocks.len()],
        ..Reach::default()
    };
    // A loop on a GPU is compiled from the body as it is, functions it calls included.
    if body.blocks.iter().any(|block| {
        matches!(
            &block.terminator.kind,
            TerminatorKind::ParallelFor {
                device: Some(_),
                ..
            }
        )
    }) {
        found.blocks.fill(true);
        return found;
    }
    let mut pending = vec![0];
    while let Some(index) = pending.pop() {
        if std::mem::replace(&mut found.blocks[index], true) {
            continue;
        }
        let terminator = &body.blocks[index].terminator.kind;
        if let TerminatorKind::Switch {
            cases, otherwise, ..
        } = terminator
            && let Some(members) = switched(types, body, index)
        {
            let mut left: Vec<bool> = members
                .iter()
                .map(|&member| {
                    let gone =
                        matches!(member.kind(types.db), TypeKind::Struct(_)) && absent(member);
                    if gone && !found.unmade.contains(&member) {
                        found.unmade.push(member);
                    }
                    !gone
                })
                .collect();
            for &(value, target) in cases {
                let held = usize::try_from(value)
                    .ok()
                    .and_then(|value| left.get_mut(value));
                // A value that is no member's keeps its arm.
                if held.is_none_or(std::mem::take) {
                    pending.push(target.index());
                }
            }
            if left.contains(&true) {
                pending.push(otherwise.index());
            }
        } else if let Some(mark) = saved_files::mark(types.db, body, terminator)
            && unasked(&mark)
        {
            found.unasked.push(mark);
        } else {
            pending.extend(successors(terminator).into_iter().map(BlockId::index));
        }
    }
    found
}

/// The members of the union whose tag the switch that ends the block `index` of `body` tests, when
/// the block reads that tag itself.
fn switched<'db>(
    types: &Places<'_, 'db>,
    body: &Body<'db>,
    index: usize,
) -> Option<Vec<Type<'db>>> {
    let block = &body.blocks[index];
    let TerminatorKind::Switch {
        value: Operand::Copy(tag) | Operand::Move(tag),
        ..
    } = &block.terminator.kind
    else {
        return None;
    };
    let union = block.statements.iter().rev().find_map(|statement| {
        let StatementKind::Assign(place, rvalue) = &statement.kind else {
            return None;
        };
        (place.local == tag.local).then_some(match rvalue {
            Rvalue::MemberIndex(union) if place == tag => Some(union),
            _ => None,
        })
    })??;
    match types
        .of(body, union, union.projections.len())?
        .kind(types.db)
    {
        TypeKind::Union(members) => Some(members.clone()),
        _ => None,
    }
}

/// The blocks that `terminator` may go to.
pub(super) fn successors(terminator: &TerminatorKind<'_>) -> Vec<BlockId> {
    match terminator {
        TerminatorKind::Goto(target) | TerminatorKind::Assert { target, .. } => vec![*target],
        TerminatorKind::Branch {
            then, otherwise, ..
        } => vec![*then, *otherwise],
        TerminatorKind::Switch {
            cases, otherwise, ..
        } => cases
            .iter()
            .map(|&(_, target)| target)
            .chain([*otherwise])
            .collect(),
        TerminatorKind::Call { target, error, .. } => std::iter::once(*target)
            .chain(error.as_ref().map(|edge| edge.target))
            .collect(),
        TerminatorKind::ParallelFor { target, device, .. } => std::iter::once(*target)
            .chain(device.as_ref().map(|edge| edge.target))
            .collect(),
        TerminatorKind::Return | TerminatorKind::Raise(_) | TerminatorKind::Unreachable => {
            Vec::new()
        }
    }
}

/// What working out the type of a place needs.
struct Places<'a, 'db> {
    /// The database types are read from.
    db: &'db dyn TypeDb,
    /// What each struct declares.
    declared: &'a dyn Fn(&Nominal<'db>) -> Declared<'db>,
}

impl<'db> Places<'_, 'db> {
    /// The type of what the first `steps` projections of `place` reach in `body`, a view's being that of
    /// the array it is of, which holds the same structs; `None` for a step that does not fit.
    fn of(&self, body: &Body<'db>, place: &Place, steps: usize) -> Option<Type<'db>> {
        let mut ty = body.locals.get(place.local.index())?.ty;
        for projection in place.projections.iter().take(steps) {
            ty = match (projection, ty.kind(self.db)) {
                (Projection::Field(position), TypeKind::Tuple(items)) => {
                    *items.get(*position as usize)?
                }
                (Projection::Field(position), TypeKind::Struct(nominal)) => {
                    match (self.declared)(nominal) {
                        Declared::Struct(fields) => *fields.get(*position as usize)?,
                        Declared::Enum { .. } => return None,
                    }
                }
                (
                    Projection::Index(_),
                    TypeKind::Array { element, .. }
                    | TypeKind::Fixed { element, .. }
                    | TypeKind::List(element),
                ) => *element,
                (Projection::Index(_), TypeKind::Dict { key, value }) => {
                    Type::new(self.db, TypeKind::Tuple(vec![*key, *value]))
                }
                (Projection::Slice(_) | Projection::Transpose(_) | Projection::Reshape(_), _) => ty,
                (Projection::Value, TypeKind::Optional(value)) => *value,
                (Projection::Error(position), TypeKind::Fallible { errors, .. }) => {
                    *errors.get(*position as usize)?
                }
                (Projection::Member(position), TypeKind::Union(members)) => {
                    *members.get(*position as usize)?
                }
                _ => return None,
            };
        }
        Some(ty)
    }

    /// Adds to `found` every struct a value of type `ty` can hold, however deep. A frame holds
    /// columns, and its row type only when `rows`: a built-in can make rows out of columns.
    fn structs(&self, ty: Type<'db>, rows: bool, found: &mut HashSet<Type<'db>>) {
        let mut seen = HashSet::new();
        let mut pending = vec![ty];
        while let Some(ty) = pending.pop() {
            if !seen.insert(ty) {
                continue;
            }
            match ty.kind(self.db) {
                TypeKind::Tuple(items) | TypeKind::Union(items) => pending.extend(items),
                TypeKind::List(element)
                | TypeKind::Optional(element)
                | TypeKind::OptionalArray(element)
                | TypeKind::Array { element, .. }
                | TypeKind::DeviceArray { element, .. }
                | TypeKind::Fixed { element, .. }
                | TypeKind::Quantity { value: element, .. } => pending.push(*element),
                TypeKind::Dict { key, value } => pending.extend([*key, *value]),
                TypeKind::Fallible { value, errors } => {
                    pending.push(*value);
                    pending.extend(errors);
                }
                TypeKind::DataFrame { columns, row } => {
                    pending.extend(columns.iter().map(|column| column.element));
                    pending.extend(row.filter(|_| rows));
                }
                TypeKind::Struct(nominal) => {
                    found.insert(ty);
                    if let Declared::Struct(fields) = (self.declared)(nominal) {
                        pending.extend(fields);
                    }
                }
                _ => {}
            }
        }
    }
}

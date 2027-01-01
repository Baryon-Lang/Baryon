//! Shared ways out: code that several exits of a function end with is written once.
//!
//! A function has an exit for each call that can fail, each `raise` and each `return`, and
//! lowering ends every one with the drops of all the function owns there. Without this pass a
//! function that opens a FITS file and makes twenty calls frees the same values twenty times
//! over in the code handed to `clang`, which spends most of its time on them (roadmap 2.12).
//!
//! Two steps, on either side of elaboration:
//!
//! - [`gather_errors`] runs before it. Exits differ in the error they raise, each held in a
//!   local of its own, so the raises of one error type first move their error to one local.
//! - [`share_exits`] runs last of all passes. Where blocks end with the same drops and then go
//!   the same way, the drops move to one block and each of the others jumps to it.
//!
//! The order of the drops never changes, and neither does which of them run: only equal ends
//! are joined. A drop that runs a `__del__`, or closes a file and may panic, is joined only with
//! one from the same place in the source, so a backtrace names the line it named before. What the
//! exits drop before such a drop is joined all the same where it is much (`named`).

mod named;

use crate::values::Values;
use mir::{
    BasicBlock, BlockId, Body, ConstantValue, Local, LocalKind, Operand, Place, Projection, Rvalue,
    Statement, StatementKind, Terminator, TerminatorKind,
};
use source::Span;
use std::collections::HashMap;
use std::hash::Hash;
use types::{Declared, Integer, Nominal, Primitive, Type, TypeKind};

/// Makes the raises of each error type that `body` raises in more than one place raise the same
/// local: each moves its error there before its drops, which are then the same for all.
///
/// An error owns its fields and borrows nothing, so moving it before the drops rather than after
/// them changes nothing it holds.
pub(crate) fn gather_errors<'db>(db: &'db dyn salsa::Database, body: &mut Body<'db>) {
    let mut raises: Vec<(Type<'db>, Vec<usize>)> = Vec::new();
    let mut positions = HashMap::new();
    for (index, block) in body.blocks.iter().enumerate() {
        if let TerminatorKind::Raise(Operand::Move(place)) = &block.terminator.kind
            && let Some(ty) = error_type(db, body, place)
        {
            let position = *positions.entry(ty).or_insert_with(|| {
                raises.push((ty, Vec::new()));
                raises.len() - 1
            });
            raises[position].1.push(index);
        }
    }
    for (ty, blocks) in raises.into_iter().filter(|(_, blocks)| blocks.len() > 1) {
        let held = body.push_local(ty, LocalKind::Temporary, body.span);
        for index in blocks {
            let block = &mut body.blocks[index];
            let span = block.terminator.span;
            let raise = TerminatorKind::Raise(Operand::Move(held.into()));
            let TerminatorKind::Raise(error) = std::mem::replace(&mut block.terminator.kind, raise)
            else {
                continue;
            };
            let moved = StatementKind::Assign(held.into(), Rvalue::Use(error));
            let drops = trailing(&block.statements, |statement| {
                matches!(statement.kind, StatementKind::Drop(_))
            });
            let before = block.statements.len() - drops;
            block
                .statements
                .insert(before, Statement { kind: moved, span });
        }
    }
}

/// The type of the error at `place`: a local of an error type, or one of the errors a local that
/// receives a call's failure can hold. `None` for any other place.
fn error_type<'db>(
    db: &'db dyn salsa::Database,
    body: &Body<'db>,
    place: &Place,
) -> Option<Type<'db>> {
    let ty = body.locals.get(place.local.index())?.ty;
    match (place.projections.as_slice(), ty.kind(db)) {
        ([], _) => Some(ty),
        ([Projection::Error(position)], TypeKind::Fallible { errors, .. }) => {
            errors.get(*position as usize).copied()
        }
        _ => None,
    }
}

/// How many of the last `statements` in a row are `wanted`.
fn trailing<'db>(
    statements: &[Statement<'db>],
    mut wanted: impl FnMut(&Statement<'db>) -> bool,
) -> usize {
    let found = statements.iter().rev();
    found.take_while(|&statement| wanted(statement)).count()
}

/// Joins the equal ends of the blocks of `body`, and of the bodies of its `prange` loops, each on
/// its own. `declared` and `destructor` are as for [`elaborate`](crate::elaborate).
///
/// Run it after every pass that reads the shape of the body's loops: it adds blocks, and a loop's
/// ways back to its start may become one. Every block keeps its id.
///
/// Exits that free much before a drop that may panic each set a number, free it in one place and
/// go to their own copy of that drop by a switch on the number, so the body gains a local for
/// each such group (roadmap 2.78).
///
/// Cost: about one step for each drop, times how deeply guarded drops follow one another.
///
/// # Example
///
/// Two ways out of a function that drop the same array become one:
///
/// ```
/// use mir::{BlockId, Body, LocalKind, Operand, Statement, StatementKind, Terminator,
///     TerminatorKind};
/// use source::{FileId, Span};
/// use types::{Float, Mode, Primitive, Type, TypeKind};
///
/// # #[salsa::db]
/// # #[derive(Clone, Default)]
/// # struct Database { storage: salsa::Storage<Self> }
/// # #[salsa::db]
/// # impl salsa::Database for Database {}
/// # #[salsa::db]
/// # impl database::Db for Database {
/// #     fn parse(&self, _: database::File) -> &database::ParsedFile { unreachable!() }
/// #     fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
/// #         unreachable!()
/// #     }
/// # }
/// let database = Database::default();
/// let span = Span::new(FileId::from_index(0), 0, 1);
/// let bool = Type::new(&database, TypeKind::Primitive(Primitive::Bool));
/// let f64 = Type::new(&database, TypeKind::Primitive(Primitive::Float(Float::F64)));
/// let array = Type::new(&database, TypeKind::Array { element: f64, rank: 1 });
/// let none = Type::new(&database, TypeKind::None);
/// let end = |kind| Terminator { kind, span };
///
/// // def early(c: bool, a: Owned[Array[f64, 1]]): if c: return
/// let mut body = Body::new(none, span);
/// let (c, borrowed) = ("c".into(), Mode::Borrow);
/// let c = body.push_local(bool, LocalKind::Parameter { name: c, mode: borrowed }, span);
/// let (a, owned) = ("a".into(), Mode::Owned);
/// let a = body.push_local(array, LocalKind::Parameter { name: a, mode: owned }, span);
/// body.push_block(end(TerminatorKind::Branch {
///     condition: Operand::Copy(c.into()),
///     then: BlockId::new(1),
///     otherwise: BlockId::new(2),
/// }));
/// for _ in 0..2 {
///     let exit = body.push_block(end(TerminatorKind::Return));
///     let drop = Statement { kind: StatementKind::Drop(a.into()), span };
///     body.blocks[exit.index()].statements = vec![drop];
/// }
///
/// drop_elaboration::share_exits(&database, &mut body, &|_| unreachable!(), &|_| false);
///
/// let text = body.display(&database).to_string();
/// assert_eq!(text.matches("drop(_2)").count(), 1);
/// assert!(body.validate(&database).is_empty());
/// ```
pub fn share_exits<'db>(
    db: &'db dyn salsa::Database,
    body: &mut Body<'db>,
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
    destructor: &dyn Fn(&Nominal<'db>) -> bool,
) {
    for outlined in &mut body.outlined {
        share_exits(db, outlined, declared, destructor);
    }
    let values = Values {
        db,
        locals: &body.locals,
        declared,
        destructor,
    };
    // Most drops are of a few types, and a class's answer looks through all its methods.
    let mut known = HashMap::new();
    let mut step = |statement: &Statement<'db>| {
        step(&values, statement, &mut |ty| {
            *known.entry(ty).or_insert_with(|| values.can_panic(ty))
        })
    };
    let steps: Vec<Vec<Step>> = body
        .blocks
        .iter()
        .map(|block| {
            let kept = trailing(&block.statements, |it| step(it).is_some());
            let last = &block.statements[block.statements.len() - kept..];
            last.iter().filter_map(&mut step).collect()
        })
        .collect();
    let mut sharing = Sharing {
        body,
        steps,
        emptied: HashMap::new(),
    };
    let integer = Type::new(db, TypeKind::Primitive(Primitive::Integer(Integer::I64)));
    loop {
        while sharing.round() {
            sharing.redirect();
        }
        if !sharing.part(integer) {
            break;
        }
    }
}

/// A statement exits can share, by what makes two of them the same.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Step {
    /// A drop. The span is given only where a panic inside the drop could name it.
    Drop(Place, Option<Span>),
    /// A drop flag set to a constant.
    Flag(Local, bool),
}

/// The step `statement` is, or `None` for a statement that is never shared. `can_panic` says
/// whether dropping a value of a type may panic.
fn step<'db>(
    values: &Values<'_, 'db>,
    statement: &Statement<'_>,
    can_panic: &mut dyn FnMut(Type<'db>) -> bool,
) -> Option<Step> {
    match &statement.kind {
        StatementKind::Drop(place) => {
            let named = values.place_type(place).is_none_or(can_panic);
            Some(Step::Drop(place.clone(), named.then_some(statement.span)))
        }
        StatementKind::Assign(place, Rvalue::Use(Operand::Constant(constant)))
            if place.projections.is_empty() =>
        {
            match constant.value {
                ConstantValue::Bool(value) => Some(Step::Flag(place.local, value)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Where a block goes, for the ways out that can be shared.
#[derive(Clone, PartialEq, Eq, Hash)]
enum End {
    /// To a block.
    Goto(BlockId),
    /// To the caller.
    Return,
    /// To the caller, with the error at the place.
    Raise(Place),
    /// To one of two blocks by a flag, as a guarded drop does.
    Branch(Place, BlockId, BlockId),
}

/// The body being rewritten, and what is known of its blocks.
struct Sharing<'a, 'db> {
    /// The body.
    body: &'a mut Body<'db>,
    /// The steps each block ends with, in order; as many as its last statements.
    steps: Vec<Vec<Step>>,
    /// The blocks this pass left with nothing but a jump, and where each jumps.
    emptied: HashMap<BlockId, BlockId>,
}

impl Sharing<'_, '_> {
    /// Joins what it can. Returns whether it left a block empty, so that blocks which went to
    /// different copies now go to one, and another round may join more.
    fn round(&mut self) -> bool {
        let known = self.emptied.len();
        let blocks = (0..self.body.blocks.len()).filter(|&index| {
            !self.emptied.contains_key(&BlockId::new(index)) && self.end(index).is_some()
        });
        let mut work = grouped(blocks, |index| self.end(index));
        while let Some(group) = work.pop() {
            // Blocks with no steps left that go the same way are the same block.
            let mut empty = group.iter().copied().filter(|&index| self.is_empty(index));
            if let Some(kept) = empty.next() {
                for other in empty.collect::<Vec<_>>() {
                    self.go_to(other, 0, BlockId::new(kept));
                }
            }
            for bucket in grouped(group, |index| self.steps[index].last().cloned()) {
                if bucket.len() > 1 {
                    work.push(self.join(bucket));
                }
            }
        }
        self.emptied.len() > known
    }

    /// Moves the steps every block of `bucket` ends with to one block, and returns the blocks
    /// that now jump there. The blocks go the same way and share at least their last step.
    fn join(&mut self, bucket: Vec<usize>) -> Vec<usize> {
        let first = &self.steps[bucket[0]];
        let length = bucket.iter().fold(first.len(), |length, &index| {
            let pairs = first.iter().rev().zip(self.steps[index].iter().rev());
            pairs.take(length).take_while(|(a, b)| a == b).count()
        });
        let whole = bucket
            .iter()
            .copied()
            .find(|&index| index != 0 && self.body.blocks[index].statements.len() == length);
        let shared = whole.unwrap_or_else(|| self.split(bucket[0], length));
        let span = self.body.span;
        let block = &mut self.body.blocks[shared];
        for (statement, step) in block.statements.iter_mut().zip(&self.steps[shared]) {
            // No one line of the source stands for the joined steps, so they get the
            // function's; one that can panic is the same in every block.
            if !matches!(step, Step::Drop(_, Some(_))) {
                statement.span = span;
            }
        }
        block.terminator.span = span;
        let others: Vec<usize> = bucket.into_iter().filter(|&it| it != shared).collect();
        for &index in &others {
            self.go_to(index, length, BlockId::new(shared));
        }
        others
            .into_iter()
            .filter(|&it| !self.is_empty(it))
            .collect()
    }

    /// A new block with the last `length` statements of the block `index` and its terminator.
    fn split(&mut self, index: usize, length: usize) -> usize {
        let block = &self.body.blocks[index];
        let statements = block.statements[block.statements.len() - length..].to_vec();
        let terminator = block.terminator.clone();
        let steps = &self.steps[index];
        self.steps.push(steps[steps.len() - length..].to_vec());
        self.body.blocks.push(BasicBlock {
            statements,
            terminator,
        });
        self.body.blocks.len() - 1
    }

    /// Replaces the last `length` statements of the block `index`, and its terminator, by a jump
    /// to `target`.
    fn go_to(&mut self, index: usize, length: usize, target: BlockId) {
        let block = &mut self.body.blocks[index];
        block.statements.truncate(block.statements.len() - length);
        block.terminator.kind = TerminatorKind::Goto(target);
        let steps = &mut self.steps[index];
        steps.truncate(steps.len() - length);
        if self.is_empty(index) {
            self.emptied.insert(BlockId::new(index), target);
        }
    }

    /// Whether the block `index` holds no statement and is not the entry, which has to stay the
    /// function's first block.
    fn is_empty(&self, index: usize) -> bool {
        index != 0 && self.body.blocks[index].statements.is_empty()
    }

    /// Where the block `index` goes, or `None` when that is not shared. A jump to the start of a
    /// `simd` loop is not: the backend marks each one.
    fn end(&self, index: usize) -> Option<End> {
        match &self.body.blocks[index].terminator.kind {
            TerminatorKind::Goto(target) if !self.body.vectorized.contains(target) => {
                Some(End::Goto(*target))
            }
            TerminatorKind::Return => Some(End::Return),
            TerminatorKind::Raise(Operand::Move(error)) => Some(End::Raise(error.clone())),
            TerminatorKind::Branch {
                condition: Operand::Copy(flag),
                then,
                otherwise,
            } => Some(End::Branch(flag.clone(), *then, *otherwise)),
            _ => None,
        }
    }

    /// Sends every jump to an emptied block to where that block jumps.
    fn redirect(&mut self) {
        let emptied = &self.emptied;
        for block in &mut self.body.blocks {
            for target in targets(&mut block.terminator) {
                // An emptied block jumps to one emptied before it or not at all, never back.
                while let Some(&next) = emptied.get(target) {
                    *target = next;
                }
            }
        }
    }
}

/// `blocks` in groups of equal key, each group and the groups themselves in the order given, so
/// the result is the same on every run. Blocks with no key are left out.
fn grouped<K: Hash + Eq>(
    blocks: impl IntoIterator<Item = usize>,
    key: impl Fn(usize) -> Option<K>,
) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut positions = HashMap::new();
    for index in blocks {
        let Some(key) = key(index) else { continue };
        let position = *positions.entry(key).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[position].push(index);
    }
    groups
}

/// Every block `terminator` can go to, to change.
fn targets<'a>(terminator: &'a mut Terminator<'_>) -> Vec<&'a mut BlockId> {
    match &mut terminator.kind {
        TerminatorKind::Goto(target) | TerminatorKind::Assert { target, .. } => vec![target],
        TerminatorKind::Branch {
            then, otherwise, ..
        } => vec![then, otherwise],
        TerminatorKind::Switch {
            cases, otherwise, ..
        } => {
            let cases = cases.iter_mut().map(|(_, target)| target);
            cases.chain([otherwise]).collect()
        }
        // A loop that runs on a device fails as a call does (decision 0099).
        TerminatorKind::Call { target, error, .. }
        | TerminatorKind::ParallelFor {
            target,
            device: error,
            ..
        } => {
            let error = error.as_mut().map(|edge| &mut edge.target);
            [target].into_iter().chain(error).collect()
        }
        TerminatorKind::Return | TerminatorKind::Raise(_) | TerminatorKind::Unreachable => {
            Vec::new()
        }
    }
}

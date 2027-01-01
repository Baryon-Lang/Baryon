//! What the compiler's own passes left in each loop: the checks that the copy of it with the
//! fewest still makes, the functions it calls, and the variables one pass hands to the next.

use super::source::{Kind, Source, SourceLoop};
use crate::compile::members::successors;
use mir::{
    Body, Check, Elementwise, Local, LocalKind, Operand, Rvalue, StatementKind, Terminator,
    TerminatorKind,
};
use source::Span;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use types::{TypeDb, TypeKind};

/// What one loop does on every pass, in the copy of it that checks least.
#[derive(Clone, Debug, Default)]
pub(super) struct Facts {
    /// The checks left in it, each with its place and what it says to a reader.
    pub(super) checks: Vec<(Span, String)>,
    /// The functions it calls, each with its place and name, and whether one may raise.
    pub(super) calls: Vec<(Span, String, bool)>,
    /// Whether it can end early, other than by a failed check or an error.
    pub(super) leaves: bool,
    /// The variables that a pass reads as the pass before left them.
    pub(super) carried: Vec<String>,
    /// Which variables of its function hold a float.
    pub(super) floats: BTreeSet<String>,
    /// Whether it holds a loop that the program does not write, such as one that compares two
    /// lists.
    pub(super) hides: bool,
}

/// What the whole-array statements of a function became.
#[derive(Clone, Debug, Default)]
pub(super) struct Statements {
    /// Each statement that became a loop: its expression, and those of the statements that were
    /// put into it.
    pub(super) fused: Vec<(Span, Vec<Span>)>,
    /// Each array that is given one value, by a whole-array statement, and read only by others.
    pub(super) stored: Vec<(Span, Stored)>,
}

/// An array that a statement stores for a later one.
#[derive(Clone, Debug)]
pub(super) struct Stored {
    /// Its name.
    pub(super) name: String,
    /// Why it was not put into the statement that reads it.
    pub(super) why: Why,
}

/// Why an array is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Why {
    /// More than one later whole-array statement reads it.
    ReadAgain,
    /// It holds whole numbers, and the statement with this expression reads it.
    Integers(Span),
}

/// Adds to `found` what `body` holds of each of `loops`, which are those of `source`'s file, by the
/// loop's position; of a loop the body holds more than once, the copy with the fewest checks.
pub(super) fn facts<'db>(
    db: &'db dyn TypeDb,
    body: &Body<'db>,
    source: Source<'_>,
    loops: &[SourceLoop],
    found: &mut BTreeMap<usize, Facts>,
) {
    // A loop that runs on a GPU is not in the module `clang` is given.
    let on_device: BTreeSet<usize> = body
        .blocks
        .iter()
        .filter_map(|block| match &block.terminator.kind {
            TerminatorKind::ParallelFor {
                body,
                device: Some(_),
                ..
            } => Some(*body as usize),
            _ => None,
        })
        .collect();
    for (index, outlined) in body.outlined.iter().enumerate() {
        if !on_device.contains(&index) {
            facts(db, outlined, source, loops, found);
        }
    }
    let natural = natural_loops(body);
    let places: Vec<Option<(usize, bool)>> = natural
        .iter()
        .map(|(header, _)| place(loops, body.blocks[*header].terminator.span))
        .collect();
    for ((header, blocks), place) in natural.iter().zip(&places) {
        let &Some((written, true)) = place else {
            continue;
        };
        let hides = natural.iter().zip(&places).any(|((inner, _), place)| {
            inner != header && blocks.contains(inner) && *place == Some((written, false))
        });
        let mut facts = Facts {
            hides,
            ..Facts::default()
        };
        for &block in blocks {
            read_block(body, block, source, blocks, *header, &mut facts);
        }
        carried(db, body, blocks, *header, &mut facts);
        let known = found.get(&written);
        if known.is_none_or(|known| facts.checks.len() < known.checks.len()) {
            found.insert(written, facts);
        }
    }
}

/// The innermost of `loops` around `span`, and whether `span` is what decides whether it runs
/// again.
pub(super) fn place(loops: &[SourceLoop], span: Span) -> Option<(usize, bool)> {
    let holds = |outer: Span| {
        outer.file() == span.file() && outer.start() <= span.start() && span.start() < outer.end()
    };
    let (index, found) = loops
        .iter()
        .enumerate()
        .filter(|(_, it)| holds(it.span))
        .min_by_key(|(_, it)| it.span.end() - it.span.start())?;
    Some((
        index,
        holds(found.header) || found.span.start() == span.start(),
    ))
}

/// Adds to `facts` what the terminator of `block`, a block of the loop `blocks`, does.
fn read_block(
    body: &Body<'_>,
    block: usize,
    source: Source<'_>,
    blocks: &BTreeSet<usize>,
    header: usize,
    facts: &mut Facts,
) {
    let Terminator { kind, span } = &body.blocks[block].terminator;
    match kind {
        TerminatorKind::Assert { check, .. } => {
            if let Some(text) = checked(check, *span, source) {
                facts.checks.push((*span, text));
            }
        }
        TerminatorKind::Call { error, .. } => {
            let raises = error
                .as_ref()
                .is_some_and(|edge| !blocks.contains(&edge.target.index()));
            let name = source.quoted(source.function(*span).unwrap_or(*span));
            facts.calls.push((*span, name, raises));
        }
        _ if block != header => {
            facts.leaves |= successors(kind)
                .iter()
                .any(|target| !blocks.contains(&target.index()));
        }
        _ => {}
    }
}

/// What `check`, made for the source at `span`, checks on every pass, as the end of a sentence;
/// `None` for the overflow of a whole number, which a release build does not check.
fn checked(check: &Check<'_>, span: Span, source: Source<'_>) -> Option<String> {
    Some(match check {
        Check::NoOverflow(_) | Check::NoPowerOverflow => return None,
        Check::IndexInBounds { .. } | Check::SliceInBounds { .. } => {
            format!("the index in `{}`", source.quoted(source.subscript(span)))
        }
        Check::NonZeroDivisor => format!("the divisor in `{}`", source.quoted(span)),
        Check::SameLength { .. } => {
            format!("whether the lengths fit in `{}`", source.quoted(span))
        }
        Check::Assertion { .. } => format!("the `assert` of `{}`", source.quoted(span)),
        _ => format!("`{}`", source.quoted(span)),
    })
}

/// Adds to `facts` the variables of `body` that a pass of the loop `blocks` reads before it gives
/// them a value, and that another pass gives one, and which of its variables hold a float.
fn carried<'db>(
    db: &'db dyn TypeDb,
    body: &Body<'db>,
    blocks: &BTreeSet<usize>,
    header: usize,
    facts: &mut Facts,
) {
    for (index, declaration) in body.locals.iter().enumerate() {
        let (LocalKind::Variable { name } | LocalKind::Parameter { name, .. }) = &declaration.kind
        else {
            continue;
        };
        let local = Local::new(index);
        let is_written = blocks
            .iter()
            .any(|&block| uses(body, block, local).contains(&Use::Write));
        let primitive = declaration.ty.kind(db);
        if matches!(primitive, TypeKind::Primitive(types::Primitive::Float(_))) {
            facts.floats.insert(name.clone());
        }
        let is_known = facts.carried.contains(name);
        if is_written && !is_known && reads_first(body, blocks, header, local) {
            facts.carried.push(name.clone());
        }
    }
}

/// How a statement uses a variable.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    /// It reads it.
    Read,
    /// It gives the whole of it a new value.
    Write,
}

/// How `block` of `body` uses `local`, in order.
fn uses(body: &Body<'_>, block: usize, local: Local) -> Vec<Use> {
    let block = &body.blocks[block];
    let mut uses = Vec::new();
    for statement in &block.statements {
        let named = statement.kind.locals();
        let writes = matches!(&statement.kind, StatementKind::Assign(place, _)
            if place.local == local && place.projections.is_empty());
        if named
            .iter()
            .skip(usize::from(writes))
            .any(|&it| it == local)
        {
            uses.push(Use::Read);
        }
        if writes {
            uses.push(Use::Write);
        }
    }
    let named = block.terminator.kind.locals();
    let writes = matches!(&block.terminator.kind, TerminatorKind::Call { destination, .. }
        if destination.local == local && destination.projections.is_empty());
    let count = named.iter().filter(|&&it| it == local).count();
    if count > usize::from(writes) {
        uses.push(Use::Read);
    }
    if writes {
        uses.push(Use::Write);
    }
    uses
}

/// Whether a pass of the loop `blocks` can read `local` before it writes it.
fn reads_first(body: &Body<'_>, blocks: &BTreeSet<usize>, header: usize, local: Local) -> bool {
    let mut seen = BTreeSet::from([header]);
    let mut pending = vec![header];
    while let Some(block) = pending.pop() {
        match uses(body, block, local).first() {
            Some(Use::Read) => return true,
            Some(Use::Write) => {}
            None => {
                for target in successors(&body.blocks[block].terminator.kind) {
                    let target = target.index();
                    if blocks.contains(&target) && seen.insert(target) {
                        pending.push(target);
                    }
                }
            }
        }
    }
    false
}

/// The loops of `body`: each header with the blocks of its loop, in header order.
fn natural_loops(body: &Body<'_>) -> Vec<(usize, BTreeSet<usize>)> {
    /// Where the walk over the blocks is with one of them.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
        /// Not met.
        New,
        /// On the path being walked, so a jump to it closes a loop.
        Open,
        /// Everything after it is walked.
        Done,
    }
    let targets: Vec<Vec<usize>> = body
        .blocks
        .iter()
        .map(|block| {
            let targets = successors(&block.terminator.kind);
            targets.iter().map(|target| target.index()).collect()
        })
        .collect();
    let mut states = vec![State::New; targets.len()];
    let mut latches: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut sources = vec![Vec::new(); targets.len()];
    let mut path = vec![(0, 0)];
    while let Some((block, next)) = path.pop() {
        states[block] = State::Open;
        let Some(&target) = targets[block].get(next) else {
            states[block] = State::Done;
            continue;
        };
        path.push((block, next + 1));
        sources[target].push(block);
        match states[target] {
            State::New => path.push((target, 0)),
            State::Open => latches.entry(target).or_default().push(block),
            State::Done => {}
        }
    }
    latches
        .into_iter()
        .map(|(header, mut pending)| {
            let mut blocks = BTreeSet::from([header]);
            while let Some(block) = pending.pop() {
                if blocks.insert(block) {
                    pending.extend(&sources[block]);
                }
            }
            (header, blocks)
        })
        .collect()
}

/// What became of the whole-array statements of `body`, a function's body after array fusion and
/// before its arrays are expanded into loops.
pub(super) fn statements<'db>(db: &'db dyn TypeDb, body: &Body<'db>) -> Statements {
    let mut found = Statements::default();
    for body in body.outlined.iter().chain([body]) {
        let trees = || {
            let statements = body.blocks.iter().flat_map(|block| &block.statements);
            statements.filter_map(|statement| match &statement.kind {
                StatementKind::Assign(place, Rvalue::Elementwise(tree)) => {
                    Some((place, &**tree, statement.span))
                }
                _ => None,
            })
        };
        let mut readers: BTreeMap<Local, Vec<Span>> = BTreeMap::new();
        for (place, tree, span) in trees() {
            let mut fused = Vec::new();
            leaves(tree, &mut fused, &mut |local| {
                readers.entry(local).or_default().push(span);
            });
            // A `Fixed` is a few numbers, whose loop is written out.
            let ty = body.locals[place.local.index()].ty;
            if !matches!(ty.kind(db), TypeKind::Fixed { .. }) {
                found.fused.push((span, fused));
            }
        }
        let statements = |readers: &[Span]| readers.iter().collect::<HashSet<_>>().len();
        for (place, _, span) in trees() {
            let Some(local) = named(body, place.local) else {
                continue;
            };
            if written(body, local) > 1 {
                continue;
            }
            let declaration = &body.locals[local.index()];
            let (LocalKind::Variable { name }, TypeKind::Array { element, .. }) =
                (&declaration.kind, declaration.ty.kind(db))
            else {
                continue;
            };
            let why = match readers.get(&local).map(Vec::as_slice) {
                Some([reader])
                    if matches!(
                        element.kind(db),
                        TypeKind::Primitive(types::Primitive::Integer(_))
                    ) && mentions(body, local) == 1 =>
                {
                    Why::Integers(*reader)
                }
                // An array that other code reads too has to be stored, as the program's own state is.
                Some(readers)
                    if readers.len() > 1 && statements(readers) == mentions(body, local) =>
                {
                    Why::ReadAgain
                }
                _ => continue,
            };
            let name = name.clone();
            found.stored.push((span, Stored { name, why }));
        }
    }
    found
}

/// The variable that the array computed into `local` ends in: itself, or the one a statement
/// moves it to, `t = move _8`.
fn named(body: &Body<'_>, local: Local) -> Option<Local> {
    if body.locals[local.index()].kind != LocalKind::Temporary {
        return Some(local);
    }
    let mut statements = body.blocks.iter().flat_map(|block| &block.statements);
    statements.find_map(|statement| match &statement.kind {
        StatementKind::Assign(place, Rvalue::Use(Operand::Move(moved)))
            if moved.local == local
                && moved.projections.is_empty()
                && place.projections.is_empty() =>
        {
            Some(place.local)
        }
        _ => None,
    })
}

/// How often `body` gives `local` a value.
fn written(body: &Body<'_>, local: Local) -> usize {
    (0..body.blocks.len())
        .map(|block| {
            let uses = uses(body, block, local);
            uses.iter().filter(|&&it| it == Use::Write).count()
        })
        .sum()
}

/// How many statements of `body` name `local` other than to give it a value or to drop it.
fn mentions(body: &Body<'_>, local: Local) -> usize {
    (0..body.blocks.len())
        .map(|block| {
            let drops = body.blocks[block].statements.iter().filter(|statement| {
                matches!(&statement.kind, StatementKind::Drop(place) if place.local == local)
            });
            let reads = uses(body, block, local);
            reads.iter().filter(|&&it| it == Use::Read).count() - drops.count()
        })
        .sum()
}

/// Adds to `fused` the span of each statement put into `tree`, and calls `read` with each local
/// that `tree` reads whole.
fn leaves(tree: &Elementwise<'_>, fused: &mut Vec<Span>, read: &mut impl FnMut(Local)) {
    match tree {
        Elementwise::Leaf(Operand::Copy(place) | Operand::Move(place))
            if place.projections.is_empty() =>
        {
            read(place.local);
        }
        Elementwise::Leaf(_) => {}
        Elementwise::Unary(_, operand) => leaves(operand, fused, read),
        Elementwise::Binary(_, left, right) => {
            leaves(left, fused, read);
            leaves(right, fused, read);
        }
        Elementwise::Fused(inner, span) => {
            fused.push(*span);
            leaves(inner, fused, read);
        }
        Elementwise::Call(call) => {
            for argument in &call.arguments {
                leaves(argument, fused, read);
            }
        }
    }
}

impl SourceLoop {
    /// The loop of the whole-array statement whose expression is at `span`.
    pub(super) fn statement(span: Span) -> Self {
        Self {
            kind: Kind::Statement,
            span,
            header: span,
            exits: Vec::new(),
            sums: Vec::new(),
            counters: Vec::new(),
            reread: Vec::new(),
            is_range: false,
            is_counting: false,
        }
    }
}

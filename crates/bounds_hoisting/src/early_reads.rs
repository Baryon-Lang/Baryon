//! Reads an element before the test it is behind, where the checks made before the loop say that
//! it is there on every pass (roadmap 2.30).
//!
//! In `if u[i] < c: total += exp(-x[i])`, the backend can compute the exponentials of eight
//! iterations at once, but `x[i]` may be read only on the passes whose test holds. The processor
//! would jump around each of the eight reads, which costs more than sharing the exponential gains,
//! so the backend shares only what every pass reads. When `0 <= i < len(x)` was checked for every
//! pass before the loop, `x[i]` can be read on every pass: the copy of the loop without checks reads
//! it into a local at the end of the block that tests `u[i]`, and the block behind the test uses the
//! local.
//!
//! # Which reads move
//!
//! An element `x[i]` or `x[i, k]` of a number, of an array held in a local, in an innermost loop
//! that calls a mathematical function behind a test. Each index is the counter of a loop or a value
//! the loop does not change, and its check was made before the loop with no condition of its own. No
//! statement between the test and the read may write memory, so the value is the one the read
//! gave. A loop that calls no such function has nothing to share, and would read more for nothing.
//!
//! # Cost
//!
//! A pass whose test fails reads an element it did not read before, which matters when few tests
//! hold and the array is too long for the processor's cache.

use crate::loops::CountedLoop;
use crate::values::{Analysis, Hoisted, Length, Position, dominates};
use mir::{
    Argument, Body, Builtin, Callee, Check, LocalKind, Operand, Place, Projection, Rvalue,
    Statement, StatementKind, TerminatorKind,
};
use source::Span;
use types::{Type, TypeKind};

/// An element to read before the test it is behind.
pub(crate) struct EarlyRead<'db> {
    /// The block that ends in the test.
    before: usize,
    /// The element, by indices that hold the same values there.
    element: Place,
    /// Its type.
    ty: Type<'db>,
    /// Where it is read now, and the place that names it there.
    uses: Vec<(Position, Place)>,
    /// The first read's position in the source.
    span: Span,
}

/// The elements of `counted` that its copy without the `hoisted` checks can read before a test.
/// `inner` holds the loops inside it, and `predecessors` the blocks that jump to each block.
///
/// Cost: a look at each call of the loop. Where one is of a mathematical function behind a test, a
/// walk over the body for each block of its loop, and one for each index of an element it reads.
pub(crate) fn find<'db>(
    db: &'db dyn salsa::Database,
    body: &Body<'db>,
    counted: &CountedLoop<'db>,
    inner: &[CountedLoop<'db>],
    predecessors: &[Vec<usize>],
    hoisted: &[Hoisted],
) -> Vec<EarlyRead<'db>> {
    let mut early = Vec::new();
    let headers = || inner.iter().chain([counted]).map(|held| held.header);
    for held in inner.iter().chain([counted]) {
        let holds_loop = headers().any(|it| it != held.header && held.blocks.contains(&it));
        let calls = (held.blocks.iter()).any(|&block| is_mathematics(body, block));
        if holds_loop || !calls {
            continue;
        }
        let (tested, always): (Vec<usize>, Vec<usize>) =
            (held.blocks.iter()).partition(|&&block| !dominates(body, block, held.latch));
        if !tested.iter().any(|&block| is_mathematics(body, block)) {
            continue;
        }
        let search = Search {
            db,
            body,
            analysis: Analysis::new(body, counted, inner, predecessors).0,
            hoisted,
        };
        let known: Vec<Place> = (always.iter())
            .flat_map(|&block| search.elements(block))
            .map(|(_, _, element, _)| element)
            .collect();
        for &block in &tested {
            for (at, place, element, ty) in search.elements(block) {
                let before = search.test_before(at, &always, predecessors);
                let Some(before) = before.filter(|&it| it != held.header) else {
                    continue;
                };
                if !known.contains(&element) {
                    let span = body.blocks[block].terminator.span;
                    note(&mut early, before, (element, ty), (at, place), span);
                }
            }
        }
    }
    early
}

/// Adds the use `used` of `element`, read at the end of block `before`, to `early`.
fn note<'db>(
    early: &mut Vec<EarlyRead<'db>>,
    before: usize,
    (element, ty): (Place, Type<'db>),
    used: (Position, Place),
    span: Span,
) {
    let same = |read: &&mut EarlyRead<'db>| read.before == before && read.element == element;
    match early.iter_mut().find(same) {
        Some(read) => read.uses.push(used),
        None => early.push(EarlyRead {
            before,
            element,
            ty,
            uses: vec![used],
            span,
        }),
    }
}

/// Moves the reads `early` of the copy of `counted`, whose blocks start at block `first`.
pub(crate) fn apply<'db>(
    body: &mut Body<'db>,
    counted: &CountedLoop<'db>,
    first: usize,
    early: &[EarlyRead<'db>],
) {
    let copy_of = |block: usize| {
        let position = counted.blocks.iter().position(|&member| member == block);
        position.map(|position| first + position)
    };
    for read in early {
        let Some(before) = copy_of(read.before) else {
            continue;
        };
        let local = body.push_local(read.ty, LocalKind::Temporary, read.span);
        let value = Rvalue::Use(Operand::Copy(read.element.clone()));
        body.blocks[before].statements.push(Statement {
            kind: StatementKind::Assign(Place::from(local), value),
            span: read.span,
        });
        for ((block, position), place) in &read.uses {
            let Some(block) = copy_of(*block) else {
                continue;
            };
            let replace = |operand: &mut Operand<'db>| {
                if matches!(operand, Operand::Copy(read) if read == place) {
                    *operand = Operand::Copy(Place::from(local));
                }
            };
            let data = &mut body.blocks[block];
            match data.statements.get_mut(*position) {
                Some(statement) => read_by(&mut statement.kind, replace),
                None => passed_by(&mut data.terminator.kind, replace),
            }
        }
    }
}

/// Whether block `block` ends in a call of a mathematical function.
fn is_mathematics(body: &Body<'_>, block: usize) -> bool {
    matches!(
        body.blocks[block].terminator.kind,
        TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Math(_)),
            ..
        }
    )
}

/// Calls `visit` on each operand that `statement` computes a number from.
fn read_by<'db>(statement: &mut StatementKind<'db>, mut visit: impl FnMut(&mut Operand<'db>)) {
    let StatementKind::Assign(_, value) = statement else {
        return;
    };
    match value {
        Rvalue::Use(operand) | Rvalue::Unary(_, operand) | Rvalue::Convert(operand, _) => {
            visit(operand);
        }
        Rvalue::Binary(_, left, right) | Rvalue::CheckedBinary(_, left, right) => {
            visit(left);
            visit(right);
        }
        _ => {}
    }
}

/// Calls `visit` on each operand that `terminator` tests, or passes to a call.
fn passed_by<'db>(terminator: &mut TerminatorKind<'db>, mut visit: impl FnMut(&mut Operand<'db>)) {
    match terminator {
        TerminatorKind::Branch { condition, .. } => visit(condition),
        TerminatorKind::Call { arguments, .. } => {
            for argument in arguments {
                if let Argument::Owned(operand) = argument {
                    visit(operand);
                }
            }
        }
        _ => {}
    }
}

/// What the search for elements to read early looks at.
struct Search<'a, 'db> {
    /// The database.
    db: &'db dyn salsa::Database,
    /// The body.
    body: &'a Body<'db>,
    /// The values of the loop's indices.
    analysis: Analysis<'a, 'db>,
    /// The checks made before the loop.
    hoisted: &'a [Hoisted],
}

/// An element that is there on every pass: where it is read, the place that names it there, the
/// same place by indices that hold their values all through a pass, and its type.
type Element<'db> = (Position, Place, Place, Type<'db>);

impl<'db> Search<'_, 'db> {
    /// The elements block `block` reads that are there on every pass.
    fn elements(&self, block: usize) -> Vec<Element<'db>> {
        let data = &self.body.blocks[block];
        let mut found = Vec::new();
        let mut look = |at: Position, operand: &Operand<'db>| {
            if let Operand::Copy(place) = operand
                && let Some((element, ty)) = self.element(place, at)
            {
                found.push((at, place.clone(), element, ty));
            }
        };
        // The walk over operands changes them in place, so it is given a copy to look at.
        for (position, statement) in data.statements.iter().enumerate() {
            let mut statement = statement.kind.clone();
            read_by(&mut statement, |operand| look((block, position), operand));
        }
        let end = (block, data.statements.len());
        let mut terminator = data.terminator.kind.clone();
        passed_by(&mut terminator, |operand| look(end, operand));
        found
    }

    /// `place`, read at `at`, by indices that hold the same values all through a pass, and its
    /// type, when it is a number in an array and every one of its indices was checked before the
    /// loop, for every pass.
    fn element(&self, place: &Place, at: Position) -> Option<(Place, Type<'db>)> {
        let [Projection::Index(indices)] = place.projections.as_slice() else {
            return None;
        };
        let array = Place::from(place.local);
        let TypeKind::Array { element, .. } =
            self.body.locals[place.local.index()].ty.kind(self.db)
        else {
            return None;
        };
        if !matches!(element.kind(self.db), TypeKind::Primitive(_)) {
            return None;
        }
        let mut same = Vec::new();
        for (dimension, &index) in (0..).zip(indices) {
            let index = self.analysis.same_as(index, at)?;
            let checked = self.hoisted.iter().any(|check| {
                let TerminatorKind::Assert {
                    check: Check::IndexInBounds { dimension: of, .. },
                    ..
                } = &self.body.blocks[check.block].terminator.kind
                else {
                    return false;
                };
                *of == dimension
                    && check.guards.is_empty()
                    && check.length == Length::Read(array.clone(), dimension)
                    && self.analysis.plain(&check.index) == Some(index)
            });
            checked.then(|| same.push(index))?;
        }
        Some((array.project(Projection::Index(same)), *element))
    }

    /// The first block that ends in a test the read at `at` is behind and that every pass runs, one
    /// of `always`, when nothing from its end to the read writes memory.
    fn test_before(
        &self,
        at: Position,
        always: &[usize],
        predecessors: &[Vec<usize>],
    ) -> Option<usize> {
        let (mut block, mut end) = at;
        loop {
            let statements = &self.body.blocks[block].statements[..end];
            if !statements.iter().all(|it| self.writes_no_memory(&it.kind)) {
                return None;
            }
            let [before] = predecessors[block].as_slice() else {
                return None;
            };
            let data = &self.body.blocks[*before];
            match &data.terminator.kind {
                TerminatorKind::Branch { .. } if always.contains(before) => return Some(*before),
                TerminatorKind::Branch { .. }
                | TerminatorKind::Goto(_)
                | TerminatorKind::Assert { .. } => {}
                TerminatorKind::Call { destination, .. }
                    if is_mathematics(self.body, *before) && self.is_number(destination) => {}
                _ => return None,
            }
            (block, end) = (*before, data.statements.len());
        }
    }

    /// Whether `statement` only gives a value to a local that holds a number, or a number and
    /// whether it overflowed.
    fn writes_no_memory(&self, statement: &StatementKind<'db>) -> bool {
        match statement {
            StatementKind::Assign(place, Rvalue::CheckedBinary(..)) => place.projections.is_empty(),
            StatementKind::Assign(place, _) => self.is_number(place),
            StatementKind::Drop(_) | StatementKind::Accumulate { .. } => false,
        }
    }

    /// Whether `place` is a local that holds a number.
    fn is_number(&self, place: &Place) -> bool {
        let ty = self.body.locals[place.local.index()].ty;
        place.projections.is_empty() && matches!(ty.kind(self.db), TypeKind::Primitive(_))
    }
}

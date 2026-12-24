//! Loops whose iterations touch no array element another iteration changes, which LLVM may
//! compute several iterations of at once without a test when the program runs (roadmap 2.21).
//!
//! ```python
//! for i in range(1, rows):
//!     for j in range(columns):
//!         a[i, j] = 0.3 * a[i, j] + 0.7 * a[i - 1, j]
//! ```
//!
//! LLVM sees addresses, not arrays: the row the inner loop writes might overlap the one it reads.
//! So it writes the loop twice and compares the addresses before it picks one. To make the
//! comparison less often it moves it out of the outer loop, and compares all the rows written
//! with all the rows read. Those always overlap here, so the loop ran one element at a time.
//!
//! The backend knows more. Two elements of one array are the same only when each of their indices
//! is, and [two places that a function can change never
//! overlap](../../../docs/reference/values-and-references.md#places-and-overlap). So it looks at
//! each innermost loop that counts, and at each pair of elements in it of which one is written:
//!
//! - **Different arrays**, or arrays in different fields: different elements.
//! - **The same array, and some index is the same sum with the counter in it**, such as `j` in
//!   both: different elements in any two iterations.
//! - **The same array, and some index differs by a constant** that no iteration changes, such as
//!   `i` and `i - 1`: different elements always.
//!
//! When every pair is one of these, each load and store of an element joins the loop's *access
//! group*, and the loop's metadata says that iterations do not depend on each other through the
//! group. LLVM trusts that only for a loop whose every access to memory is in the group. Any
//! other access, such as one in a function the loop calls, brings its own comparison back.
//!
//! One more case is left alone: a loop that stores an element and later in the same iteration reads
//! or stores one that may be the same. LLVM takes the metadata to say that these two may trade
//! places as well when it gathers elements a constant distance apart, such as every second one.
//!
//! LLVM's rules for the metadata are in its language reference under `llvm.loop.parallel_accesses`.

mod index;
#[cfg(test)]
mod tests;

use crate::flow::{loop_blocks, predecessors};
use database::Db;
use index::{Indices, Sum, Within, constants};
use mir::{
    Argument, BlockId, Body, Local, Operand, Place, Projection, Rvalue, StatementKind,
    TerminatorKind,
};
use std::collections::{BTreeMap, BTreeSet};

/// The independent loops of a function's body.
#[derive(Default)]
pub(crate) struct Independent {
    /// The header of the loop each block is in, by the block's index, for the blocks of
    /// independent loops.
    headers: BTreeMap<usize, BlockId>,
    /// The access group of each loop whose blocks have been reached, by its header.
    pub(crate) groups: BTreeMap<BlockId, String>,
}

impl Independent {
    /// The independent loops of `body`.
    ///
    /// Cost: a look at each block, and for each innermost loop that stores an element a
    /// comparison of each pair of its elements and a look at its statements for each index.
    pub(crate) fn new<'db>(db: &'db dyn Db, body: &Body<'db>) -> Self {
        if !stores_element(body) {
            return Self::default();
        }
        let predecessors = predecessors(body);
        // A jump to an earlier block closes a loop only when the way to it leads through there.
        let loops: Vec<(usize, BlockId, BTreeSet<usize>)> = body
            .blocks
            .iter()
            .enumerate()
            .filter_map(|(last, block)| match block.terminator.kind {
                TerminatorKind::Goto(header) if header.index() <= last => {
                    let blocks = loop_blocks(&predecessors, last, header.index())?;
                    Some((last, header, blocks))
                }
                _ => None,
            })
            .collect();
        let constants = constants(body);
        let mut headers = BTreeMap::new();
        for (last, header, blocks) in &loops {
            // Another jump back means a loop inside this one, or a second way to go round it.
            let innermost = loops
                .iter()
                .all(|(end, ..)| end == last || !blocks.contains(end));
            if innermost
                && is_independent(
                    (db, body, &constants),
                    &predecessors,
                    blocks,
                    *last,
                    *header,
                )
            {
                headers.extend(blocks.iter().map(|&block| (block, *header)));
            }
        }
        Self {
            headers,
            groups: BTreeMap::new(),
        }
    }

    /// The header of the independent loop that `block` is in and `place` names an element in.
    pub(crate) fn header(&self, block: BlockId, place: &Place) -> Option<BlockId> {
        let header = self.headers.get(&block.index())?;
        element(place).is_some().then_some(*header)
    }
}

/// An element of an array, as a place names it.
struct Element<'b> {
    /// The steps from the place's local to the array.
    path: &'b [Projection],
    /// The view of the array the indices are of: a slice or the transpose.
    view: Option<&'b Projection>,
    /// The local that holds each index.
    indices: &'b [Local],
}

/// One element the loop reads or writes.
struct Access<'b> {
    /// The local that holds the array, or the struct it is in.
    local: Local,
    /// The steps from the local to the array.
    path: &'b [Projection],
    /// The value of the array's own index in each dimension.
    indices: Vec<Option<Sum>>,
    /// Whether the loop writes it.
    written: bool,
    /// The block that does, by index, and how many of its statements run before.
    at: (usize, usize),
}

/// Whether any statement of `body` stores an element, which few functions with loops do not.
fn stores_element(body: &Body<'_>) -> bool {
    let mut statements = body.blocks.iter().flat_map(|block| &block.statements);
    statements.any(|statement| match &statement.kind {
        StatementKind::Assign(place, _) => element(place).is_some(),
        _ => false,
    })
}

/// The element `place` names, of an array that a local or a struct in it holds, directly or
/// through one view of it. An element of an array in a list, or of a view of a view, does not
/// count.
fn element(place: &Place) -> Option<Element<'_>> {
    let position =
        (place.projections.iter()).position(|step| !matches!(step, Projection::Field(_)))?;
    let (path, steps) = place.projections.split_at(position);
    let (view, steps) = match steps {
        [
            view @ (Projection::Slice(_) | Projection::Transpose(_)),
            steps @ ..,
        ] => (Some(view), steps),
        _ => (None, steps),
    };
    let [Projection::Index(indices), part @ ..] = steps else {
        return None;
    };
    (part.iter())
        .all(|step| matches!(step, Projection::Field(_)))
        .then_some(Element {
            path,
            view,
            indices,
        })
}

/// Whether no iteration of the loop of `blocks`, which the jump from block `last` back to
/// `header` closes, writes an element another iteration reads or writes, as the module's
/// documentation says.
fn is_independent(
    (db, body, constants): Within<'_, '_>,
    predecessors: &[Vec<usize>],
    blocks: &BTreeSet<usize>,
    last: usize,
    header: BlockId,
) -> bool {
    let Some(indices) = Indices::new(
        (db, body, constants),
        predecessors,
        blocks,
        last,
        header.index(),
    ) else {
        return false;
    };
    let Some(accesses) = accesses(body, blocks, &indices) else {
        return false;
    };
    accesses.iter().any(|access| access.written)
        && accesses.iter().all(|written| {
            !written.written
                || (!indices.replaces(written.local)
                    && accesses.iter().all(|other| {
                        are_apart(&body.lent, written, other, Sum::is_apart)
                            && (are_apart(&body.lent, written, other, Sum::differs)
                                || !indices.follows(other.at, written.at))
                    }))
        })
}

/// Whether `first` and `second` are different elements: they are of different arrays, or `apart`
/// says that their indices in some dimension are never the same. A `lent` local ([`Body::lent`])
/// is a second handle on an array, which may be that of any other local.
fn are_apart(
    lent: &BTreeSet<Local>,
    first: &Access<'_>,
    second: &Access<'_>,
    apart: fn(&Sum, &Sum) -> bool,
) -> bool {
    if first.local != second.local {
        return !lent.contains(&first.local) && !lent.contains(&second.local);
    }
    if first.path != second.path {
        return first
            .path
            .iter()
            .zip(second.path)
            .any(|(first, second)| first != second);
    }
    (first.indices.iter().zip(&second.indices)).any(|indices| match indices {
        (Some(first), Some(second)) => apart(first, second),
        _ => false,
    })
}

/// Every element the loop of `blocks` reads or writes in its own statements, or hands to what it
/// calls; or `None` when it holds something this module does not look into.
fn accesses<'b>(
    body: &'b Body<'_>,
    blocks: &BTreeSet<usize>,
    indices: &Indices<'b, '_>,
) -> Option<Vec<Access<'b>>> {
    let mut found = Vec::new();
    for &index in blocks {
        let block = &body.blocks[index];
        let mut add = |place: &'b Place, before: usize, written: bool| {
            if let Some(element) = element(place) {
                found.push(Access {
                    local: place.local,
                    path: element.path,
                    indices: indices.element(&element, index, before),
                    written,
                    at: (index, before),
                });
            }
        };
        for (before, statement) in block.statements.iter().enumerate() {
            match &statement.kind {
                StatementKind::Assign(place, value) => {
                    add(place, before, true);
                    for place in operands(value)?.into_iter().filter_map(read) {
                        add(place, before, false);
                    }
                }
                StatementKind::Drop(_) => {}
                StatementKind::Accumulate { .. } => return None,
            }
        }
        for (place, written) in decides(&block.terminator.kind)? {
            add(place, block.statements.len(), written);
        }
    }
    Some(found)
}

/// The place `operand` reads.
fn read<'b>(operand: &'b Operand<'_>) -> Option<&'b Place> {
    match operand {
        Operand::Copy(place) | Operand::Move(place) => Some(place),
        Operand::Constant(_) => None,
    }
}

/// The operands `value` computes with, or `None` when it reads places in a way of its own.
fn operands<'b, 'db>(value: &'b Rvalue<'db>) -> Option<Vec<&'b Operand<'db>>> {
    match value {
        Rvalue::Use(operand)
        | Rvalue::Unary(_, operand)
        | Rvalue::Convert(operand, _)
        | Rvalue::Reinterpret(operand, _) => Some(vec![operand]),
        Rvalue::Binary(_, left, right) | Rvalue::CheckedBinary(_, left, right) => {
            Some(vec![left, right])
        }
        Rvalue::Aggregate(_, operands)
        | Rvalue::NewArray(_, operands)
        | Rvalue::ZeroedArray(_, operands)
        | Rvalue::Reshaped(_, operands) => Some(operands.iter().collect()),
        // The shape of an array or the kind of a value, not an element.
        Rvalue::Length(..)
        | Rvalue::Stride(..)
        | Rvalue::IsPresent(_)
        | Rvalue::ErrorIndex(_)
        | Rvalue::MemberIndex(_) => Some(Vec::new()),
        Rvalue::Elementwise(_) | Rvalue::Format(_) => None,
    }
}

/// The places `terminator` reads, each with whether what it calls may change it, or `None` when
/// it runs a loop of its own.
fn decides<'b>(terminator: &'b TerminatorKind<'_>) -> Option<Vec<(&'b Place, bool)>> {
    let read = |operand: &'b Operand<'_>| read(operand).map(|place| (place, false));
    match terminator {
        TerminatorKind::Branch { condition, .. } | TerminatorKind::Assert { condition, .. } => {
            Some(read(condition).into_iter().collect())
        }
        TerminatorKind::Switch { value, .. } => Some(read(value).into_iter().collect()),
        TerminatorKind::Call { arguments, .. } => Some(
            arguments
                .iter()
                .filter_map(|argument| match argument {
                    Argument::Owned(operand) => read(operand),
                    Argument::Borrow(place) | Argument::Spread(place) => Some((place, false)),
                    Argument::InOut(place) => Some((place, true)),
                })
                .collect(),
        ),
        TerminatorKind::Goto(_)
        | TerminatorKind::Return
        | TerminatorKind::Raise(_)
        | TerminatorKind::Unreachable => Some(Vec::new()),
        TerminatorKind::ParallelFor { .. } => None,
    }
}

//! The ways through a body: which block leads to which, its loops, and what a way may pass by.

use mir::{BlockId, Body, TerminatorKind};
use std::collections::{BTreeMap, BTreeSet};

/// The blocks that jump to each block of `body`, by block.
pub(crate) fn predecessors(body: &Body<'_>) -> Vec<Vec<usize>> {
    let mut predecessors = vec![Vec::new(); body.blocks.len()];
    for (index, block) in body.blocks.iter().enumerate() {
        for target in successors(&block.terminator.kind) {
            predecessors[target.index()].push(index);
        }
    }
    predecessors
}

/// Whether some way from `first` to one of `ends`, inside the blocks between them, passes the
/// block `passed` by.
///
/// Cost: a walk over those blocks.
pub(crate) fn passed_by(
    predecessors: &[Vec<usize>],
    passed: usize,
    ends: &[usize],
    first: usize,
) -> bool {
    let mut seen = BTreeSet::from([passed]);
    let mut waiting = ends.to_vec();
    while let Some(block) = waiting.pop() {
        if seen.insert(block) {
            if block == first {
                return true;
            }
            waiting.extend(&predecessors[block]);
        }
    }
    false
}

/// Whether a block of the loop of `blocks` other than the one at `header` leaves the loop, other
/// than to where the program cannot get.
pub(crate) fn leaves_early(body: &Body<'_>, blocks: &BTreeSet<usize>, header: usize) -> bool {
    let kind = |block: usize| &body.blocks[block].terminator.kind;
    blocks.iter().any(|&block| {
        block != header
            && successors(kind(block)).iter().any(|target| {
                !blocks.contains(&target.index())
                    && !matches!(kind(target.index()), TerminatorKind::Unreachable)
            })
    })
}

/// The blocks of the loop that the jump from block `from` back to block `header` closes: those
/// that reach `from` without passing `header`. `None` when the function's entry does too, so the
/// jump goes to an earlier block but closes no loop.
pub(crate) fn loop_blocks(
    predecessors: &[Vec<usize>],
    from: usize,
    header: usize,
) -> Option<BTreeSet<usize>> {
    let mut blocks = BTreeSet::from([header]);
    let mut waiting = vec![from];
    while let Some(block) = waiting.pop() {
        if blocks.insert(block) {
            if block == 0 {
                return None;
            }
            waiting.extend(&predecessors[block]);
        }
    }
    Some(blocks)
}

/// Whether `body` has a loop inside a loop.
///
/// Cost: a walk over each loop's blocks.
pub(crate) fn has_nested_loops(body: &Body<'_>) -> bool {
    let predecessors = predecessors(body);
    let mut loops: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for (header, before) in predecessors.iter().enumerate() {
        for &from in before.iter().filter(|&&from| from >= header) {
            if let Some(blocks) = loop_blocks(&predecessors, from, header) {
                loops.entry(header).or_default().extend(blocks);
            }
        }
    }
    loops.iter().any(|(outer, blocks)| {
        loops
            .keys()
            .any(|inner| inner != outer && blocks.contains(inner))
    })
}

/// The blocks `terminator` may jump to.
pub(crate) fn successors(terminator: &TerminatorKind<'_>) -> Vec<BlockId> {
    match terminator {
        TerminatorKind::Goto(target)
        | TerminatorKind::Assert { target, .. }
        | TerminatorKind::ParallelFor { target, .. } => vec![*target],
        TerminatorKind::Branch {
            then, otherwise, ..
        } => vec![*then, *otherwise],
        TerminatorKind::Switch {
            cases, otherwise, ..
        } => {
            let cases = cases.iter().map(|&(_, target)| target);
            cases.chain([*otherwise]).collect()
        }
        TerminatorKind::Call { target, error, .. } => {
            let error = error.as_ref().map(|edge| edge.target);
            [*target].into_iter().chain(error).collect()
        }
        TerminatorKind::Return | TerminatorKind::Raise(_) | TerminatorKind::Unreachable => {
            Vec::new()
        }
    }
}

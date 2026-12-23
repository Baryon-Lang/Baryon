//! What the `control` module needs to know about a body's jumps before it writes them: which
//! block runs before which, which blocks dominate others, and which blocks form each loop.
//!
//! A block *dominates* another when every path to the second goes through the first. A *loop*
//! is a header block and every block that can reach a jump back to it without passing through
//! it; Baryon has no `goto`, so the header dominates them all.

use crate::Unsupported;
use mir::{BlockId, Body, TerminatorKind};
use std::collections::BTreeSet;

/// The jumps of one body. Blocks are named by their position in the body.
pub(crate) struct Graph {
    /// Each block's place in reverse postorder, where a block comes after every block that
    /// jumps forward to it; `None` for a block nothing reaches.
    order: Vec<Option<usize>>,
    /// Each block's closest dominator; the entry block is its own.
    dominator: Vec<usize>,
    /// How many forward jumps lead to each block, counting two from one block as two.
    entries: Vec<usize>,
    /// The blocks of each loop, by its header; empty for a block that heads none.
    loops: Vec<BTreeSet<usize>>,
}

/// The blocks a terminator may go to, one per jump.
pub(crate) fn successors(terminator: &TerminatorKind<'_>) -> Vec<usize> {
    let blocks: Vec<BlockId> = match terminator {
        TerminatorKind::Goto(target) | TerminatorKind::Assert { target, .. } => vec![*target],
        TerminatorKind::Branch {
            then, otherwise, ..
        } => vec![*then, *otherwise],
        TerminatorKind::Switch {
            cases, otherwise, ..
        } => cases
            .iter()
            .map(|(_, target)| *target)
            .chain([*otherwise])
            .collect(),
        TerminatorKind::Call { target, error, .. }
        | TerminatorKind::ParallelFor {
            target,
            device: error,
            ..
        } => std::iter::once(*target)
            .chain(error.as_ref().map(|edge| edge.target))
            .collect(),
        TerminatorKind::Return | TerminatorKind::Raise(_) | TerminatorKind::Unreachable => {
            Vec::new()
        }
    };
    blocks.into_iter().map(BlockId::index).collect()
}

impl Graph {
    /// The graph of `body`.
    ///
    /// Cost: a few passes over the blocks, and more only for a body whose loops nest deeply.
    pub(crate) fn new(body: &Body<'_>) -> Result<Self, Unsupported> {
        let next: Vec<Vec<usize>> = body
            .blocks
            .iter()
            .map(|block| successors(&block.terminator.kind))
            .collect();
        let sequence = reverse_postorder(&next);
        let mut order = vec![None; next.len()];
        for (position, &block) in sequence.iter().enumerate() {
            order[block] = Some(position);
        }
        let mut before = vec![Vec::new(); next.len()];
        for &block in &sequence {
            for &target in &next[block] {
                before[target].push(block);
            }
        }
        let dominator = dominators(&sequence, &order, &before);
        let mut graph = Self {
            order,
            dominator,
            entries: vec![0; next.len()],
            loops: vec![BTreeSet::new(); next.len()],
        };
        for &block in &sequence {
            for &target in &next[block] {
                if graph.order[target] > graph.order[block] {
                    graph.entries[target] += 1;
                } else if graph.dominates(target, block) {
                    collect_loop(&mut graph.loops[target], target, block, &before);
                } else {
                    return Err(Unsupported::new("a loop with two ways in"));
                }
            }
        }
        Ok(graph)
    }

    /// Whether every path to `block` goes through `other`, which `block` itself does.
    fn dominates(&self, other: usize, mut block: usize) -> bool {
        while block != other {
            if self.dominator[block] == block {
                return false;
            }
            block = self.dominator[block];
        }
        true
    }

    /// The blocks of the loop `header` heads, itself included; empty when it heads none.
    pub(crate) fn members(&self, header: usize) -> &BTreeSet<usize> {
        &self.loops[header]
    }

    /// Whether more than one forward jump leads to `block`, so it is written once, where the
    /// paths to it meet.
    pub(crate) fn merges(&self, block: usize) -> bool {
        self.entries[block] > 1
    }

    /// The blocks whose closest dominator is one of `parents`, and that `wanted` accepts, each
    /// after every block that jumps forward to it.
    pub(crate) fn children(
        &self,
        parents: &BTreeSet<usize>,
        wanted: impl Fn(usize) -> bool,
    ) -> Vec<usize> {
        let mut children: Vec<usize> = (1..self.dominator.len())
            .filter(|&block| {
                self.order[block].is_some()
                    && parents.contains(&self.dominator[block])
                    && !parents.contains(&block)
                    && wanted(block)
            })
            .collect();
        children.sort_by_key(|&block| self.order[block]);
        children
    }
}

/// The blocks the entry reaches, each before every block it jumps forward to.
fn reverse_postorder(next: &[Vec<usize>]) -> Vec<usize> {
    let mut seen = vec![false; next.len()];
    let mut finished = Vec::new();
    // Each block being visited, with how many of its jumps were followed.
    let mut open = Vec::new();
    if let Some(entry) = seen.first_mut() {
        *entry = true;
        open.push((0, 0));
    }
    while let Some((block, followed)) = open.last_mut() {
        if let Some(&target) = next[*block].get(*followed) {
            *followed += 1;
            if !seen[target] {
                seen[target] = true;
                open.push((target, 0));
            }
        } else {
            finished.push(*block);
            open.pop();
        }
    }
    finished.reverse();
    finished
}

/// Each block's closest dominator, by the method of Cooper, Harvey and Kennedy ("A Simple,
/// Fast Dominance Algorithm", 2001): start from the first jump to each block and move up until
/// the jumps to it agree.
fn dominators(sequence: &[usize], order: &[Option<usize>], before: &[Vec<usize>]) -> Vec<usize> {
    let mut dominator: Vec<Option<usize>> = vec![None; order.len()];
    if let Some(entry) = dominator.first_mut() {
        *entry = Some(0);
    }
    let mut changed = true;
    while changed {
        changed = false;
        for &block in sequence.iter().skip(1) {
            let mut closest = None;
            for &from in &before[block] {
                if dominator[from].is_none() {
                    continue;
                }
                closest = Some(match closest {
                    None => from,
                    Some(other) => meet(from, other, order, &dominator),
                });
            }
            if dominator[block] != closest {
                dominator[block] = closest;
                changed = true;
            }
        }
    }
    dominator
        .into_iter()
        .map(|dominator| dominator.unwrap_or(0))
        .collect()
}

/// The closest block that dominates both `a` and `b`.
fn meet(mut a: usize, mut b: usize, order: &[Option<usize>], dominator: &[Option<usize>]) -> usize {
    while a != b {
        if order[a] > order[b] {
            a = dominator[a].unwrap_or(0);
        } else {
            b = dominator[b].unwrap_or(0);
        }
    }
    a
}

/// Adds to `members` the loop that the jump from `last` back to `header` makes: both, and every
/// block that reaches `last` without going through `header`.
fn collect_loop(members: &mut BTreeSet<usize>, header: usize, last: usize, before: &[Vec<usize>]) {
    members.insert(header);
    let mut open = vec![last];
    while let Some(block) = open.pop() {
        if members.insert(block) {
            open.extend(&before[block]);
        }
    }
}

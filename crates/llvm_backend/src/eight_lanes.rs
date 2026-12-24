//! `math.exp`, the logarithms, `math.sin`, `math.cos`, `math.asin`, `math.atan`, `math.atan2`,
//! `math.hypot` and powers of an `f64` in a loop, computed for eight iterations at once (roadmap
//! 1.13.26, 1.13.28 for powers, 1.13.42 for arctangents and hypotenuses, 1.13.44 for logarithms and
//! 4.7.48 for arcsines).
//!
//! The runtime's functions of eight numbers, such as `baryon_rt_exp_f64x8`, give the same bits as
//! those of one, so whether LLVM uses them never shows in a result. Two marks let it:
//!
//! - **The call** of the function of one number names a function of a vector of eight that may
//!   stand in for eight calls, in LLVM's own `vector-function-abi-variant` attribute. That one is
//!   written by the `functions_of_eight` module, since the runtime's takes its vectors in pairs.
//! - **The loop** that holds the call asks for eight iterations to a step in its metadata
//!   ([`Lanes::wanted`]). LLVM would choose two, the floats in a register of the oldest processor a
//!   program runs on, but a call that computes eight picks the registers of the processor it
//!   finds.
//!
//! A call behind a test, as in `if r < cutoff: total += exp(-r)`, runs only where the test holds
//! (roadmap 1.13.30). It names another function of eight, which also takes which of the eight need
//! the call, returns at once when none does, and calls the function of one number when only one
//! does. `clang` before version 17 calls it without that answer, for every element, so
//! [`without_masks`](crate::without_masks) takes its name out of a module for them, and the calls
//! stay one at a time. So do they where the test also guards an element that LLVM could
//! [reach](crate::tested_memory) only one iteration at a time, and in a loop that holds another. The
//! `bounds_hoisting` crate reads what it can before the test (roadmap 2.30).
//!
//! A sine and a cosine of one angle share a function of eight that gives both (roadmap 1.13.31).
//!
//! A call behind a test whose argument the loop does not change, `cos(angle)`, is left to LLVM,
//! which makes it once before the loop.
//!
//! Mathematics in a small function that the loop calls counts as the loop's own, which the
//! `helpers` module explains.
//!
//! LLVM still decides whether the loop may be vectorized, and leaves one that may not as it is.
//! Asking for a width also tells LLVM that it may add floats in another order, so the driver
//! passes the `-hints-allow-reordering=false` that takes that back: a sum adds in index order.

use crate::flow::{leaves_early, loop_blocks, passed_by, predecessors};
use crate::helpers::Helper;
use crate::math::is_intrinsic;
use crate::tested_memory::{reached_by_some, reads_early};
use crate::ty::Types;
use crate::unchanging::Unchanging;
use mir::{BlockId, Body, Builtin, Callee, MathFunction, TerminatorKind};
use std::collections::BTreeSet;

/// The loops of a function's body that could compute eight iterations at a time.
#[derive(Default)]
pub(crate) struct Lanes {
    /// Every loop of a body that takes one of the functions of [`EIGHT`]; none for another.
    pub(crate) loops: Vec<Loop>,
    /// The headers of the loops that hold a call written so far with a function of eight.
    pub(crate) wanted: BTreeSet<BlockId>,
    /// Whether the body is that of a function whose callers may compute eight of its calls at
    /// once (the `helpers` module), so that its own calls are marked for them.
    helper: bool,
}

/// A loop of a body.
pub(crate) struct Loop {
    /// The block each iteration starts at.
    pub(crate) header: BlockId,
    /// The block each iteration ends with, which jumps back to the header.
    pub(crate) last: usize,
    /// Its blocks, by index, the header among them.
    pub(crate) blocks: BTreeSet<usize>,
    /// Whether LLVM can likely vectorize it: every call is of a mathematical function, and no
    /// check in it can stop the program, which would leave the loop from its middle.
    vectorizable: bool,
    /// Whether an iteration runs to its last block: only the header leaves the loop.
    whole: bool,
    /// The blocks an iteration may pass by, when one of them calls a function with a form for
    /// eight numbers; empty when every iteration makes every such call.
    pub(crate) skipped: BTreeSet<usize>,
    /// Whether the calls an iteration may pass by include one that stops eight iterations from
    /// sharing the rest: a function with no form for eight numbers, or one of the program's own
    /// that takes such mathematics; or whether they come with an element that LLVM could
    /// [reach](reached_by_some) only one iteration at a time; or whether the loop
    /// [holds another](holds_loop), which may run a call, and the addition it feeds, many times in
    /// one iteration.
    mixed: bool,
    /// The blocks that may be passed by and call a function of arguments no iteration changes.
    unchanging: BTreeSet<usize>,
    /// The blocks every iteration runs that [read an element early](reads_early).
    early: BTreeSet<usize>,
}

impl Loop {
    /// Whether eight iterations can share its calls of functions with a form for eight numbers.
    fn shares(&self) -> bool {
        self.whole && (self.skipped.is_empty() || (self.vectorizable && !self.mixed))
    }

    /// Whether eight iterations can share calls some of them pass by.
    pub(crate) fn shares_tested(&self) -> bool {
        self.shares() && !self.skipped.is_empty()
    }
}

/// How the loop around a call lets eight iterations share it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sharing {
    /// Not at all.
    No,
    /// Every iteration makes the call, or every call of the function it is in.
    Always,
    /// Some iterations may pass it by.
    Tested,
    /// It gives every iteration the same result, so LLVM makes it once, before the loop.
    Once,
}

impl Lanes {
    /// The loops of `body`, where nothing is written yet.
    ///
    /// Cost: a look at each call, and a walk over each loop's blocks where one is of a function
    /// of eight numbers.
    pub(crate) fn new<'db>(types: Types<'_, 'db>, body: &Body<'db>) -> Self {
        let Types {
            db: database,
            helper,
            ..
        } = types;
        let helpers: Vec<Option<bool>> = (body.blocks.iter())
            .map(|block| match &block.terminator.kind {
                TerminatorKind::Call {
                    callee:
                        Callee::Function {
                            item,
                            type_arguments,
                        },
                    error: None,
                    ..
                } => helper(*item, type_arguments),
                _ => None,
            })
            .collect();
        let calls = (body.blocks.iter()).any(|block| has_eight(&block.terminator.kind));
        if !calls && !helpers.contains(&Some(true)) {
            return Self::default();
        }
        let predecessors = predecessors(body);
        let mut loops = Vec::new();
        for (index, block) in body.blocks.iter().enumerate() {
            if let TerminatorKind::Goto(header) = block.terminator.kind
                && header.index() <= index
                && let Some(blocks) = loop_blocks(&predecessors, index, header.index())
            {
                let vectorizable = blocks.iter().all(|&held| {
                    let terminator = &body.blocks[held].terminator.kind;
                    match terminator {
                        TerminatorKind::Call { .. } => {
                            mathematics(terminator).is_some() || helpers[held].is_some()
                        }
                        TerminatorKind::Assert { .. } => false,
                        _ => true,
                    }
                });
                let (skipped, unchanging) = skipped(
                    body,
                    &helpers,
                    &predecessors,
                    &blocks,
                    index,
                    header.index(),
                );
                let alone = |held: &usize| {
                    let terminator = &body.blocks[*held].terminator.kind;
                    mathematics(terminator).is_some_and(|function| !is_intrinsic(function))
                        && !has_eight(terminator)
                };
                loops.push(Loop {
                    header,
                    last: index,
                    vectorizable,
                    whole: !leaves_early(body, &blocks, header.index()),
                    mixed: holds_loop(&predecessors, &blocks, header.index())
                        || reached_by_some(body, &blocks, &skipped)
                        || skipped.iter().any(|&held| helpers[held] == Some(true))
                        || skipped.difference(&unchanging).any(alone),
                    early: (blocks.difference(&skipped).copied())
                        .filter(|&held| reads_early(&body.blocks[held]))
                        .collect(),
                    skipped,
                    unchanging,
                    blocks,
                });
            }
        }
        // A `while` loop with a `continue` jumps back from two places, and is held once for each.
        // Such a loop shares only what every iteration does, whichever way it goes back.
        let alone: Vec<bool> = loops
            .iter()
            .map(|held| {
                let ways = loops.iter().filter(|other| other.header == held.header);
                ways.clone().count() == 1 || ways.clone().all(|way| way.skipped.is_empty())
            })
            .collect();
        for (held, alone) in loops.iter_mut().zip(alone) {
            held.whole &= alone;
        }
        let mut lanes = Self {
            loops,
            wanted: BTreeSet::new(),
            helper: Helper::of(database, body).is_some_and(|helper| helper.mathematics),
        };
        for (index, _) in helpers
            .iter()
            .enumerate()
            .filter(|(_, one)| **one == Some(true))
        {
            let block = BlockId::new(index);
            if lanes.innermost(block).is_some_and(|held| held.vectorizable) {
                lanes.want(block);
            }
        }
        lanes
    }

    /// The innermost loop that holds `block`.
    fn innermost(&self, block: BlockId) -> Option<&Loop> {
        self.loops
            .iter()
            .filter(|held| held.blocks.contains(&block.index()))
            .min_by_key(|held| held.blocks.len())
    }

    /// Whether LLVM can likely compute eight iterations' sines and cosines of one angle in `block`
    /// at once: those of a loop it can vectorize, or of a function its callers compute eight
    /// calls of.
    pub(crate) fn shares_pairs(&self, block: BlockId) -> bool {
        match self.innermost(block) {
            Some(held) => {
                held.vectorizable && held.shares() && !held.unchanging.contains(&block.index())
            }
            None => self.helper,
        }
    }

    /// Whether the innermost loop around `first` is the one around `second`, or neither is in one,
    /// and neither block or both may be passed by where iterations share calls.
    pub(crate) fn together(&self, first: BlockId, second: BlockId) -> bool {
        let place = |block: BlockId| {
            self.innermost(block).map(|held| {
                let tested = held.shares_tested() && held.skipped.contains(&block.index());
                (held.header, tested)
            })
        };
        place(first) == place(second)
    }

    /// Whether the call in `block` is behind a test and gives every iteration of its loop the same
    /// result.
    pub(crate) fn once(&self, block: BlockId) -> bool {
        self.innermost(block)
            .is_some_and(|held| held.unchanging.contains(&block.index()))
    }

    /// Whether `block` reads an element for a call behind the test it ends in, which eight
    /// iterations share.
    pub(crate) fn reads_early(&self, block: BlockId) -> bool {
        self.innermost(block)
            .is_some_and(|held| held.shares_tested() && held.early.contains(&block.index()))
    }

    /// How eight iterations can share the call in `block`, and notes the loop when they can.
    pub(crate) fn want(&mut self, block: BlockId) -> Sharing {
        let Some(held) = self.innermost(block) else {
            return if self.helper {
                Sharing::Always
            } else {
                Sharing::No
            };
        };
        if held.unchanging.contains(&block.index()) {
            return Sharing::Once;
        }
        if !held.shares() {
            return Sharing::No;
        }
        let sharing = if held.skipped.contains(&block.index()) {
            Sharing::Tested
        } else {
            Sharing::Always
        };
        let header = held.header;
        self.wanted.insert(header);
        sharing
    }
}

/// The mathematical function `terminator` calls, if it calls one.
pub(crate) fn mathematics(terminator: &TerminatorKind<'_>) -> Option<MathFunction> {
    match terminator {
        TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Math(function)),
            ..
        } => Some(*function),
        _ => None,
    }
}

/// The functions that have a form for eight numbers.
const EIGHT: [MathFunction; 11] = [
    MathFunction::Exp,
    MathFunction::Log,
    MathFunction::Log2,
    MathFunction::Log10,
    MathFunction::Sin,
    MathFunction::Cos,
    MathFunction::Power,
    MathFunction::Asin,
    MathFunction::Atan,
    MathFunction::Atan2,
    MathFunction::Hypot,
];

/// Whether `terminator` calls a function that has a form for eight numbers.
pub(crate) fn has_eight(terminator: &TerminatorKind<'_>) -> bool {
    mathematics(terminator).is_some_and(|function| EIGHT.contains(&function))
}

/// The blocks of the loop of `blocks`, which the jump from block `last` back to `header` closes,
/// that some way from `header` to `last` passes by, and those of them that call a mathematical
/// function of arguments the loop does not change. The first set is empty when no other call that
/// [`has_eight`], or of a function that makes one, as `helpers` says by block, is in it.
///
/// Cost: a walk over the loop's blocks for each mathematical call, and for each block when one of
/// a function of eight is passed by.
fn skipped(
    body: &Body<'_>,
    helpers: &[Option<bool>],
    predecessors: &[Vec<usize>],
    blocks: &BTreeSet<usize>,
    last: usize,
    header: usize,
) -> (BTreeSet<usize>, BTreeSet<usize>) {
    let kind = |block: usize| &body.blocks[block].terminator.kind;
    let takes_eight = |block: usize| helpers[block] == Some(true) || has_eight(kind(block));
    let calls = |block: usize| helpers[block] == Some(true) || mathematics(kind(block)).is_some();
    let passed_by = |passed: usize| passed_by(predecessors, passed, &[last], header);
    let tested = blocks
        .iter()
        .copied()
        .filter(|&block| calls(block) && passed_by(block));
    let (unchanging, changing): (BTreeSet<usize>, BTreeSet<usize>) =
        tested.partition(|&block| Unchanging::new(body, blocks).terminator(kind(block)));
    if !changing.iter().any(|&block| takes_eight(block)) {
        return (BTreeSet::new(), unchanging);
    }
    let skipped = blocks.iter().copied().filter(|&block| passed_by(block));
    (skipped.collect(), unchanging)
}

/// Whether a loop lies in the loop of `blocks` that starts at `header`: some of its blocks can be
/// passed twice in one iteration.
///
/// Cost: a look at each block's predecessors, again for each block that only looped blocks lead to.
fn holds_loop(predecessors: &[Vec<usize>], blocks: &BTreeSet<usize>, header: usize) -> bool {
    let mut left = blocks.clone();
    left.remove(&header);
    // A block that no block left leads to is in no loop, and neither is one it alone leads to.
    loop {
        let before = left.len();
        let reached = left.clone();
        left.retain(|&block| (predecessors[block].iter()).any(|from| reached.contains(from)));
        if left.len() == before {
            return before > 0;
        }
    }
}

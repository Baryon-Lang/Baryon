//! `math.exp`, `math.sin` and `math.cos` of an `f64` in a loop, computed for eight iterations at
//! once (roadmap 1.13.26).
//!
//! The runtime's functions of eight numbers, such as `baryon_rt_exp_f64x8`, give the same bits as
//! those of one, so whether LLVM uses them never shows in a result. Two marks let it:
//!
//! - **The call** of the function of one number names a function of a vector of eight that may
//!   stand in for eight calls, in LLVM's own `vector-function-abi-variant` attribute. That one is
//!   [written here](Lanes::wrapper), since the runtime's takes its vectors in pairs.
//! - **The loop** that holds the call asks for eight iterations to a step in its metadata
//!   ([`Lanes::wanted`]). LLVM would choose two, the floats in a register of the oldest processor a
//!   program runs on, but a call that computes eight picks the registers of the processor it
//!   finds.
//!
//! A loop is left alone when one of those calls is behind a test, as in `if r < cutoff: total +=
//! exp(-r)`. Eight iterations at once compute both sides of a test and keep one, so a loop that
//! rarely needs its `exp` would pay for all of them.
//!
//! LLVM still decides whether the loop may be vectorized, and leaves one that may not as it is.
//! Asking for a width also tells LLVM that it may add floats in another order, so the driver
//! passes the `-hints-allow-reordering=false` that takes that back: a sum adds in index order.

use crate::function::Function;
use mir::{BlockId, Body, Builtin, Callee, MathFunction, TerminatorKind};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// The loops of a function's body that could compute eight iterations at a time.
#[derive(Default)]
pub(crate) struct Lanes {
    /// Every loop of a body that takes an exponential, a sine or a cosine; none for another.
    loops: Vec<Loop>,
    /// The headers of the loops that hold a call written so far with a function of eight.
    pub(crate) wanted: BTreeSet<BlockId>,
}

/// A loop of a body.
struct Loop {
    /// The block each iteration starts at.
    header: BlockId,
    /// Its blocks, by index, the header among them.
    blocks: BTreeSet<usize>,
    /// Whether LLVM can likely vectorize it: every call is of a mathematical function, and no
    /// check in it can stop the program, which would leave the loop from its middle.
    vectorizable: bool,
    /// Whether every iteration makes every call in it of a function with a form for eight
    /// numbers: none is behind a test, and no iteration ends the loop early.
    every_time: bool,
}

impl Lanes {
    /// The loops of `body`, where nothing is written yet.
    ///
    /// Cost: a look at each call, and a walk over each loop's blocks where one is of a function
    /// of eight numbers.
    pub(crate) fn new(body: &Body<'_>) -> Self {
        let calls = (body.blocks.iter()).any(|block| has_eight(&block.terminator.kind));
        if !calls {
            return Self::default();
        }
        let mut predecessors = vec![Vec::new(); body.blocks.len()];
        for (index, block) in body.blocks.iter().enumerate() {
            for target in successors(&block.terminator.kind) {
                predecessors[target.index()].push(index);
            }
        }
        let mut loops = Vec::new();
        for (index, block) in body.blocks.iter().enumerate() {
            if let TerminatorKind::Goto(header) = block.terminator.kind
                && header.index() <= index
                && let Some(blocks) = loop_blocks(&predecessors, index, header.index())
            {
                let vectorizable = blocks.iter().all(|&held| {
                    let terminator = &body.blocks[held].terminator.kind;
                    match terminator {
                        TerminatorKind::Call { .. } => mathematics(terminator).is_some(),
                        TerminatorKind::Assert { .. } => false,
                        _ => true,
                    }
                });
                loops.push(Loop {
                    header,
                    every_time: runs_every_time(body, &predecessors, &blocks, index, header),
                    blocks,
                    vectorizable,
                });
            }
        }
        // A `while` loop with a `continue` jumps back from two places, and is held once for each.
        let sometimes: BTreeSet<BlockId> = loops
            .iter()
            .filter(|held| !held.every_time)
            .map(|held| held.header)
            .collect();
        for held in &mut loops {
            held.every_time = !sometimes.contains(&held.header);
        }
        Self {
            loops,
            wanted: BTreeSet::new(),
        }
    }

    /// The innermost loop that holds `block`.
    fn innermost(&self, block: BlockId) -> Option<&Loop> {
        self.loops
            .iter()
            .filter(|held| held.blocks.contains(&block.index()))
            .min_by_key(|held| held.blocks.len())
    }

    /// Whether a sine and a cosine of one angle in `block` are better computed apart: LLVM can
    /// likely compute eight of each at once, for half the time of both together one at a time.
    /// It cannot vectorize a call that returns the two.
    pub(crate) fn apart(&self, block: BlockId) -> bool {
        self.innermost(block)
            .is_some_and(|held| held.vectorizable && held.every_time)
    }

    /// Whether the innermost loop around `first` is the one around `second`, or neither is in one.
    pub(crate) fn together(&self, first: BlockId, second: BlockId) -> bool {
        let header = |block| self.innermost(block).map(|held| held.header);
        header(first) == header(second)
    }

    /// Notes that the loop around `block` holds a call that eight iterations can share, and
    /// returns whether there is such a loop.
    fn want(&mut self, block: BlockId) -> bool {
        let header = self
            .innermost(block)
            .filter(|held| held.every_time)
            .map(|held| held.header);
        self.wanted.extend(header);
        header.is_some()
    }

    /// The symbol of the function of a vector of eight for `name`.
    fn symbol(name: &str) -> String {
        format!("baryon_{name}_f64x8")
    }

    /// The definition of the function of a vector of eight for `name`, which calls the
    /// runtime's.
    ///
    /// Its vectors arrive and leave in registers of two floats on every processor, as LLVM splits
    /// them. `weak_odr` keeps it until the loop vectorizer looks for it, though nothing calls it
    /// before, and lets every module that needs it hold one.
    fn wrapper(name: &str) -> String {
        let symbol = Self::symbol(name);
        let mut text = format!(
            "define weak_odr hidden <8 x double> @{symbol}(<8 x double> %x) nounwind willreturn \
             readnone {{\n  %results = alloca <8 x double>\n"
        );
        let mut pairs = Vec::new();
        for pair in 0..4 {
            let first = 2 * pair;
            let _ = writeln!(
                text,
                "  %pair{pair} = shufflevector <8 x double> %x, <8 x double> poison, <2 x i32> \
                 <i32 {first}, i32 {}>",
                first + 1
            );
            pairs.push(format!("<2 x double> %pair{pair}"));
        }
        let _ = write!(
            text,
            "  call void @baryon_rt_{name}_f64x8(ptr %results, {})\n  \
             %loaded = load <8 x double>, ptr %results\n  ret <8 x double> %loaded\n}}",
            pairs.join(", ")
        );
        text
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

/// Whether `terminator` calls a function that has a form for eight numbers.
fn has_eight(terminator: &TerminatorKind<'_>) -> bool {
    matches!(
        mathematics(terminator),
        Some(MathFunction::Exp | MathFunction::Sin | MathFunction::Cos)
    )
}

/// Whether each iteration of the loop of `blocks`, which the jump from block `from` back to
/// `header` closes, makes every call in it that [`has_eight`]: no way from the header to `from`
/// passes one by, and only the header leaves the loop.
///
/// Cost: a walk over the loop's blocks for each such call.
fn runs_every_time(
    body: &Body<'_>,
    predecessors: &[Vec<usize>],
    blocks: &BTreeSet<usize>,
    from: usize,
    header: BlockId,
) -> bool {
    let kind = |block: usize| &body.blocks[block].terminator.kind;
    let leaves = |&block: &usize| {
        block != header.index()
            && successors(kind(block)).iter().any(|target| {
                !blocks.contains(&target.index())
                    && !matches!(kind(target.index()), TerminatorKind::Unreachable)
            })
    };
    let passed_by = |call: usize| {
        let mut seen = BTreeSet::from([call]);
        let mut waiting = vec![from];
        while let Some(block) = waiting.pop() {
            if seen.insert(block) {
                if block == header.index() {
                    return true;
                }
                waiting.extend(&predecessors[block]);
            }
        }
        false
    };
    !blocks.iter().any(leaves)
        && !blocks
            .iter()
            .any(|&block| has_eight(kind(block)) && passed_by(block))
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

impl Function<'_, '_, '_> {
    /// The attribute for a call, in the block being written, of the runtime's rounded function
    /// `name` at the float type `suffix`, with a space before it. Nothing where there is no
    /// function of eight numbers, or no loop to use it in.
    pub(crate) fn in_lanes(&mut self, name: &str, suffix: &str) -> String {
        if suffix != "f64" || !matches!(name, "exp" | "sin" | "cos") || !self.lanes.want(self.block)
        {
            return String::new();
        }
        let runtime = format!("baryon_rt_{name}_f64x8");
        self.declare(
            &runtime,
            &format!(
                "declare void @{runtime}(ptr, <2 x double>, <2 x double>, <2 x double>, \
                 <2 x double>) nounwind willreturn"
            ),
        );
        let symbol = Lanes::symbol(name);
        self.declare(&symbol, &Lanes::wrapper(name));
        format!(" \"vector-function-abi-variant\"=\"_ZGV_LLVM_N8v_baryon_rt_{name}_f64({symbol})\"")
    }
}

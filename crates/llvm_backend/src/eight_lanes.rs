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
//! A call behind a test, as in `if r < cutoff: total += exp(-r)`, runs only where the test holds
//! (roadmap 1.13.30). It names [another function](Lanes::tested_wrapper) of eight, which also
//! takes which of the eight need the call, returns at once when none does, and calls the function
//! of one number when only one does. `clang` before version 17 calls it without that answer, for
//! every element, so [`without_masks`] takes its name out of a module for them, and the calls stay
//! one at a time. So do they in a loop with both a sine and a cosine behind a test: one call gives
//! both there, for less than two calls of eight when half the elements need them. And so do they
//! where the test also guards an element that LLVM could [reach](crate::tested_memory) only one
//! iteration at a time, and in a loop that holds another.
//!
//! A call behind a test whose argument the loop does not change, `cos(angle)`, is left to LLVM,
//! which makes it once before the loop.
//!
//! LLVM still decides whether the loop may be vectorized, and leaves one that may not as it is.
//! Asking for a width also tells LLVM that it may add floats in another order, so the driver
//! passes the `-hints-allow-reordering=false` that takes that back: a sum adds in index order.

use crate::function::Function;
use crate::math::is_intrinsic;
use crate::tested_memory::reached_by_some;
use crate::unchanging::Unchanging;
use mir::{BlockId, Body, Builtin, Callee, MathFunction, TerminatorKind};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// The loops of a function's body that could compute eight iterations at a time.
#[derive(Default)]
pub(crate) struct Lanes {
    /// Every loop of a body that takes an exponential, a sine or a cosine; none for another.
    pub(crate) loops: Vec<Loop>,
    /// The headers of the loops that hold a call written so far with a function of eight.
    pub(crate) wanted: BTreeSet<BlockId>,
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
    /// sharing the rest: a function with no form for eight numbers, or both a sine and a cosine;
    /// or whether they come with an element that LLVM could [reach](reached_by_some) only one
    /// iteration at a time; or whether the loop [holds another](holds_loop), which may run a call,
    /// and the addition it feeds, many times in one iteration.
    mixed: bool,
    /// The blocks that may be passed by and call a function of arguments no iteration changes.
    unchanging: BTreeSet<usize>,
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
    /// Not at all, or the call is in no loop.
    No,
    /// Every iteration makes the call.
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
                let (skipped, unchanging) =
                    skipped(body, &predecessors, &blocks, index, header.index());
                let tested: BTreeSet<&str> = skipped
                    .difference(&unchanging)
                    .filter_map(|&held| mathematics(&body.blocks[held].terminator.kind))
                    .filter(|&function| !is_intrinsic(function))
                    .map(MathFunction::name)
                    .collect();
                loops.push(Loop {
                    header,
                    last: index,
                    vectorizable,
                    whole: !leaves_early(body, &blocks, header.index()),
                    mixed: holds_loop(&predecessors, &blocks, header.index())
                        || reached_by_some(body, &blocks, &skipped)
                        || tested.contains(MathFunction::Sin.name())
                            && tested.contains(MathFunction::Cos.name())
                        || !tested
                            .iter()
                            .all(|name| EIGHT.iter().any(|one| one.name() == *name)),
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
            .is_some_and(|held| held.vectorizable && held.shares())
    }

    /// Whether the innermost loop around `first` is the one around `second`, or neither is in one.
    pub(crate) fn together(&self, first: BlockId, second: BlockId) -> bool {
        let header = |block| self.innermost(block).map(|held| held.header);
        header(first) == header(second)
    }

    /// Whether the call in `block` is behind a test and gives every iteration of its loop the same
    /// result.
    pub(crate) fn once(&self, block: BlockId) -> bool {
        self.innermost(block)
            .is_some_and(|held| held.unchanging.contains(&block.index()))
    }

    /// How eight iterations can share the call in `block`, and notes the loop when they can.
    pub(crate) fn want(&mut self, block: BlockId) -> Sharing {
        let Some(held) = self.innermost(block) else {
            return Sharing::No;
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

    /// The definition of the function of one number for a call of `name` behind a test: the
    /// runtime's, under a name LLVM may not move above the test. `noinline` keeps LLVM from seeing
    /// through it.
    fn one_tested(name: &str) -> String {
        format!(
            "define weak_odr hidden double @baryon_{name}_f64_tested(double %x) noinline nounwind \
             willreturn readnone {{\n  %y = tail call double @baryon_rt_{name}_f64(double %x)\n  \
             ret double %y\n}}"
        )
    }

    /// The definition of the function of a vector of eight for calls of `name` behind a test,
    /// with which of the eight need the call. The others get no value.
    ///
    /// With one, it calls the function of one number, which takes a third of the time of eight.
    /// With more, it calls that of eight, and gives it 1.0 for the numbers not needed, which it
    /// computes at full speed whatever they were.
    fn tested_wrapper(name: &str) -> String {
        let symbol = Self::symbol(name);
        let ones = ["double 1.0"; 8].join(", ");
        format!(
            "define weak_odr hidden <8 x double> @{symbol}_tested(<8 x double> %x, <8 x i1> \
             %needed) nounwind willreturn readnone {{
  %bits = bitcast <8 x i1> %needed to i8
  %none = icmp eq i8 %bits, 0
  br i1 %none, label %skip, label %some
some:
  %less = sub i8 %bits, 1
  %rest = and i8 %bits, %less
  %single = icmp eq i8 %rest, 0
  br i1 %single, label %one, label %eight
one:
  %at = call i8 @llvm.cttz.i8(i8 %bits, i1 true)
  %argument = extractelement <8 x double> %x, i8 %at
  %y = call double @baryon_rt_{name}_f64(double %argument)
  %placed = insertelement <8 x double> poison, double %y, i8 %at
  ret <8 x double> %placed
eight:
  %filled = select <8 x i1> %needed, <8 x double> %x, <8 x double> <{ones}>
  %all = call <8 x double> @{symbol}(<8 x double> %filled)
  ret <8 x double> %all
skip:
  ret <8 x double> poison
}}"
        )
    }
}

/// The start of the text that names a function of eight which takes which of them need it, in
/// LLVM's words for a vector function with a mask.
const MASKED: &str = "\"vector-function-abi-variant\"=\"_ZGV_LLVM_M8v_";

/// `module`, the text of an LLVM module, for a `clang` older than version 17: the calls that some
/// iterations of a loop pass by no longer name a function of eight. Such a `clang` calls that
/// function for every element, needed or not, which takes several times as long where few are.
///
/// ```
/// let call = "%y = call double @f(double %x) \
///             \"vector-function-abi-variant\"=\"_ZGV_LLVM_M8v_f(f_of_eight)\"";
/// assert!(!llvm_backend::without_masks(call).contains("_ZGV_LLVM_M8v"));
/// ```
#[must_use]
pub fn without_masks(module: &str) -> String {
    module.replace(MASKED, "\"baryon-needs-clang-17\"=\"")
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
const EIGHT: [MathFunction; 3] = [MathFunction::Exp, MathFunction::Sin, MathFunction::Cos];

/// Whether `terminator` calls a function that has a form for eight numbers.
fn has_eight(terminator: &TerminatorKind<'_>) -> bool {
    mathematics(terminator).is_some_and(|function| EIGHT.contains(&function))
}

/// Whether a block of the loop of `blocks` other than the one at `header` leaves the loop, other
/// than to where the program cannot get.
fn leaves_early(body: &Body<'_>, blocks: &BTreeSet<usize>, header: usize) -> bool {
    let kind = |block: usize| &body.blocks[block].terminator.kind;
    blocks.iter().any(|&block| {
        block != header
            && successors(kind(block)).iter().any(|target| {
                !blocks.contains(&target.index())
                    && !matches!(kind(target.index()), TerminatorKind::Unreachable)
            })
    })
}

/// The blocks of the loop of `blocks`, which the jump from block `last` back to `header` closes,
/// that some way from `header` to `last` passes by, and those of them that call a mathematical
/// function of arguments the loop does not change. The first set is empty when no other call that
/// [`has_eight`] is in it.
///
/// Cost: a walk over the loop's blocks for each mathematical call, and for each block when one of
/// a function of eight is passed by.
fn skipped(
    body: &Body<'_>,
    predecessors: &[Vec<usize>],
    blocks: &BTreeSet<usize>,
    last: usize,
    header: usize,
) -> (BTreeSet<usize>, BTreeSet<usize>) {
    let kind = |block: usize| &body.blocks[block].terminator.kind;
    let passed_by = |passed: usize| {
        let mut seen = BTreeSet::from([passed]);
        let mut waiting = vec![last];
        while let Some(block) = waiting.pop() {
            if seen.insert(block) {
                if block == header {
                    return true;
                }
                waiting.extend(&predecessors[block]);
            }
        }
        false
    };
    let tested = blocks
        .iter()
        .copied()
        .filter(|&block| mathematics(kind(block)).is_some() && passed_by(block));
    let (unchanging, changing): (BTreeSet<usize>, BTreeSet<usize>) =
        tested.partition(|&block| Unchanging::new(body, blocks).terminator(kind(block)));
    if !changing.iter().any(|&block| has_eight(kind(block))) {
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
    /// How the call, in the block being written, of the runtime's rounded function `name` at the
    /// float type `suffix` is written so that eight iterations of its loop can share it: the
    /// symbol to call in place of the runtime's, if another, and the attribute of the call, with a
    /// space before it. Nothing where there is no function of eight numbers, or no loop to use it
    /// in.
    pub(crate) fn in_lanes(&mut self, name: &str, suffix: &str) -> (Option<String>, String) {
        if suffix != "f64" || !matches!(name, "exp" | "sin" | "cos") {
            return (None, String::new());
        }
        let sharing = self.lanes.want(self.block);
        if matches!(sharing, Sharing::No | Sharing::Once) {
            return (None, String::new());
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
        if sharing == Sharing::Always {
            let one = format!("_ZGV_LLVM_N8v_baryon_rt_{name}_f64({symbol})");
            return (None, format!(" \"vector-function-abi-variant\"=\"{one}\""));
        }
        let one = format!("baryon_{name}_f64_tested");
        self.declare(&one, &Lanes::one_tested(name));
        self.declare("llvm.cttz.i8", "declare i8 @llvm.cttz.i8(i8, i1 immarg)");
        self.declare(&format!("{symbol}_tested"), &Lanes::tested_wrapper(name));
        let attribute = format!(" {MASKED}{one}({symbol}_tested)\"");
        (Some(one), attribute)
    }
}

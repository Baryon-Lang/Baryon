//! `math.exp`, `math.sin`, `math.cos` and `math.pow` of an `f64` in a loop, computed for eight
//! iterations at once (roadmap 1.13.26 and 1.13.28).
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
    /// Every loop of a body that calls a function with a form for eight numbers; none for
    /// another.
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
}

impl Lanes {
    /// The loops of `body`, where nothing is written yet.
    ///
    /// Cost: a look at each call, and a walk over each loop's blocks where one is of a function
    /// of eight numbers.
    pub(crate) fn new(body: &Body<'_>) -> Self {
        let calls = body.blocks.iter().any(|block| {
            mathematics(&block.terminator.kind)
                .and_then(|function| function.name().strip_prefix("math."))
                .is_some_and(|name| parameters(name).is_some())
        });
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
                    blocks,
                    vectorizable,
                });
            }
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
        self.innermost(block).is_some_and(|held| held.vectorizable)
    }

    /// Whether the innermost loop around `first` is the one around `second`, or neither is in one.
    pub(crate) fn together(&self, first: BlockId, second: BlockId) -> bool {
        let header = |block| self.innermost(block).map(|held| held.header);
        header(first) == header(second)
    }

    /// Notes that the loop around `block` holds a call that eight iterations can share, and
    /// returns whether there is such a loop.
    fn want(&mut self, block: BlockId) -> bool {
        let header = self.innermost(block).map(|held| held.header);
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
    fn wrapper(name: &str, parameters: &[&str]) -> String {
        let symbol = Self::symbol(name);
        let vectors: Vec<String> = parameters
            .iter()
            .map(|parameter| format!("<8 x double> %{parameter}"))
            .collect();
        let mut text = format!(
            "define weak_odr hidden <8 x double> @{symbol}({}) nounwind willreturn readnone {{\n  \
             %results = alloca <8 x double>\n",
            vectors.join(", ")
        );
        let mut pairs = Vec::new();
        for parameter in parameters {
            for pair in 0..4 {
                let first = 2 * pair;
                let _ = writeln!(
                    text,
                    "  %{parameter}{pair} = shufflevector <8 x double> %{parameter}, <8 x double> \
                     poison, <2 x i32> <i32 {first}, i32 {}>",
                    first + 1
                );
                pairs.push(format!("<2 x double> %{parameter}{pair}"));
            }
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

/// The parameters of the runtime's function `name` of eight numbers, when there is one.
fn parameters(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "exp" | "sin" | "cos" => Some(&["x"]),
        "pow" => Some(&["x", "y"]),
        _ => None,
    }
}

/// The mathematical function `terminator` calls, if it calls one.
fn mathematics(terminator: &TerminatorKind<'_>) -> Option<MathFunction> {
    match terminator {
        TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Math(function)),
            ..
        } => Some(*function),
        _ => None,
    }
}

/// The blocks of the loop that the jump from block `from` back to block `header` closes: those
/// that reach `from` without passing `header`. `None` when the function's entry does too, so the
/// jump goes to an earlier block but closes no loop.
fn loop_blocks(predecessors: &[Vec<usize>], from: usize, header: usize) -> Option<BTreeSet<usize>> {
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
fn successors(terminator: &TerminatorKind<'_>) -> Vec<BlockId> {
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
        let Some(parameters) = parameters(name).filter(|_| suffix == "f64") else {
            return String::new();
        };
        if !self.lanes.want(self.block) {
            return String::new();
        }
        let runtime = format!("baryon_rt_{name}_f64x8");
        let pairs = vec!["<2 x double>"; 4 * parameters.len()].join(", ");
        self.declare(
            &runtime,
            &format!("declare void @{runtime}(ptr, {pairs}) nounwind willreturn"),
        );
        let symbol = Lanes::symbol(name);
        self.declare(&symbol, &Lanes::wrapper(name, parameters));
        let vectors = "v".repeat(parameters.len());
        format!(
            " \"vector-function-abi-variant\"=\
             \"_ZGV_LLVM_N8{vectors}_baryon_rt_{name}_f64({symbol})\""
        )
    }
}

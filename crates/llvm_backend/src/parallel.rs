//! `prange` loops (decision 0018): a [`ParallelFor`](mir::TerminatorKind::ParallelFor) runs
//! its outlined body once per iteration through the runtime's thread pool, and combines each
//! reduction's per-chunk results in a fixed order.
//!
//! A function `f` with one `prange` loop becomes three LLVM functions:
//!
//! - `f` itself, which packs a pointer to each shared place into a context, calls
//!   `baryon_rt_parallel_for`, then combines the partial results of each reduction;
//! - `f.body0`, the outlined body, written like any other body, which runs a chunk of iterations
//!   when it takes the chunk's end ([`mir::Body::chunk_end`]), as lowering writes them, and one
//!   otherwise;
//! - `f.chunk0`, the chunk function the runtime calls, `(context, chunk, start, end)`, which
//!   unpacks the context, gives each reduction a private copy at the operator's identity, runs
//!   the chunk's iterations in order through `f.body0`, then stores each copy as the chunk's
//!   partial result. The `parallel_chunk` module writes it, and for a body of one iteration that
//!   shares an array and has no loop in a loop, `f.loop0` beside it, which holds the calls of
//!   `f.body0`.
//!
//! The runtime's chunks depend only on the iteration count (decision 0021), and the partials
//! combine in a fixed pairwise tree that depends only on the chunk count, never on the thread
//! count, so a float reduction gives the same bits on every run and every machine (the
//! reference, "Reproducible reductions"). The partials, one per chunk and at most 1024 per
//! reduction, live on the heap and are freed once combined.
//!
//! The context and the other small places a loop needs are slots of `f`'s entry block, as every
//! local is, so a `prange` inside a serial loop uses the same ones on each pass. An `alloca`
//! anywhere else moves the stack pointer while the function runs, and with the touching of new
//! stack pages that [`FRAME`](crate::debug::FRAME) asks for, Apple's `clang` 17 moves it by the
//! size as written: 8 or 24 bytes, where the processor stops a program whose stack pointer is not
//! a multiple of 16.

use crate::Unsupported;
use crate::accumulate;
use crate::flow::has_nested_loops;
use crate::function::{Function, block_label};
use crate::literal::{float, global};
use crate::parallel_chunk::{self, Passed, chunk_function};
use crate::ty::{Number, Repr};
use mir::ReductionOperator;
use mir::{Argument, BinaryOperator, BlockId, Body, Check, LocalKind, Operand, Place, Reduction};
use types::{Float, Layout, Mode, Type};

/// The runtime functions a `prange` loop calls, as the runtime exports them (decision 0021).
const CHUNK_COUNT: &str = "declare i64 @baryon_rt_chunk_count(i64) nounwind";

/// See [`CHUNK_COUNT`].
const PARALLEL_FOR: &str = "declare void @baryon_rt_parallel_for(i64, ptr, ptr)";

/// One reduction of a loop, as the parent function writes it.
pub(crate) struct Reduced<'db> {
    /// How contributions combine.
    operator: ReductionOperator,
    /// The address of the reduced place in the parent.
    address: String,
    /// The reduced value's type.
    ty: Type<'db>,
    /// Its kind of number, a complex number's being that of its two parts.
    number: Number,
    /// The type of its parts, when it is a complex number.
    pub(crate) part: Option<Float>,
    /// Its LLVM type.
    pub(crate) llvm: String,
    /// The operator's identity for that type, which each chunk's copy starts at.
    identity: String,
    /// The value's layout, which sizes the partials' heap memory.
    layout: Layout,
}

impl Reduced<'_> {
    /// How many numbers it is: a complex number is two, its parts.
    pub(crate) fn numbers(&self) -> usize {
        if self.part.is_some() { 2 } else { 1 }
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// Each of `reductions` as the parent function writes it: the place's address and type, the
    /// number it holds, and the operator's identity.
    pub(crate) fn reductions(
        &mut self,
        reductions: &[Reduction],
    ) -> Result<Vec<Reduced<'db>>, Unsupported> {
        let mut reduced = Vec::new();
        for reduction in reductions {
            let (address, ty) = self.place(&reduction.place)?;
            let part = self.complex_part(ty);
            let (number, llvm, identity) = if let Some(part) = part {
                // `1 * z` is not always `z`, as `(1 + 0j) * inf` has a NaN part, so a product
                // has no identity for a chunk that runs nothing to give.
                if reduction.operator != ReductionOperator::Add {
                    return Err(Unsupported::new(format!(
                        "a `prange` reduction with `*=` on `{}`",
                        ty.display(self.types.db)
                    )));
                }
                let identity = Self::complex_constant(part, -0.0, -0.0);
                (Number::Float(part.bits()), self.types.value(ty)?, identity)
            } else {
                let (number, llvm) = self.scalar(ty)?;
                let identity = identity(reduction.operator, number, &llvm)?;
                (number, llvm, identity)
            };
            let layout = types::layout(self.types.db, ty, self.types.declared)
                .map_err(|_| self.types.unsupported(ty))?;
            reduced.push(Reduced {
                operator: reduction.operator,
                address,
                ty,
                number,
                part,
                llvm,
                identity,
                layout,
            });
        }
        Ok(reduced)
    }

    /// Writes a `prange` loop: the outlined body `index` run `count` times with `arguments`,
    /// reducing into `reductions` and accumulating into `accumulations`, then a jump to
    /// `target`. The chunk function goes into [`helpers`](Function::helpers).
    pub(crate) fn parallel_for(
        &mut self,
        index: u32,
        count: &Operand<'db>,
        arguments: &[Argument<'db>],
        reductions: &[Reduction],
        accumulations: &[Place],
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let outlined = self
            .body
            .outlined
            .get(index as usize)
            .ok_or_else(|| Unsupported::new("a `prange` loop whose body is missing"))?;
        let body_symbol = format!("{}.body{index}", self.name);
        let chunk_symbol = format!("{}.chunk{index}", self.name);
        let passed = self.passed(outlined, arguments.len())?;
        let reduced = self.reductions(reductions)?;
        let (iterations, _) = self.value(count)?;
        self.declare("baryon_rt_parallel_for", PARALLEL_FOR);
        let accumulated = self.start_accumulators(accumulations, &iterations)?;
        let slots = arguments.len() + reductions.len() + 2 * accumulated.len();
        let context = self.slot(&format!("[{slots} x ptr]"));
        self.store_arguments(&context, slots, arguments, &passed)?;
        let first = arguments.len() + reductions.len();
        for (index, array) in accumulated.iter().enumerate() {
            self.store_slot(&context, slots, first + 2 * index, &array.address);
            self.store_slot(&context, slots, first + 2 * index + 1, &array.accumulator);
        }
        if !accumulated.is_empty() {
            accumulate::declare_chunk_done(self);
        }
        let chunks = if reductions.is_empty() {
            None
        } else {
            self.declare("baryon_rt_chunk_count", CHUNK_COUNT);
            Some(self.emit(&format!(
                "call i64 @baryon_rt_chunk_count(i64 {iterations})"
            )))
        };
        let mut partials = Vec::new();
        let mut partial_count = None;
        if let Some(chunks) = &chunks {
            // One more than the chunks, so a loop with none still has partial 0: the identity,
            // which chunk 0 overwrites when it runs.
            let room = self.emit(&format!("add i64 {chunks}, 1"));
            for (position, reduction) in reduced.iter().enumerate() {
                let llvm = &reduction.llvm;
                let partial = self.allocate_elements(&room, reduction.layout);
                self.line(&format!(
                    "store {llvm} {}, ptr {partial}",
                    reduction.identity
                ));
                self.store_slot(&context, slots, arguments.len() + position, &partial);
                partials.push(partial);
            }
            partial_count = Some(room);
        }
        self.line(&format!(
            "call void @baryon_rt_parallel_for(i64 {iterations}, ptr {}, ptr {context})",
            global(&chunk_symbol)
        ));
        if let Some(chunks) = &chunks {
            for (reduction, partial) in reduced.iter().zip(&partials) {
                self.combine_partials(reduction, partial, chunks)?;
            }
        }
        if let Some(room) = &partial_count {
            // The combined results are stored by now, so the partials can go.
            for (reduction, partial) in reduced.iter().zip(&partials) {
                let bytes = self.emit(&format!("mul i64 {room}, {}", reduction.layout.size()));
                self.deallocate(partial, &bytes, reduction.layout);
            }
        }
        self.finish_accumulators(&accumulated);
        self.line(&format!("br label %{}", block_label(target)));
        let reductions: Vec<(String, String)> = reduced
            .into_iter()
            .map(|reduction| (reduction.llvm, reduction.identity))
            .collect();
        let headers: Vec<String> = accumulated.into_iter().map(|array| array.header).collect();
        // A `prange` inside a loop that hoisting copied is reached twice; its two chunk functions
        // are the same, and a module holds one of them (roadmap 1.9.1398).
        let signature = parallel_chunk::signature(&chunk_symbol);
        if !self.helpers.iter().any(|held| held.contains(&signature)) {
            let loop_symbol = format!("{}.loop{index}", self.name);
            let looped = (!has_nested_loops(outlined)).then_some(loop_symbol.as_str());
            let mut place = |symbol: &str| {
                let scope = self.constants.subprogram(symbol, self.span)?;
                let location = self.constants.debug_location(&scope, self.span);
                Some(parallel_chunk::Debug { scope, location })
            };
            let debug = [place(&chunk_symbol), place(&loop_symbol)];
            self.helpers.push(chunk_function(
                [&chunk_symbol, &body_symbol],
                looped,
                &passed,
                &reductions,
                &headers,
                outlined.chunk_end.is_some(),
                &debug,
            ));
        }
        Ok(())
    }

    /// How each of the `count` argument parameters of `outlined` arrives: its parameters after
    /// the iteration number and before the reductions, in the modes the outlined body's
    /// prologue gives them.
    fn passed(&self, outlined: &Body<'db>, count: usize) -> Result<Vec<Passed>, Unsupported> {
        let mut passed = Vec::new();
        for local in outlined.locals.iter().skip(2).take(count) {
            let LocalKind::Parameter { mode, .. } = &local.kind else {
                break;
            };
            if self.types.repr(local.ty)? == Repr::Empty {
                passed.push(Passed::Nothing);
                continue;
            }
            let pointee = self.types.pointee(local.ty);
            passed.push(match mode {
                Mode::InOut => Passed::Pointer(format!("noalias{pointee}")),
                Mode::Borrow | Mode::Owned if self.types.lent(local.ty, *mode) => {
                    Passed::Pointer(format!("noalias readonly{pointee}"))
                }
                Mode::Borrow | Mode::Owned => Passed::Value(self.types.value(local.ty)?),
            });
        }
        Ok(passed)
    }

    /// Stores the address of each of `arguments` in its slot of `context`, an array of `slots`
    /// pointers, in order. An argument [`Passed::Nothing`] takes no bytes and its slot is left
    /// unwritten, since the chunk function never reads it.
    fn store_arguments(
        &mut self,
        context: &str,
        slots: usize,
        arguments: &[Argument<'db>],
        passed: &[Passed],
    ) -> Result<(), Unsupported> {
        for (position, (argument, how)) in arguments.iter().zip(passed).enumerate() {
            if matches!(how, Passed::Nothing) {
                continue;
            }
            let address = self.argument_address(argument)?;
            self.store_slot(context, slots, position, &address);
        }
        Ok(())
    }

    /// The address the context holds for `argument`: the place itself, or for an `Owned`
    /// value, a copy of it on the stack.
    fn argument_address(&mut self, argument: &Argument<'db>) -> Result<String, Unsupported> {
        match argument {
            Argument::Borrow(place) | Argument::InOut(place) | Argument::Spread(place) => {
                Ok(self.place(place)?.0)
            }
            Argument::Owned(operand) => {
                let (value, ty) = self.value(operand)?;
                if !self.types.copied(ty) {
                    return Err(Unsupported::new("a `prange` body that owns a shared value"));
                }
                let llvm = self.types.value(ty)?;
                let from = self.large_address(&value, ty)?;
                let copy = self.slot(&llvm);
                self.store_from(&copy, (ty, &llvm), &value, from.as_deref())?;
                Ok(copy)
            }
        }
    }

    /// Stores `address` in slot `position` of the context, an array of `slots` pointers.
    fn store_slot(&mut self, context: &str, slots: usize, position: usize, address: &str) {
        let slot = self.emit(&format!(
            "getelementptr inbounds [{slots} x ptr], ptr {context}, i64 0, i64 {position}"
        ));
        self.line(&format!("store ptr {address}, ptr {slot}"));
    }

    /// Combines the `chunks` partial results of `reduction` at `partial` in the fixed pairwise
    /// tree, then combines the result into the reduced place.
    ///
    /// The tree (the reference, "Reproducible reductions"): for a stride of 1, 2, 4, … while it
    /// is below the chunk count, each partial `i` at a multiple of twice the stride becomes
    /// `p[i] ⊕ p[i + stride]` when `i + stride` is a chunk. Partial 0 then holds the result, from
    /// at most 11 levels for 1024 chunks, so a float sum's rounding error grows with the tree's
    /// depth rather than the chunk count. The tree depends only on the chunk count.
    fn combine_partials(
        &mut self,
        reduction: &Reduced<'db>,
        partial: &str,
        chunks: &str,
    ) -> Result<(), Unsupported> {
        let llvm = &reduction.llvm;
        let stride_slot = self.slot("i64");
        let index_slot = self.slot("i64");
        self.line(&format!("store i64 1, ptr {stride_slot}"));
        let [level, pairs, pair, combine, next_level, done] =
            std::array::from_fn(|_| self.fresh_block());
        self.line(&format!("br label %{level}"));
        self.line_label(&level);
        let stride = self.emit(&format!("load i64, ptr {stride_slot}"));
        let deeper = self.emit(&format!("icmp slt i64 {stride}, {chunks}"));
        self.line(&format!("br i1 {deeper}, label %{pairs}, label %{done}"));
        self.line_label(&pairs);
        let twice = self.emit(&format!("shl i64 {stride}, 1"));
        self.line(&format!("store i64 0, ptr {index_slot}"));
        self.line(&format!("br label %{pair}"));
        self.line_label(&pair);
        let left = self.emit(&format!("load i64, ptr {index_slot}"));
        let right = self.emit(&format!("add i64 {left}, {stride}"));
        let present = self.emit(&format!("icmp slt i64 {right}, {chunks}"));
        self.line(&format!(
            "br i1 {present}, label %{combine}, label %{next_level}"
        ));
        self.line_label(&combine);
        let left_address = self.emit(&format!(
            "getelementptr inbounds {llvm}, ptr {partial}, i64 {left}"
        ));
        let right_address = self.emit(&format!(
            "getelementptr inbounds {llvm}, ptr {partial}, i64 {right}"
        ));
        let a = self.emit(&format!("load {llvm}, ptr {left_address}"));
        let b = self.emit(&format!("load {llvm}, ptr {right_address}"));
        let combined = self.combine(reduction, &a, &b)?;
        self.line(&format!("store {llvm} {combined}, ptr {left_address}"));
        let following = self.emit(&format!("add i64 {left}, {twice}"));
        self.line(&format!("store i64 {following}, ptr {index_slot}"));
        self.line(&format!("br label %{pair}"));
        self.line_label(&next_level);
        self.line(&format!("store i64 {twice}, ptr {stride_slot}"));
        self.line(&format!("br label %{level}"));
        self.line_label(&done);
        let result = self.emit(&format!("load {llvm}, ptr {partial}"));
        self.combine_result(reduction, &result)
    }

    /// Combines the number `result`, what a whole loop gave, into the place of `reduction`.
    pub(crate) fn combine_result(
        &mut self,
        reduction: &Reduced<'db>,
        result: &str,
    ) -> Result<(), Unsupported> {
        let Reduced {
            address, ty, llvm, ..
        } = reduction;
        let ty = *ty;
        let before = self
            .load(address, ty)?
            .ok_or_else(|| self.types.unsupported(ty))?;
        let after = self.combine(reduction, &before, result)?;
        self.line(&format!("store {llvm} {after}, ptr {address}"));
        Ok(())
    }

    /// `a` combined with `b` as `reduction` combines them. An integer sum or product that
    /// overflows panics, as the same arithmetic in the loop body does; `min` and `max` follow
    /// Python, taking `b` only when it is strictly smaller or larger.
    fn combine(
        &mut self,
        reduction: &Reduced<'db>,
        a: &str,
        b: &str,
    ) -> Result<String, Unsupported> {
        if let Some(part) = reduction.part {
            return self.complex_binary(BinaryOperator::Add, part, a, b);
        }
        let (operator, number, llvm) = (reduction.operator, reduction.number, &reduction.llvm);
        let pick = |comparison: &str| format!("{comparison} {llvm} {b}, {a}");
        Ok(match (operator, number) {
            (ReductionOperator::Add, Number::Float(_)) => {
                self.emit(&format!("fadd {llvm} {a}, {b}"))
            }
            (ReductionOperator::Multiply, Number::Float(_)) => {
                self.emit(&format!("fmul {llvm} {a}, {b}"))
            }
            (ReductionOperator::Add, Number::Integer { signed, .. }) => {
                self.checked(BinaryOperator::Add, signed, llvm, a, b)
            }
            (ReductionOperator::Multiply, Number::Integer { signed, .. }) => {
                self.checked(BinaryOperator::Multiply, signed, llvm, a, b)
            }
            (ReductionOperator::Min | ReductionOperator::Max, _) => {
                let comparison = match (operator, number) {
                    (ReductionOperator::Min, Number::Float(_)) => "fcmp olt",
                    (ReductionOperator::Max, Number::Float(_)) => "fcmp ogt",
                    (ReductionOperator::Min, Number::Integer { signed: true, .. }) => "icmp slt",
                    (ReductionOperator::Min, Number::Integer { .. }) => "icmp ult",
                    (ReductionOperator::Max, Number::Integer { signed: true, .. }) => "icmp sgt",
                    (ReductionOperator::Max, Number::Integer { .. }) => "icmp ugt",
                    _ => return Err(Unsupported::new("a `prange` reduction of a `bool`")),
                };
                let smaller = self.emit(&pick(comparison));
                self.emit(&format!("select i1 {smaller}, {llvm} {b}, {llvm} {a}"))
            }
            (_, Number::Bool) => {
                return Err(Unsupported::new("a `prange` reduction of a `bool`"));
            }
        })
    }

    /// `a` plus or times `b`, integers, with a panic on overflow; wrapping instead in a release
    /// build, as the loop body's own arithmetic does there (decision 0030).
    fn checked(
        &mut self,
        operator: BinaryOperator,
        signed: bool,
        llvm: &str,
        a: &str,
        b: &str,
    ) -> String {
        let operation = if operator == BinaryOperator::Add {
            "add"
        } else {
            "mul"
        };
        if self.constants.wraps {
            return self.emit(&format!("{operation} {llvm} {a}, {b}"));
        }
        let sign = if signed { 's' } else { 'u' };
        let name = format!("llvm.{sign}{operation}.with.overflow.{llvm}");
        self.declare(
            &name,
            &format!("declare {{ {llvm}, i1 }} @{name}({llvm}, {llvm})"),
        );
        let pair = self.emit(&format!(
            "call {{ {llvm}, i1 }} @{name}({llvm} {a}, {llvm} {b})"
        ));
        let overflowed = self.emit(&format!("extractvalue {{ {llvm}, i1 }} {pair}, 1"));
        let failure = self.overflow(operator);
        let failed = self.failure_block(&failure);
        let fine = self.fresh_block();
        self.line(&format!(
            "br i1 {overflowed}, label %{failed}, label %{fine}"
        ));
        self.line_label(&fine);
        self.emit(&format!("extractvalue {{ {llvm}, i1 }} {pair}, 0"))
    }

    /// The failure an overflow of `operator` reports.
    fn overflow(&mut self, operator: BinaryOperator) -> crate::panic::Failure {
        match self.failure(&Check::NoOverflow(operator)) {
            Ok(failure) => failure,
            Err(_) => crate::panic::Failure::Message("integer overflow".to_owned()),
        }
    }
}

/// The value a chunk's private copy starts at: the operator's identity for the LLVM type `llvm`.
fn identity(
    operator: ReductionOperator,
    number: Number,
    llvm: &str,
) -> Result<String, Unsupported> {
    let single = llvm == "float";
    Ok(match (operator, number) {
        (_, Number::Bool) => return Err(Unsupported::new("a `prange` reduction of a `bool`")),
        // -0.0, not 0.0: `-0.0 + x` is `x` for every `x`, `-0.0` included, so an empty loop
        // leaves a negative zero as it was.
        (ReductionOperator::Add, Number::Float(_)) => float(-0.0, single),
        (ReductionOperator::Multiply, Number::Float(_)) => float(1.0, single),
        (ReductionOperator::Min, Number::Float(_)) => float(f64::INFINITY, single),
        (ReductionOperator::Max, Number::Float(_)) => float(f64::NEG_INFINITY, single),
        (ReductionOperator::Multiply, Number::Integer { .. }) => "1".to_owned(),
        (ReductionOperator::Min, Number::Integer { bits, signed: true }) => {
            ((1_i128 << (bits - 1)) - 1).to_string()
        }
        (ReductionOperator::Max, Number::Integer { bits, signed: true }) => {
            (-(1_i128 << (bits - 1))).to_string()
        }
        // Unsigned: the largest is all ones, which LLVM writes as -1.
        (ReductionOperator::Min, Number::Integer { .. }) => "-1".to_owned(),
        // Unsigned, the smallest is 0, the identity of a sum too.
        (ReductionOperator::Add | ReductionOperator::Max, Number::Integer { .. }) => "0".to_owned(),
    })
}

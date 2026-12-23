//! The chunk function of a `prange` loop (decision 0018): the function the runtime calls for
//! each chunk of iterations, which unpacks the loop's context, gives each reduction a private
//! copy, and calls the outlined body once per iteration. It is plain LLVM text, written apart
//! from the [`parallel`](crate::parallel) module that emits the loop itself.

use crate::accumulate;
use crate::debug::UNWIND_TABLE;
use crate::literal::global;
use std::fmt::Write as _;

/// How one argument reaches the outlined body: through its address, or loaded from it.
#[derive(Clone, Debug)]
pub(crate) enum Passed {
    /// Not at all: a value that takes no bytes, such as a function the body calls, whose type
    /// already names it (decision 0026). The outlined body has no LLVM parameter for it, as no
    /// function does, so its context slot is left unwritten and never read.
    Nothing,
    /// As a pointer: an `InOut` argument, or a borrow of a value passed by reference.
    Pointer,
    /// As a value of this LLVM type, loaded once per chunk.
    Value(String),
}

/// Where a chunk function is in the source, for the line tables: at its loop.
///
/// LLVM can put the outlined body into the chunk function. Without these it would drop the
/// body's own lines then, and a backtrace could not say where the body panicked. The runtime
/// leaves the chunk function itself out of a backtrace, since no programmer wrote it.
pub(crate) struct Debug {
    /// The chunk function's subprogram, `!N`.
    pub(crate) scope: String,
    /// The location of its call of the body.
    pub(crate) location: String,
}

/// The first line of the chunk function `symbol`, up to its debug information.
pub(crate) fn signature(symbol: &str) -> String {
    format!(
        "define internal void {}(ptr %context, i64 %chunk, i64 %first, i64 %last)",
        global(symbol)
    )
}

/// The chunk function `symbol` the runtime calls with `(context, chunk, first, last)`: it
/// loads each argument from the context as `passed` says, starts each reduction's private copy
/// at its identity, calls `body` for iterations `first..last` in order, and stores each copy
/// in the chunk's place among the reduction's partials. `reductions` holds each reduced
/// value's LLVM type and identity, and `accumulated` each accumulated array's header type: the
/// body gets a view of each array, and the runtime hears when the chunk is done. `debug` is there
/// when the module has debug information.
pub(crate) fn chunk_function(
    symbol: &str,
    body: &str,
    passed: &[Passed],
    reductions: &[(String, String)],
    accumulated: &[String],
    debug: Option<&Debug>,
) -> String {
    let slots = passed.len() + reductions.len() + 2 * accumulated.len();
    let mut entry = String::new();
    let mut arguments = vec!["i64 %iteration".to_owned()];
    let slot = |entry: &mut String, position: usize| {
        let _ = writeln!(
            entry,
            "  %s{position} = getelementptr inbounds [{slots} x ptr], ptr %context, i64 0, \
             i64 {position}\n  %p{position} = load ptr, ptr %s{position}"
        );
    };
    for (position, how) in passed.iter().enumerate() {
        if matches!(how, Passed::Nothing) {
            continue;
        }
        slot(&mut entry, position);
        match how {
            Passed::Nothing => {}
            Passed::Pointer => arguments.push(format!("ptr %p{position}")),
            Passed::Value(llvm) => {
                let _ = writeln!(entry, "  %v{position} = load {llvm}, ptr %p{position}");
                arguments.push(format!("{llvm} %v{position}"));
            }
        }
    }
    let mut finish = String::new();
    for (index, (llvm, identity)) in reductions.iter().enumerate() {
        let position = passed.len() + index;
        slot(&mut entry, position);
        let _ = writeln!(
            entry,
            "  %r{index} = alloca {llvm}\n  store {llvm} {identity}, ptr %r{index}"
        );
        arguments.push(format!("ptr %r{index}"));
        let _ = writeln!(
            finish,
            "  %f{index} = load {llvm}, ptr %r{index}\n  \
             %e{index} = getelementptr inbounds {llvm}, ptr %p{position}, i64 %chunk\n  \
             store {llvm} %f{index}, ptr %e{index}"
        );
    }
    let [views, viewed, done] =
        accumulate::chunk_views(accumulated, passed.len() + reductions.len(), slots);
    entry.push_str(&views);
    if !viewed.is_empty() {
        arguments.push(viewed);
    }
    finish.push_str(&done);
    let [defined, called] = debug.map_or_else(Default::default, |debug| {
        [
            format!(" {UNWIND_TABLE} !dbg {}", debug.scope),
            format!(", !dbg {}", debug.location),
        ]
    });
    format!(
        "{}{defined} {{\n\
         entry:\n{entry}  br label %test\n\
         test:\n  %iteration = phi i64 [ %first, %entry ], [ %next, %step ]\n  \
         %more = icmp slt i64 %iteration, %last\n  br i1 %more, label %step, label %done\n\
         step:\n  call void {}({}){called}\n  %next = add i64 %iteration, 1\n  br label %test\n\
         done:\n{finish}  ret void\n}}\n",
        signature(symbol),
        global(body),
        arguments.join(", ")
    )
}

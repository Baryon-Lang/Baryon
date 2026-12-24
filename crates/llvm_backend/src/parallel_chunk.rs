//! The chunk function of a `prange` loop (decision 0018): the function the runtime calls for
//! each chunk of iterations, which unpacks the loop's context, gives each reduction a private
//! copy, and runs the chunk through the outlined body. It is plain LLVM text, written apart from
//! the [`parallel`](crate::parallel) module that emits the loop itself.
//!
//! A body that runs a whole chunk (roadmap 2.20) is called once. One that runs an iteration is
//! called in a loop, and when an argument is a pointer the calls stand in a function of their own,
//! `f.loop0`, whose pointers are `noalias` as the outlined body's are. Either way a write to an
//! element cannot change where the shared arrays lie, for all the iterations of the chunk and not
//! for one alone, so LLVM reads each array's address and length once. Pointers loaded from the
//! context carry no such promise: LLVM read them again for each element, and a loop of one load and
//! one store took up to twice as long as the same loop with `range` (roadmap 1.13.32). A body of
//! one iteration that has a loop in a loop is called from the chunk function itself: it reads the
//! addresses once for thousands of elements anyway, and when LLVM kept the addresses of a
//! stencil's rows for the whole chunk too, it ran out of registers and read three of them from the
//! stack for each element (roadmap 2.35).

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
    /// As a pointer with these LLVM attributes: an `InOut` argument, or a borrow of a value passed
    /// by reference. They hold for all of a chunk's iterations as they do for one: iterations may
    /// not write what another reads or writes, which the check of `prange` loops refuses.
    Pointer(String),
    /// As a value of this LLVM type, loaded once per chunk.
    Value(String),
}

/// Where a function of this module is in the source, for the line tables: at its loop.
///
/// LLVM can put the outlined body into the function that calls it. Without these it would drop
/// the body's own lines then, and a backtrace could not say where the body panicked. The runtime
/// leaves the functions of this module out of a backtrace, since no programmer wrote them.
pub(crate) struct Debug {
    /// The function's subprogram, `!N`.
    pub(crate) scope: String,
    /// The location of the call it makes.
    pub(crate) location: String,
}

/// The first line of the chunk function `symbol`, up to its debug information.
pub(crate) fn signature(symbol: &str) -> String {
    format!(
        "define internal void {}(ptr %context, i64 %chunk, i64 %first, i64 %last)",
        global(symbol)
    )
}

/// The chunk function `symbol`, which the runtime calls with `(context, chunk, first, last)`: it
/// loads each argument from the context as `passed` says, starts each reduction's private copy at
/// its identity, runs iterations `first..last` in order through `body`, and stores each copy in the
/// chunk's place among the reduction's partials. `reductions` holds each reduced value's LLVM type
/// and identity, and `accumulated` each accumulated array's header type: the body gets a view of
/// each array, and the runtime hears when the chunk is done. A `chunked` body runs
/// those iterations in one call ([`mir::Body::chunk_end`]). Any other is called once for each, and
/// for a loop that shares an array the calls stand in the function `looped`, whose text comes
/// first, when there is one.
///
/// `debug` says where the two are in the source, when the module has debug information.
pub(crate) fn chunk_function(
    [symbol, body]: [&str; 2],
    looped: Option<&str>,
    passed: &[Passed],
    reductions: &[(String, String)],
    accumulated: &[String],
    chunked: bool,
    debug: &[Option<Debug>; 2],
) -> String {
    let slots = passed.len() + reductions.len() + 2 * accumulated.len();
    let mut entry = String::new();
    let mut arguments = Vec::new();
    let mut parameters = Vec::new();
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
            Passed::Pointer(attributes) => {
                arguments.push(format!("ptr %p{position}"));
                parameters.push(format!("ptr {attributes} %p{position}"));
            }
            Passed::Value(llvm) => {
                let _ = writeln!(entry, "  %v{position} = load {llvm}, ptr %p{position}");
                arguments.push(format!("{llvm} %v{position}"));
                parameters.push(format!("{llvm} %v{position}"));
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
        parameters.push(format!("ptr noalias %r{index}"));
        let _ = writeln!(
            finish,
            "  %f{index} = load {llvm}, ptr %r{index}\n  \
             %e{index} = getelementptr inbounds {llvm}, ptr %p{position}, i64 %chunk\n  \
             store {llvm} %f{index}, ptr %e{index}"
        );
    }
    let (views, viewed, done) =
        accumulate::chunk_views(accumulated, passed.len() + reductions.len(), slots);
    entry.push_str(&views);
    for view in viewed {
        arguments.push(format!("ptr {view}"));
        parameters.push(format!("ptr noalias {view}"));
    }
    finish.push_str(&done);
    let [[defined, called], [loop_defined, loop_called]] = debug.each_ref().map(|debug| {
        debug.as_ref().map_or_else(Default::default, |debug| {
            [
                format!(" {UNWIND_TABLE} !dbg {}", debug.scope),
                format!(", !dbg {}", debug.location),
            ]
        })
    });
    let shared = passed.iter().any(|how| matches!(how, Passed::Pointer(_)));
    let shared = shared || !accumulated.is_empty();
    let looped = looped.filter(|_| shared && !chunked);
    let body_called = looped.map_or(&called, |_| &loop_called);
    let handed = arguments.iter().map(|argument| format!(", {argument}"));
    let handed: String = handed.collect();
    let body = global(body);
    let calls = if chunked {
        format!("  call void {body}(i64 %first{handed}, i64 %last){called}\n")
    } else {
        format!(
            "  br label %test\n\
             test:\n  %iteration = phi i64 [ %first, %entry ], [ %next, %step ]\n  \
             %more = icmp slt i64 %iteration, %last\n  br i1 %more, label %step, label %done\n\
             step:\n  call void {body}(i64 %iteration{handed}){body_called}\n  \
             %next = add i64 %iteration, 1\n  br label %test\n\
             done:\n"
        )
    };
    if let Some(looped) = looped {
        return format!(
            "define internal void {looped}(i64 %first, i64 %last, {}){loop_defined} {{\n\
             entry:\n{calls}  ret void\n}}\n\n\
             {}{defined} {{\n\
             entry:\n{entry}  call void {looped}(i64 %first, i64 %last{handed}){called}\n\
             {finish}  ret void\n}}\n",
            parameters.join(", "),
            signature(symbol),
            looped = global(looped),
        );
    }
    format!(
        "{}{defined} {{\nentry:\n{entry}{calls}{finish}  ret void\n}}\n",
        signature(symbol),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The calls of a loop that shares arrays stand in a function whose pointers alias nothing for
    /// the whole chunk, and a value is passed on as it was loaded.
    #[test]
    fn a_shared_array_aliases_nothing_for_the_whole_chunk() {
        let passed = [
            Passed::Pointer("noalias align 8 dereferenceable(24)".to_owned()),
            Passed::Nothing,
            Passed::Value("double".to_owned()),
        ];
        let text = chunk_function(
            ["f.chunk0", "f.body0"],
            Some("f.loop0"),
            &passed,
            &[],
            &[],
            false,
            &[None, None],
        );
        assert_eq!(
            text,
            "define internal void @f.loop0(i64 %first, i64 %last, \
             ptr noalias align 8 dereferenceable(24) %p0, double %v2) {
entry:
  br label %test
test:
  %iteration = phi i64 [ %first, %entry ], [ %next, %step ]
  %more = icmp slt i64 %iteration, %last
  br i1 %more, label %step, label %done
step:
  call void @f.body0(i64 %iteration, ptr %p0, double %v2)
  %next = add i64 %iteration, 1
  br label %test
done:
  ret void
}

define internal void @f.chunk0(ptr %context, i64 %chunk, i64 %first, i64 %last) {
entry:
  %s0 = getelementptr inbounds [3 x ptr], ptr %context, i64 0, i64 0
  %p0 = load ptr, ptr %s0
  %s2 = getelementptr inbounds [3 x ptr], ptr %context, i64 0, i64 2
  %p2 = load ptr, ptr %s2
  %v2 = load double, ptr %p2
  call void @f.loop0(i64 %first, i64 %last, ptr %p0, double %v2)
  ret void
}
"
        );
    }
    /// Without a function for the calls they stand in the chunk function, shared array or not.
    #[test]
    fn the_calls_of_a_body_with_nested_loops_stand_in_the_chunk_function() {
        let passed = [Passed::Pointer("noalias".to_owned())];
        let names = ["f.chunk0", "f.body0"];
        let text = chunk_function(names, None, &passed, &[], &[], false, &[None, None]);
        assert_eq!(text.matches("define").count(), 1, "{text}");
        assert!(
            text.contains("  call void @f.body0(i64 %iteration, ptr %p0)\n"),
            "{text}"
        );
    }
}

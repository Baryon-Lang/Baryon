//! Backtraces: the chain of calls that led to a panic, as the source functions and lines a
//! programmer wrote.
//!
//! The backend writes DWARF line tables (roadmap 1.10.9) and the driver links with them, so the
//! standard library's backtrace can name each frame of compiled code and its `.byn` line, inlined
//! calls included. The capture also holds frames that are not the program's: the runtime's own
//! functions, the C `main` and the C library. Only the frames whose location is a `.byn` file are
//! the programmer's, so the report keeps those, most recent call last as Python's traceback
//! lists them (decision 0004):
//!
//! ```text
//! backtrace, most recent call last:
//!   main.main at /home/ada/heat/main.byn:11:11
//!   main.pick at /home/ada/heat/main.byn:2:19
//! ```
//!
//! In a release build LLVM can join two calls of one function into one, and the joined call has a
//! line only when both were on the same one. The backend forbids it for the calls that panic, so
//! the innermost frame always has its line; a caller whose line is lost this way keeps its place
//! in the list, as `main.main at an unknown line`.
//!
//! Recursion repeats itself, so a call that calls itself is listed three times with a line on how
//! many more there were, as Python does, and a list still longer than 20 entries loses its
//! middle. A program out of stack has some hundred thousand calls open.
//!
//! A program built without debug information has no `.byn` frames, and its report has no
//! backtrace. Capturing and resolving one reads the program's debug information from disk, which
//! takes milliseconds; it happens once, as the program ends.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// One frame of compiled code: the function and where in the source it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Frame<'text> {
    /// The function's symbol, such as `main.pick`.
    pub(crate) function: &'text str,
    /// The file, line and column, such as `/home/ada/heat/main.byn:2:19`, with no column when
    /// calls from several columns of the line were joined, or [`UNKNOWN`].
    pub(crate) location: &'text str,
}

/// The calls that led to a panic.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Calls {
    /// The lines a panic report ends with, or nothing when no frame is the program's.
    pub(crate) text: String,
    /// The function with the most calls open, the one that calls itself when they went too deep.
    pub(crate) most_open: Option<String>,
}

/// How often a call that repeats is listed before the rest are counted: three times, as Python
/// does.
const REPEATS: usize = 3;

/// How many entries the list has at each end when its middle is left out.
const ENDS: usize = 10;

/// The location of a frame whose line LLVM dropped when it joined calls from several lines.
const UNKNOWN: &str = "an unknown line";

/// The calls open on the calling thread.
///
/// Cost: some milliseconds to read the debug information, and about a second for the hundred
/// thousand calls that fill a stack.
pub(crate) fn capture() -> Calls {
    let captured = std::backtrace::Backtrace::force_capture().to_string();
    let frames = frames(&captured);
    Calls {
        text: render(&frames, 0),
        most_open: most_open(&frames),
    }
}

/// The function with the most of `frames`, or `None` when there are none.
fn most_open(frames: &[Frame<'_>]) -> Option<String> {
    let mut calls: BTreeMap<&str, usize> = BTreeMap::new();
    for frame in frames {
        *calls.entry(frame.function).or_default() += 1;
    }
    let most = calls.into_iter().max_by_key(|&(_, count)| count)?;
    Some(most.0.to_owned())
}

/// The report's lines for `frames`, innermost first, or nothing when none of them has a location.
/// `left_out` calls are missing between the innermost frame and the others, as in the trail of an
/// error that left more calls than are kept (the `trail` module).
pub(crate) fn render(frames: &[Frame<'_>], left_out: usize) -> String {
    if frames.iter().all(|frame| frame.location == UNKNOWN) {
        return String::new();
    }
    let outermost_first: Vec<&Frame<'_>> = frames.iter().rev().collect();
    let runs: Vec<&[&Frame<'_>]> = outermost_first.chunk_by(|one, next| one == next).collect();
    let mut text = String::from("backtrace, most recent call last:\n");
    if left_out > 0 {
        let (innermost, outer) = runs
            .split_last()
            .map_or((&[][..], &[][..]), |(last, outer)| {
                (std::slice::from_ref(last), outer)
            });
        let (listed, rest) = outer.split_at(outer.len().min(ENDS));
        list(&mut text, listed);
        let left_out = left_out + rest.iter().map(|run| run.len()).sum::<usize>();
        let calls = if left_out == 1 { "call" } else { "calls" };
        let _ = writeln!(text, "  [{left_out} {calls} left out]");
        list(&mut text, innermost);
        return text;
    }
    if let Some(middle) = runs
        .len()
        .checked_sub(2 * ENDS)
        .filter(|&middle| middle > 0)
    {
        list(&mut text, &runs[..ENDS]);
        let left_out: usize = runs[ENDS..ENDS + middle].iter().map(|run| run.len()).sum();
        let _ = writeln!(text, "  [{left_out} calls left out]");
        list(&mut text, &runs[ENDS + middle..]);
    } else {
        list(&mut text, &runs);
    }
    text
}

/// Adds a line to `text` for each call of `runs`, each the calls in a row that are the same one,
/// of which [`REPEATS`] are listed and the rest counted.
fn list(text: &mut String, runs: &[&[&Frame<'_>]]) {
    for run in runs {
        for frame in run.iter().take(REPEATS) {
            let _ = writeln!(text, "  {} at {}", frame.function, frame.location);
        }
        if let Some(more) = run.len().checked_sub(REPEATS).filter(|&more| more > 0) {
            let times = if more == 1 { "time" } else { "times" };
            let _ = writeln!(text, "  [previous line repeated {more} more {times}]");
        }
    }
}

/// Each frame of `backtrace`, the standard library's text of a captured backtrace, that is the
/// program's, in order: its location is in a `.byn` file, or it has none and its function is named
/// as the backend names one. The functions that run a chunk of a `prange` loop are left out: the
/// compiler made them, and the loop's body follows.
///
/// That text gives each frame's function on one line, `  2: main.pick`, and its location on the
/// next, `             at /home/ada/heat/main.byn:2:19`. A function inlined into another is a
/// line of its own, with or without a number, so every function line is read the same way.
fn frames(backtrace: &str) -> Vec<Frame<'_>> {
    let mut frames = Vec::new();
    let mut called = "";
    let mut lines = backtrace.lines().map(str::trim).peekable();
    while let Some(line) = lines.next() {
        let function = match line.split_once(": ") {
            Some((number, name)) if number.bytes().all(|byte| byte.is_ascii_digit()) => name,
            _ => line,
        };
        let location = match lines.next_if(|next| next.starts_with("at ")) {
            Some(location) => source(location.trim_start_matches("at ")),
            None => is_compiled(function).then_some(UNKNOWN),
        };
        if let Some(location) = location
            && !runs_chunk(function, called)
        {
            frames.push(Frame { function, location });
        }
        called = function;
    }
    frames
}

/// `location`, written `file:line:column` or `file:line`, when it is in a `.byn` file, without a
/// column of 0, which stands for none.
fn source(location: &str) -> Option<&str> {
    let location = location.strip_suffix(":0").unwrap_or(location);
    let file = location.trim_end_matches(|part: char| part == ':' || part.is_ascii_digit());
    let is_source = file.len() < location.len()
        && std::path::Path::new(file)
            .extension()
            .is_some_and(|extension| extension == "byn");
    is_source.then_some(location)
}

/// Whether `function` is named as the backend names a function of the program, its module, a dot
/// and its name: `main.pick`. Rust's names have `::` and C's have no dot.
fn is_compiled(function: &str) -> bool {
    function.contains('.') && !function.contains("::")
}

/// Whether `function` is one the compiler made to run a chunk of a `prange` loop, where `called` is
/// the function it called: `main.fill.chunk0`, or the `main.fill.loop0` that it may leave the
/// iterations to, both above the body, `main.fill.body0`. A function of the program that is named
/// `chunk0` calls no such body.
fn runs_chunk(function: &str, called: &str) -> bool {
    let above = |maker: &str, made: &[&str]| {
        function
            .rsplit_once(maker)
            .zip(called.rsplit_once('.'))
            .is_some_and(|((owner, number), (of, name))| {
                owner == of
                    && made
                        .iter()
                        .any(|kind| name.strip_prefix(kind) == Some(number))
            })
    };
    above(".loop", &["body"]) || above(".chunk", &["body", "loop"])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The standard library's text for a panic in `main.pick`, which `main.total` called and
    /// which was inlined into `main.main`.
    const CAPTURED: &str = "   0: runtime::panic::panic
             at ./crates/runtime/src/panic.rs:138:36
   1: baryon_rt_panic_index
             at ./crates/runtime/src/abi.rs:238:5
   2: main.pick
             at /home/ada/heat/main.byn:2:19
      main.total
             at /home/ada/heat/main.byn:7:12
   3: main.main
             at /home/ada/heat/main.byn:11:11
   4: main
   5: __libc_start_main
";

    /// The report's lines for `backtrace`, the standard library's text.
    fn render(backtrace: &str) -> String {
        super::render(&frames(backtrace), 0)
    }

    /// Frames of the functions `names`, innermost first, all on one line.
    fn calls<'text>(names: impl IntoIterator<Item = &'text str>) -> Vec<Frame<'text>> {
        let location = "main.byn:3:9";
        (names.into_iter())
            .map(|function| Frame { function, location })
            .collect()
    }

    #[test]
    fn a_call_that_repeats_is_listed_three_times() {
        let line = "  main.down at main.byn:3:9\n";
        let list = |count| super::render(&calls(std::iter::repeat_n("main.down", count)), 0);
        let first = "backtrace, most recent call last:\n";
        assert_eq!(list(3), format!("{first}{}", line.repeat(3)));
        let more = "  [previous line repeated 1 more time]\n";
        assert_eq!(list(4), format!("{first}{}{more}", line.repeat(3)));
        let more = "  [previous line repeated 97 more times]\n";
        assert_eq!(list(100), format!("{first}{}{more}", line.repeat(3)));
    }

    #[test]
    fn a_long_list_loses_its_middle() {
        let two = ["main.even", "main.odd"].into_iter().cycle();
        let frames = calls(two.clone().take(1_000));
        let text = super::render(&frames, 0);
        assert_eq!(text.lines().count(), 1 + 10 + 1 + 10);
        assert_eq!(text.lines().nth(11), Some("  [980 calls left out]"));
        assert_eq!(super::render(&calls(two.take(20)), 0).lines().count(), 21);
        assert_eq!(
            most_open(&calls(["a.f", "a.g", "a.f"])).as_deref(),
            Some("a.f")
        );
        assert_eq!(most_open(&[]), None);
    }

    #[test]
    fn keeps_the_frames_of_baryon_source_most_recent_last() {
        assert_eq!(
            render(CAPTURED),
            "backtrace, most recent call last:\n  \
             main.main at /home/ada/heat/main.byn:11:11\n  \
             main.total at /home/ada/heat/main.byn:7:12\n  \
             main.pick at /home/ada/heat/main.byn:2:19\n"
        );
    }

    #[test]
    fn a_program_without_debug_information_has_no_backtrace() {
        let stripped = "   0: runtime::panic::panic\n   1: main.pick\n   2: main\n";
        assert_eq!(render(stripped), "");
    }

    #[test]
    fn a_location_needs_a_line_of_a_source_file() {
        assert_eq!(source("main.byn:2:19"), Some("main.byn:2:19"));
        assert_eq!(
            source("C:/heat/main.byn:2:19"),
            Some("C:/heat/main.byn:2:19")
        );
        assert_eq!(source("main.byn:20"), Some("main.byn:20"));
        assert_eq!(source("main.byn:20:0"), Some("main.byn:20"));
        assert_eq!(source("main.byn"), None);
        assert_eq!(source("./crates/runtime/src/panic.rs:138:36"), None);
    }

    /// LLVM joined the two calls of `main.total` in `main.main`, which were on different lines.
    #[test]
    fn a_caller_without_a_line_keeps_its_place() {
        let text = "   0: core::ops::function::FnOnce::call_once{{vtable.shim}}
   1: main.total
             at /heat/main.byn:7:12
   2: main.main
   3: main
   4: __libc_start_main
";
        assert_eq!(
            render(text),
            "backtrace, most recent call last:\n  \
             main.main at an unknown line\n  \
             main.total at /heat/main.byn:7:12\n"
        );
    }

    /// The functions that run a chunk of a `prange` loop are not the programmer's, but one named as
    /// they are is.
    #[test]
    fn the_chunk_of_a_parallel_loop_is_left_out() {
        let text = "   0: main.many.body0
             at /heat/main.byn:4:27
   1: main.many.loop0
             at /heat/main.byn:3:14
   2: main.many.chunk0
             at /heat/main.byn:3:14
   3: main.few.body12
             at /heat/main.byn:9:5
   4: main.few.chunk12
             at /heat/main.byn:8:5
   5: main.chunk0
             at /heat/main.byn:12:5
   6: main.loop1
             at /heat/main.byn:14:5
";
        assert_eq!(
            render(text),
            "backtrace, most recent call last:\n  main.loop1 at /heat/main.byn:14:5\n  \
             main.chunk0 at /heat/main.byn:12:5\n  main.few.body12 at /heat/main.byn:9:5\n  \
             main.many.body0 at /heat/main.byn:4:27\n"
        );
    }

    #[test]
    fn a_frame_without_a_location_is_not_given_the_next_one() {
        let text = "   0: baryon_rt_panic\n   1: main\n             at /heat/main.byn:3:1\n";
        assert_eq!(
            frames(text),
            [Frame {
                function: "main",
                location: "/heat/main.byn:3:1"
            }]
        );
    }
}

//! Warnings inside `prange` loops (decision 0082, rule 6, roadmap 1.7.24): the chunks start with
//! the loop thread's filters, and their warnings are shown, recorded or turned into a panic in
//! iteration order once the loop ends, so the output is the same on any number of cores. The
//! expected lines are what Python 3.13 prints for the same program with `range` for `prange`, a
//! list for the array and `caught` for `caught.records()`, a raise where Baryon panics.

use super::{baryon_build, package, panic_report, program_command, stderr};
use std::process::Command;

/// Shown warnings come in iteration order and "default" shows a line once; an ignore filter
/// set before a loop reaches its chunks; a `catch_warnings` block inside the body records the
/// body's own warnings, and one around the loop records the loop's; the "error" action panics
/// on the first warning in iteration order.
#[test]
fn loop_warnings_come_in_iteration_order() {
    let directory = package("warnings-loops", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable)
        .env_remove("BARYON_WARNINGS")
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(101));
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "12\n\
         6 step 7\n\
         6 step 257\n\
         6 step 507\n\
         6 step 757\n\
         8 same text\n\
         8 same text\n"
    );
    assert_eq!(
        panic_report(&run),
        "main.byn:6: RuntimeWarning: step 7\n\
         main.byn:6: RuntimeWarning: step 257\n\
         main.byn:6: RuntimeWarning: step 507\n\
         main.byn:6: RuntimeWarning: step 757\n\
         main.byn:8: UserWarning: same text\n\
         main.byn:8: UserWarning: same text\n\
         panic: RuntimeWarning: step 7 (a warning the \"error\" filter turned into an error)\n  \
         --> main.byn:6:9\n"
    );
}

/// A block that records around a loop is read in the body as it was when the loop began, also
/// while a block of the body records and once a chunk's own block has gone, and has the loop's
/// warnings after it (issue #2284). A plain loop would add each warning at once, an order that
/// threads do not have.
#[test]
fn a_block_around_a_loop_is_read_as_the_loop_began() {
    let program = r#"import warnings


def main():
    with warnings.catch_warnings(record=True) as outer:
        warnings.simplefilter("always")
        warnings.warn("before", UserWarning)
        warnings.warn("loop", RuntimeWarning)
        lengths = Array.zeros((400, 5), i64)
        for i in prange(400):
            lengths[i, 0] = len(outer.records())
            with warnings.catch_warnings(record=True) as inner:
                warnings.warn("inside", FutureWarning)
                warnings.warn("inside", FutureWarning)
                warnings.warn("inside", FutureWarning)
                lengths[i, 1] = len(inner.records())
                for w in outer:
                    lengths[i, 2] += w.lineno
                    if w.message == "inside":
                        lengths[i, 2] += 1000
            lengths[i, 3] = len(inner.records())
            if i % 100 == 0:
                warnings.warn(f"step {i}")
            lengths[i, 4] = len(outer.records())
        print(lengths.min(axis=0), lengths.max(axis=0))
        print([w.message.copy() for w in outer.records()])
"#;
    let directory = package("warnings-loops-read", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = program_command(&executable).output().unwrap();
    assert_eq!(stderr(&run), "");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "[ 2  3 15  3  2] [ 2  3 15  3  2]\n\
         ['before', 'loop', 'step 0', 'step 100', 'step 200', 'step 300']\n"
    );
}

/// A loop in a function that a one-step loop calls runs on every core: its warnings follow the
/// filters of the loop around it, come in iteration order, once where Python shows them once,
/// and go to a block of that loop's body that records.
#[test]
fn a_loop_called_from_a_one_step_loop_keeps_its_filters() {
    let program = r#"import warnings


def steps():
    for j in prange(400):
        warnings.warn("hidden", FutureWarning)
        warnings.warn("same")
        if j % 100 == 7:
            warnings.warn(f"step {j}", RuntimeWarning)


def main():
    warnings.simplefilter("ignore", FutureWarning)
    with warnings.catch_warnings(record=True) as outer:
        warnings.warn("before")
        for i in prange(1):
            steps()
            with warnings.catch_warnings(record=True) as inner:
                steps()
                print(len(outer.records()), len(inner.records()))
        print(len(outer.records()))
    for i in prange(1):
        steps()
"#;
    let directory = package("warnings-loops-nested", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = program_command(&executable).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "1 5\n6\n");
    assert_eq!(
        stderr(&run),
        "main.byn:7: UserWarning: same\n\
         main.byn:9: RuntimeWarning: step 7\n\
         main.byn:9: RuntimeWarning: step 107\n\
         main.byn:9: RuntimeWarning: step 207\n\
         main.byn:9: RuntimeWarning: step 307\n"
    );
}

/// A filter that the inner loop's body sets to `"error"` stops the program there too, though an
/// equal warning was held with another action before it (issue #2350).
#[test]
fn a_loop_called_from_a_one_step_loop_keeps_its_errors() {
    let program = r#"import warnings


def check(values: list[int]) -> None:
    for i in prange(len(values)):
        if values[i] < 0:
            warnings.simplefilter("error")
        warnings.warn("checked")


def main() -> None:
    for i in prange(1):
        check([3, -1])
    print("done")
"#;
    let directory = package("warnings-loops-nested-error", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = program_command(&executable).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "");
    assert!(
        stderr(&run).starts_with(
            "main.byn:8: UserWarning: checked\n\
             panic: UserWarning: checked (a warning the \"error\" filter turned into an error)\n"
        ),
        "{}",
        stderr(&run)
    );
}

/// A `warn` written in a `simd` body is refused: the body counts with a reduction instead.
#[test]
fn a_vector_loop_cannot_warn() {
    let program = "import warnings\n\n\ndef main():\n    total = 0.0\n    for i in simd(range(100)):\n        if i == 3:\n            warnings.warn(\"in simd\", RuntimeWarning)\n        total += 1.0\n    print(total)\n";
    let directory = package("warnings-vector", &[("main.byn", program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains(
            "error: `warnings.warn` cannot run inside a `simd` loop\n --> main.byn:8:13\n"
        ),
        "{}",
        stderr(&output)
    );
}

/// The program of `loop_warnings_come_in_iteration_order`.
const PROGRAM: &str = r#"import warnings


def check(i: int):
    if i % 250 == 7:
        warnings.warn(f"step {i}", RuntimeWarning)
    if i == 900 or i == 901:
        warnings.warn("same text")


def quiet(i: int) -> int:
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        check(i)
        check(i)
    return len(caught.records())


def main():
    for i in prange(1000):
        check(i)
    warnings.simplefilter("ignore", RuntimeWarning)
    for i in prange(1000):
        check(i)
    counts = Array.zeros(1000, i64)
    for i in prange(1000):
        counts[i] = quiet(i)
    print(counts.sum())
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        for i in prange(1000):
            check(i)
    for w in caught:
        print(w.lineno, w.message)
    warnings.simplefilter("error")
    for i in prange(1000):
        check(i)
"#;

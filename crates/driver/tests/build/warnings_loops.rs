//! Warnings inside `prange` loops (decision 0082, rule 6, roadmap 1.7.24): the chunks start with
//! the loop thread's filters, and their warnings are shown, recorded or turned into a panic in
//! iteration order once the loop ends, so the output is the same on any number of cores. The
//! expected lines are what Python 3.13 prints for the same program with `range` for `prange`, a
//! list for the array and `caught` for `caught.records()`, a raise where Baryon panics.

use super::{baryon_build, package, panic_report, stderr};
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

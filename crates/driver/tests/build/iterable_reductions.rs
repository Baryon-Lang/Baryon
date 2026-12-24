//! `min`, `max`, `sum`, `any`, `all`, `list`, `sorted` and `dict` of what only a loop reads, and
//! `zip` with `strict=True`, built and run (roadmap 1.7.123).

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// The views of a `dict`, `range`, `zip`, `enumerate`, `reversed`, a `dict`, a `str` and classes
/// that a loop walks, each reduced or made into a list or a `dict`.
///
/// Python prints the same lines but for two: `longest` and `copied` there share their lists with
/// `lists`, and here each holds copies.
#[test]
fn what_a_loop_reads_is_reduced_and_listed() {
    prints(
        "iterables-reduced",
        include_str!("../fixtures/iterables/reduced.byn"),
        include_str!("../fixtures/iterables/reduced.txt"),
    )
    .unwrap();
}

/// `zip(..., strict=True)` over sequences of two lengths panics before the first pass, where
/// Python raises `ValueError` after the last whole one.
#[test]
fn a_strict_zip_of_two_lengths_panics() -> io::Result<()> {
    let program = "\
def main():
    for a, b in zip([1, 2], [2], strict=True):
        print(a, b)
";
    let directory = package("strict-zip", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(!ran.status.success());
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "");
    assert_eq!(
        panic_report(&ran),
        "panic: the arguments of `zip` with `strict=True` have different lengths\n  \
         --> main.byn:2:17\n"
    );
    Ok(())
}

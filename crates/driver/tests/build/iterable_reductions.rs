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

/// `sum`, `any` and `all` take a tuple of one type, a set and a `dict`, whose keys count, with what
/// Python 3.13 prints (roadmap 1.7.149).
#[test]
fn tuples_sets_and_dicts_are_summed_and_tested() -> io::Result<()> {
    let program = "\
def total(point: tuple[f64, f64, f64]) -> f64:
    return sum(point)


def main():
    print(sum((1, 2, 3)), sum((0.1, 0.2, 0.3)), sum((0.1,), 1), total((1.5, 2.0, 3.0)))
    numbers = {5, 7, 9}
    print(sum(numbers), sum(numbers, 0.5), sum({4: \"a\", 6: \"b\"}), len(numbers))
    print(sum((True, False, True)), sum((1 + 2j, 3 - 1j)), [sum(p) for p in [(1, 2), (3, 4)]])
    print(any((False, True)), all((False, True)), any({False}), all({True: 0, False: 1}))
    empty: set[int] = set()
    print(sum(empty), sum((1e100, 1.0, -1e100)), sum((0.1, 0.2), 0.3))
";
    let expected = "\
6 0.6 1.1 6.5
21 21.5 10 3
2 (4+1j) [3, 7]
True False False False
0 1.0 0.6
";
    prints("iterables-tuples", program, expected)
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

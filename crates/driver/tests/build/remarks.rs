//! `baryon build --release --remarks` (roadmap 3.7): what it says of a program's loops, word for
//! word.
//!
//! The loops are ones that `clang` 15 to 20 and Apple's `clang` treat alike, with sizes that are
//! known only as the program runs, since a loop of a few known passes is written out. A vector
//! register holds two `f64`s on x86-64 and on Arm, so the widths are the same on both.

use super::{BARYON, build_runtime, package, stderr};
use std::fs;
use std::process::Command;

/// The program's `main.byn`: one loop of each kind in a function of its own.
const PROGRAM: &str = "\
import sys

from solver.smooth import smooth


def total(a: Array[f64, 1]) -> f64:
    total = 0.0
    for i in range(len(a)):
        total += a[i]
    return total


def total_of_lanes(a: Array[f64, 1]) -> f64:
    total = 0.0
    for i in simd(range(len(a))):
        total += a[i]
    return total


def counted(a: Array[f64, 1], b: InOut[Array[f64, 1]], n: int):
    i = 0
    while i < n:
        b[i] = a[i] * 2.0
        i += 1


def largest(a: Array[f64, 1]) -> f64:
    best = a[0]
    for i in range(len(a)):
        if a[i] > best:
            best = a[i]
    return best


def decayed(a: InOut[Array[f64, 1]]):
    for i in range(1, len(a)):
        a[i] = a[i] + 0.5 * a[i - 1]


def gathered(a: Array[f64, 1], index: Array[int, 1], b: InOut[Array[f64, 1]]):
    for i in range(len(index)):
        b[i] = a[index[i]] * 2.0


def first_above(a: Array[f64, 1], limit: f64) -> int:
    for i in range(len(a)):
        if a[i] > limit:
            return i
    return -1


def roots(a: Array[f64, 1]) -> Raises[f64, ValueError]:
    total = 0.0
    for x in a:
        if x < 0.0:
            raise ValueError(\"below zero\")
        total += x
    return total


def texts(n: int) -> list[str]:
    return [str(i) for i in range(n)]


def count(words: list[str]) -> dict[str, int]:
    counts: dict[str, int] = {}
    for word in words:
        counts[word] = counts.get(word, 0) + 1
    return counts


def collatz(n: int) -> int:
    steps = 0
    while n != 1:
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        steps += 1
    return steps


def weighted(a: Array[f64, 1], b: Array[f64, 1]) -> Array[f64, 1]:
    t = a * b
    u = t + b
    return u * 0.5


def reused(a: Array[f64, 1]) -> Array[f64, 1]:
    t = a * 2.0
    u = t + 1.0
    return t * u


def shifted(k: Array[int, 1]) -> Array[int, 1]:
    t = k + 1
    return t + k


def doubled(a: Array[f64, 1], b: InOut[Array[f64, 1]]):
    for i in prange(len(a)):
        b[i] = a[i] * 2.0


def main():
    n = 9000 * len(sys.argv)
    a = Array.linspace(0.0, 1.0, n)
    b = a.copy()
    smooth(a, b)
    counted(a, b, collatz(n))
    print(total(a), total_of_lanes(a), largest(a), first_above(a, 0.5))
    decayed(b)
    k = Array[int, 1].zeros(n)
    gathered(a, k, b)
    try:
        print(roots(a))
    except ValueError as error:
        print(error)
    print(len(count(texts(n))), collatz(n), weighted(a, b)[2], reused(a)[2], shifted(k)[2])
    doubled(a, b)
    print(b[3])
";

/// The program's `solver/smooth.byn`.
const SMOOTH: &str = "\
def smooth(a: Array[f64, 1], b: InOut[Array[f64, 1]]):
    for i in range(1, len(a) - 1):
        b[i] = (a[i - 1] + a[i] + a[i + 1]) / 3.0
";

/// What the command says of them.
const REMARKS: &str = "\
main.byn:8: this loop runs 2 elements at a time, but adds to `total` in order, one after another
  = note: `simd(range(...))` adds in eight sums side by side, up to four times as fast; the \
last digits may differ
main.byn:15: this loop adds to `total` in eight sums side by side
main.byn:22: this loop runs 2 elements at a time
main.byn:29: this loop runs one element at a time, because each pass needs the `best` of the \
pass before
main.byn:36: this loop runs one element at a time, because it reads `a[i - 1]`, which an earlier \
pass may have written
main.byn:41: this loop runs one element at a time, because the index in `a[index[i]]` is checked \
on every pass
main.byn:46: this loop runs one element at a time, because the `return` on line 48 may end it \
early
main.byn:54: this loop runs one element at a time, because the `raise` on line 56 may end it \
early
main.byn:62: this comprehension runs one element at a time, because each value is appended to \
the list
main.byn:67: this loop runs one element at a time, because it calls `counts.get` on every pass
main.byn:74: this loop runs one element at a time, because only running it tells how many passes \
it makes
main.byn:83: this statement and lines 81 and 82 run as one loop, 2 elements at a time
main.byn:87: this statement runs 2 elements at a time, and stores `t`, which is read more than \
once
main.byn:89: this statement and line 88 run as one loop, 2 elements at a time
main.byn:93: this statement runs 2 elements at a time, and stores `t`, an array of whole numbers
  = note: written into line 94 in place of `t`, it runs in that line's loop
main.byn:94: this statement runs 2 elements at a time
main.byn:98: this loop runs on every core, 2 elements at a time
main.byn:105: this statement became a single fill or copy of memory
solver/smooth.byn:2: this loop runs 2 elements at a time
";

/// Every loop of both files gets its line, in the order of the files, with the advice below it;
/// and the executable is the same to the byte as without the flag.
#[test]
fn each_loop_gets_a_line() {
    build_runtime();
    let files = [("main.byn", PROGRAM), ("solver/smooth.byn", SMOOTH)];
    let directory = package("remarks", &files).unwrap();
    let build = |name: &str, flags: &[&str]| {
        let output = directory.join(name).join("program");
        fs::create_dir_all(directory.join(name)).unwrap();
        let built = Command::new(BARYON)
            .args(["build", "--release"])
            .args(flags)
            .arg(directory.join("package"))
            .arg(&output)
            .output()
            .unwrap();
        assert!(built.status.success(), "{}", stderr(&built));
        let text = stderr(&built);
        let (remarks, last) = text.trim_end().rsplit_once('\n').unwrap_or(("", &text));
        assert!(last.starts_with("built "), "{text}");
        (remarks.to_owned(), fs::read(output).unwrap())
    };
    let (remarks, with) = build("with", &["--remarks"]);
    assert_eq!(remarks, REMARKS.trim_end());
    let (remarks, without) = build("without", &[]);
    assert_eq!(remarks, "");
    assert!(with == without, "the flag changed the executable");
}

/// A debug build has no optimized loops to speak of, and the other commands don't take the flag.
#[test]
fn remarks_need_a_release_build() {
    let directory = package(
        "remarks-debug",
        &[("main.byn", "def main():\n    print(1)\n")],
    );
    let directory = directory.unwrap();
    let said = |arguments: &[&str]| {
        let output = Command::new(BARYON)
            .args(arguments)
            .arg(directory.join("package"))
            .arg(directory.join("program"))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        stderr(&output)
    };
    assert_eq!(
        said(&["build", "--remarks"]),
        "baryon: `--remarks` tells how the loops of an optimized program run: add `--release`\n"
    );
    assert!(said(&["test", "--remarks"]).starts_with("baryon: usage: baryon test"));
}

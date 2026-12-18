//! A part of a built-in's arguments that may panic runs before a later call in the same
//! statement, as Python computes it (roadmap 1.9.478, issue #1632). It is apart from
//! `evaluation_order.rs` only for that file's size.

use std::process::Command;

/// A part of a built-in's arguments that may panic, an index, a key or an integer division,
/// panics before a call written after it runs, as in Python (roadmap 1.9.478, the hunt's issue
/// #1632): it ran the call first, and the program printed `saved step` before it panicked. The
/// program takes its case from the number of its arguments.
const PANICS: &str = r#"import sys


def save(step: i64) -> i64:
    print("saved step", step)
    return step


def main():
    prices = {"a": 1}
    counts = [1, 2, 3]
    zero = len("")
    words = ["a"]
    which = len(sys.argv)
    if which == 1:
        print(prices["b"], save(1))
    if which == 2:
        print(counts[7], save(2))
    if which == 3:
        print(7 // zero, save(3))
    if which == 4:
        print(max(counts[7], save(4)))
    if which == 5:
        print(counts[7] < save(5))
    if which == 6:
        print(counts[counts[7]:save(6)])
    if which == 7:
        print(sum([7 // zero, save(7)]))
    if which == 8:
        total = counts[7] + save(8)
        print(total)
    if which == 9:
        pair = [counts[7], save(9)]
        print(pair)
    if which == 10:
        print("abc".replace(words[7], f"{save(10)}"))
    if which == 11:
        print(Array([float(7 // zero), float(save(11))]))
    if which == 12:
        print(counts[7] == save(12))
    if which == 13:
        print(prices.get(words[7], save(13)))
"#;

#[test]
fn a_part_that_panics_runs_before_a_later_call() {
    let directory = super::package("panics_before_calls", &[("main.byn", PANICS)]).unwrap();
    let (output, executable) = super::baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", super::stderr(&output));
    for (case, report) in REPORTS {
        let ran = Command::new(&executable)
            .args(std::iter::repeat_n("x", case - 1))
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "", "case {case}");
        assert_eq!(super::panic_report(&ran), report, "case {case}");
    }
}

/// Each case of [`PANICS`] and the panic it reports.
const REPORTS: [(usize, &str); 13] = [
    (
        1,
        "panic: key 'b' is not in the dict\n  --> main.byn:16:15\n",
    ),
    (
        2,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:18:22\n",
    ),
    (3, "panic: integer division by zero\n  --> main.byn:20:15\n"),
    (
        4,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:22:26\n",
    ),
    (
        5,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:24:22\n",
    ),
    (
        6,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:26:29\n",
    ),
    (7, "panic: integer division by zero\n  --> main.byn:28:20\n"),
    (
        8,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:30:24\n",
    ),
    (
        9,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:33:24\n",
    ),
    (
        10,
        "panic: index 7 is out of range for dimension 0 of length 1\n  --> main.byn:36:35\n",
    ),
    (
        11,
        "panic: integer division by zero\n  --> main.byn:38:28\n",
    ),
    (
        12,
        "panic: index 7 is out of range for dimension 0 of length 3\n  --> main.byn:40:22\n",
    ),
    (
        13,
        "panic: index 7 is out of range for dimension 0 of length 1\n  --> main.byn:42:32\n",
    ),
];

/// Every other operation that may panic is computed before a later call too: integer `**` by a
/// negative exponent, whole-array `//` and `%` by zero, arrays of different lengths in an
/// operator, a comparison or `@`, and, in a debug build, checked `+`, `-`, `*`, `<<` and unary
/// minus that overflow (roadmap 1.9.479, the hunt's issue #1641). Each ran the call first.
const OPERATIONS: &str = r#"import sys


def save(step: i64) -> i64:
    print("saved step", step)
    return step


def main():
    counts = [1, 2, 3]
    zero = len("")
    big = 9223372036854775807 - zero
    ia = Array([1, 2, 3])
    iz = Array([0, 0, 0])
    short = Array([1, 2])
    fa = Array([1.0, 2.0, 3.0])
    m = Array([[1.0, 2.0], [3.0, 4.0]])
    small = u8(200 + zero)
    which = len(sys.argv)
    if which == 1:
        print(big + 1, save(1))
    if which == 2:
        print(2 ** (zero - 1), save(2))
    if which == 3:
        print(ia // iz, save(3))
    if which == 4:
        print(ia + short, save(4))
    if which == 5:
        print(m @ fa, save(5))
    if which == 6:
        print(-(-big - 1), save(6))
    if which == 7:
        print(max(big * 2, save(7)))
    if which == 8:
        print(small + small, save(8))
    if which == 9:
        print(ia % iz, save(9))
    if which == 10:
        print(1 << (zero + 70), save(10))
    if which == 11:
        print(fa[zero:2] + fa, save(11))
    if which == 12:
        print(7 // zero + save(12))
    if which == 13:
        print(ia < short, save(13))
    if which == 14:
        print(big + 1 < save(14))
"#;

#[test]
fn an_operation_that_panics_runs_before_a_later_call() {
    let directory = super::package("operations_before_calls", &[("main.byn", OPERATIONS)]);
    let directory = directory.unwrap();
    let (output, executable) = super::baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", super::stderr(&output));
    for (case, report) in OPERATION_REPORTS {
        let ran = Command::new(&executable)
            .args(std::iter::repeat_n("x", case - 1))
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "", "case {case}");
        assert_eq!(super::panic_report(&ran), report, "case {case}");
    }
}

/// Each case of [`OPERATIONS`] and the panic it reports.
const OPERATION_REPORTS: [(usize, &str); 14] = [
    (1, "panic: integer overflow in `+`\n  --> main.byn:21:15\n"),
    (
        2,
        "panic: negative exponent -1 in integer `**`\n  --> main.byn:23:15\n",
    ),
    (3, "panic: integer division by zero\n  --> main.byn:25:15\n"),
    (
        4,
        "panic: array lengths differ in dimension 0: 3 and 2\n  --> main.byn:27:15\n",
    ),
    (
        5,
        "panic: array lengths differ in dimension 1: 2 and 3\n  --> main.byn:29:15\n",
    ),
    (6, "panic: integer overflow in `-`\n  --> main.byn:31:15\n"),
    (7, "panic: integer overflow in `*`\n  --> main.byn:33:19\n"),
    (8, "panic: integer overflow in `+`\n  --> main.byn:35:15\n"),
    (9, "panic: integer division by zero\n  --> main.byn:37:15\n"),
    (
        10,
        "panic: integer overflow in `<<`\n  --> main.byn:39:15\n",
    ),
    (
        11,
        "panic: array lengths differ in dimension 0: 2 and 3\n  --> main.byn:41:15\n",
    ),
    (
        12,
        "panic: integer division by zero\n  --> main.byn:43:15\n",
    ),
    (
        13,
        "panic: array lengths differ in dimension 0: 3 and 2\n  --> main.byn:45:15\n",
    ),
    (14, "panic: integer overflow in `+`\n  --> main.byn:47:15\n"),
];

/// A part computed before a later call keeps its guard: a conditional, an `and` and a
/// comprehension are computed whole, so `7 // zero if zero != 0 else 0` divides only when the
/// condition allows (roadmap 1.9.479). Since #1632 the division ran on its own, and panicked.
const GUARDS: &str = r#"def save(step: i64) -> i64:
    print("saved step", step)
    return step


def main():
    xs: list[i64] = []
    zero = len("")
    print(xs[0] if len(xs) > 0 else -1, save(1))
    print(len(xs) > 0 and xs[0] > 0, save(2))
    print([xs[i] for i in range(len(xs))], save(3))
    print(7 // zero if zero != 0 else 0, save(4))
"#;

#[test]
fn a_guarded_part_runs_only_where_its_guard_allows() {
    let directory = super::package("guards_before_calls", &[("main.byn", GUARDS)]).unwrap();
    let (output, executable) = super::baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", super::stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(super::panic_report(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "saved step 1\n-1 1\nsaved step 2\nFalse 2\nsaved step 3\n[] 3\nsaved step 4\n0 4\n"
    );
}

/// A comprehension before a later call is computed whole, loop and all (roadmap 1.9.480, the
/// hunt's issue #1646): since #1632 its element's division or subscript was computed alone,
/// once, before the loop set its variable, so `[7 // x for x in xs]` gave `[0, 0, 0]` in a
/// debug build and stopped the program in a release build.
const COMPREHENSIONS: &str = r#"def save(step: i64) -> i64:
    print("saved step", step)
    return step


def main():
    xs = [1, 2, 3]
    print([7 // x for x in xs], save(1))
    print({x: xs[x - 1] for x in xs}, save(2))
"#;

#[test]
fn a_comprehension_before_a_later_call_runs_its_loop() {
    let directory = super::package(
        "comprehensions_before_calls",
        &[("main.byn", COMPREHENSIONS)],
    );
    let directory = directory.unwrap();
    let (output, debug) = super::baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", super::stderr(&output));
    let release = directory.join("release");
    let output = Command::new(super::BARYON)
        .arg("build")
        .arg("--release")
        .arg(directory.join("package"))
        .arg(&release)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", super::stderr(&output));
    for executable in [debug, release] {
        let ran = Command::new(&executable).output().unwrap();
        assert_eq!(super::panic_report(&ran), "", "{}", executable.display());
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "saved step 1\n[7, 3, 2] 1\nsaved step 2\n{1: 1, 2: 2, 3: 3} 2\n",
            "{}",
            executable.display()
        );
    }
}

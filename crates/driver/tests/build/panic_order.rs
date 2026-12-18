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

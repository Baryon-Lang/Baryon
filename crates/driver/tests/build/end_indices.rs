//! Indices that count from the end, built and run (roadmap 1.9.1012 to 1.9.1014 and 1.9.473):
//! `-0` is the first element, as in Python, wherever an index or a bound is written, and a
//! negative constant, a `Final` or an expression of constants, counts from the end in
//! `a.shape[k]`, in indexes checked or not and in slice bounds. Each program prints what it
//! would print in CPython with `NumPy`.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds the one-file package `name` from `text`, runs it, and returns what it printed, its
/// exit code and its panic report, after checking that the build succeeded.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn run(name: &str, text: &str) -> io::Result<(String, Option<i32>, String)> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output()?;
    Ok((
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        ran.status.code(),
        panic_report(&ran),
    ))
}

/// `-0` is 0, the first element, as in Python (roadmap 1.9.1012, Neon's issue #1385): lowering
/// counted it back from the length, one past the end, in indexes checked or not, slices and
/// `shape`.
#[test]
fn minus_zero_indexes_from_the_start() {
    let program = r#"Vec3 = Fixed[f64, (3,)]


def main():
    a = Array([10.0, 20.0, 30.0, 40.0, 50.0, 60.0])
    v = Vec3(10.0, 20.0, 30.0)
    with unsafe:
        x = a.unchecked[-0]
        a.unchecked[-0] = 999.0
        y = v.unchecked[-0]
        v.unchecked[-0] = 7.0
    print(x, a[0], a[1], y, v[0], v[1])
    print(a[-0], v[-0], len(v[-0:].copy()), len(a[-0:]))
    print(v.shape[-0], a[::2].shape[-0], len(a[::2]))
    xs = [1, 2, 3]
    s = "abc"
    print(xs[-0], s[-0], len(xs[-0:]))
"#;
    let (printed, status, report) = run("minus-zero-indexes-from-the-start", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
10.0 999.0 20.0 10.0 7.0 20.0
999.0 7.0 3 6
3 3 3
1 a 3
"
    );
}

/// A negative `Final` constant indexes `shape` from the end (roadmap 1.9.1013, Neon's issue
/// #1386): lowering read only a literal `-k` that way and left the result unwritten for the rest.
#[test]
fn a_negative_final_shape_index_counts_from_the_end() {
    let program = r"Vec3 = Fixed[f64, (3,)]
NEG: Final = -1
FIRST: Final = -2


def main():
    a = Array([[1.0, 2.0, 3.0, 4.0]])
    v = Vec3(1.0, 2.0, 3.0)
    print(a.shape[NEG], a.shape[FIRST], v.shape[NEG])
";
    let (printed, status, report) =
        run("a-negative-final-shape-index-counts-from-the-end", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
4 1 3
"
    );
}

/// A negative constant index that is not a literal, a `Final`, `-POS`, `1 - 3`, `+-1` or
/// `2 * NEG`, counts from the end as the checker counts it (roadmap 1.9.1014, Neon's issue
/// #1387): lowering counted only a literal, so a checked index panicked at -1 and an unchecked
/// one read and wrote the element before the array.
#[test]
fn a_negative_constant_index_counts_from_the_end() {
    let program = r"Vec3 = Fixed[f64, (3,)]
NEG: Final = -1
POS: Final = 1


def main():
    a = Array([10.0, 20.0, 30.0])
    v = Vec3(10.0, 20.0, 30.0)
    after = 654321.0
    print(v[NEG], a[NEG], v[-POS], a[1 - 3], v[+-1], a[2 * NEG])
    with unsafe:
        x = v.unchecked[NEG]
        v.unchecked[NEG] = 999.0
        y = a.unchecked[-POS]
        a.unchecked[1 - 2] = 777.0
    print(x, y, after, v[2], a[2], a[0:NEG][-1], a[NEG:][0])
";
    let (printed, code, report) = run("negative-constant-indices", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        printed,
        "30.0 30.0 30.0 20.0 30.0 20.0\n30.0 30.0 654321.0 999.0 777.0 20.0 777.0\n"
    );
}

/// A negative constant index written with `//`, `%` or `**`, or a `Final` named through its
/// module, `consts.NEG`, counts from the end too (roadmap 1.9.473, the hunt's issue #1627):
/// lowering folded only `+`, `-` and `*` and plain names, so a checked index panicked and an
/// unchecked one read and wrote before the array. Lowering now folds every form the checker
/// does.
#[test]
fn every_constant_the_checker_folds_counts_from_the_end() {
    let consts = "NEG: Final = -2\nTWO: Final = 2\n";
    let program = r#"import consts
from consts import NEG, TWO

Vec3 = Fixed[f64, (3,)]


def main():
    xs = [1, 2, 3, 4, 5]
    print(xs[-7 // 2], xs[-(5 % 3)], xs[-2 ** 1], xs[NEG // TWO], xs[consts.NEG])
    t = (1, "a", 2.5)
    print(t[-5 // 2], t[consts.NEG])
    text = "hello"
    print(text[-7 // 2], text[consts.NEG])
    print(xs[-7 // 2 :], xs[: consts.NEG])
    v = Vec3(10.0, 20.0, 30.0)
    a = Array([10.0, 20.0, 30.0, 40.0, 50.0])
    print(v[-5 // 2], v[consts.NEG], a[-7 // 2], a[consts.NEG])
    with unsafe:
        x = a.unchecked[-7 // 2]
        a.unchecked[-(5 % 3)] = 0.5
        y = v.unchecked[consts.NEG]
        v.unchecked[-2 ** 1] = 7.0
    print(x, a[3], y, v[1])
    g = Array.zeros((2, 3))
    print(g.shape[-3 // 2], g.shape[consts.NEG])
"#;
    let directory = package(
        "every-constant-counts-from-the-end",
        &[("consts.byn", consts), ("main.byn", program)],
    )
    .unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(panic_report(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
2 4 4 5 4
1 a
e l
[2, 3, 4, 5] [1, 2, 3]
10.0 20.0 20.0 40.0
20.0 0.5 20.0 7.0
2 2
"
    );
}

/// `-MIN` is past `i64`, so lowering leaves it to the program, as the checker does, and a debug
/// build panics at the overflow (roadmap 1.9.1189, Neon's issue #1639): folded, it read as
/// `2**63` and was built as `MIN`, so a slice stepped the wrong way through an empty list and
/// read past it, or wrote past an array. `MIN % -1` is 0, as in Python. The program takes its
/// case from the number of its arguments.
#[test]
fn minus_the_smallest_integer_is_left_to_the_program() {
    let program = r"import sys

MIN: Final = -9223372036854775808


def main():
    which = len(sys.argv)
    xs: list[str] = []
    a = Array([1.0, 2.0])
    if which == 1:
        print([1, 2, 3][MIN % -1])
    elif which == 2:
        ys = xs[::(-MIN)]
        print(len(ys))
    else:
        a[2:2:(-MIN)] = 99.0
        print(a[0])
";
    let directory = package("minus-the-smallest-integer", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "1\n");
    for (arguments, place) in [(1, "13:20"), (2, "16:16")] {
        let ran = Command::new(&executable)
            .args(std::iter::repeat_n("x", arguments))
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "",
            "{arguments} arguments"
        );
        assert!(
            panic_report(&ran).starts_with("panic: integer overflow in `-`")
                && panic_report(&ran).contains(place),
            "{}",
            panic_report(&ran)
        );
    }
}

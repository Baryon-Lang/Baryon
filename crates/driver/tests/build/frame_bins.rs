//! pandas's `cut` and `qcut` with `labels=False` (roadmap 3.13.71), built and run.

use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::process::Command;

/// The program of `each_value_gets_the_number_of_its_interval`.
const PROGRAM: &str = r#"
from math import inf, nan


def main() -> None:
    long = Array.linspace(-1.0, 6.0, 10000)
    many = cut(long, [0, 1, 5], labels=False)
    print(many.dropna().sum(), many.dropna().size, qcut(long, 10, labels=False).dropna().sum())
    gaps: Array[i64 | None, 1] = Array([1, None, 9, 4])
    print(cut(gaps, [0, 5, 10], labels=False), qcut(gaps, 2, labels=False))
    small = Array([1, 2, 3]).astype(i32)
    print(cut(small, Array([0, 2, 3]).astype(i16), labels=False))
    print(qcut(Array([nan, nan]), 2, labels=False, duplicates="drop"))
    empty: list[f64] = []
    print(cut(Array([1.0]), empty, labels=False), cut(Array([1.0])[0:0], [0, 1], labels=False))
    a = Array([1.0, 5.0, 2.5, nan, 10.0, 0.0, 7.0])
    edges = [0.0, 2.5, 5.0, 10.0]
    print(cut(a, [0, 2.5, 5, 10], labels=False))
    print(cut(a, edges, labels=False, include_lowest=True))
    print(cut(a, edges, right=False, labels=False))
    print(cut(a, 3, labels=False))
    print(cut(a, 3, False, False))
    print(cut(Array([1, 2, 3]), bins=3, labels=False))
    print(cut(Array([1.0, 1.0, 1.0]), 3, labels=False))
    print(cut(Array([1.0, 2.0, 1.0]), [1], labels=False))
    print(cut(Array([1.0, 1.0, 2.0]), [1, 1, 2], labels=False, duplicates="drop"))
    print(cut(Array([1.0, 2.0]), [-inf, 1.5, inf], labels=False))
    print(cut(Array([1.0, 2.0]), Array([1.5, 2.0]), labels=False))
    print(cut(Array([1.0, 1.0]), [1, 1], labels=False, include_lowest=True))
    print(qcut(a, 4, labels=False))
    print(qcut(a, [0, 0.5, 1], labels=False))
    print(qcut(Array([1.0, 1.0, 1.0, 1.0, 2.0]), 4, labels=False, duplicates="drop"))
    print(qcut(Array([1.0, 2.0, 3.0]), q=[0.2, 1.0], labels=False))
    df = DataFrame({"age": Array([3, 18, 40, 70]), "fare": Array([1.0, 2.0, 3.0, 4.0])})
    named = df.assign(group=cut(df["age"], [0, 17, 64, 120], labels=False))
    print(named)
    print(named.copy().assign(who=named["group"].map({0: "child", 1: "adult", 2: "senior"})))
    print(named.groupby("group")["fare"].mean())


"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = "\
5714 7142 45000
[0 None 1 0] [0 None 1 0]
[0 0 1]
[None None]
[None] []
[0 1 0 None 2 None 2]
[0 1 0 None 2 0 2]
[0 2 1 None None 0 2]
[0 1 0 None 2 0 2]
[0 1 0 None 2 0 2]
[0 1 2]
[1 1 1]
[None None None]
[None None 0]
[0 1]
[None 0]
[0 0]
[0 2 1 None 3 0 3]
[0 1 0 None 1 0 1]
[0 0 0 0 0]
[None 0 0]
   age  fare  group
0    3   1.0      0
1   18   2.0      1
2   40   3.0      1
3   70   4.0      2
   age  fare  group     who
0    3   1.0      0   child
1   18   2.0      1   adult
2   40   3.0      1   adult
3   70   4.0      2  senior
   group  fare
0      0   1.0
1      1   2.5
2      2   4.0
";

/// The numbers are pandas 3.1.2's, with `None` for its NaN: edges in a list or an array, a number
/// of intervals, both open sides, repeated edges, a column of whole numbers and one with `None`.
#[test]
fn each_value_gets_the_number_of_its_interval() {
    let (printed, _) = run("frame_bins", PROGRAM, &[], &[]).unwrap();
    assert_eq!(printed, PRINTED);
}

/// A program with functions, a field, a parameter and a variable of its own of the two names.
const OWN: &str = r#"
from shapes import qcut


class Cake(Struct):
    cut: int

    def qcut(self) -> int:
        return self.cut


def cut(xs: Array[f64, 1], at: int) -> Array[f64, 1]:
    return xs[:at].copy()


def half(cut: float, qcut: float = 2.0) -> float:
    return cut / qcut


def longest() -> int:
    cut = 3
    for qcut in range(3):
        cut += qcut
    return cut


def main() -> None:
    a = Array([1.0, 2.0, 3.0])
    print(cut(a, 2), qcut([4, 5, 6], 1), cut(xs=a, at=1))
    print(half(3.0), half(cut=5.0, qcut=5.0), longest(), Cake(cut=7).qcut())
"#;

/// The module that [`OWN`] imports `qcut` from.
const SHAPES: &str = r#"
def qcut(xs: list[int], at: int) -> list[int]:
    return xs[:at].copy()
"#;

/// A program written before the two names were built in keeps its own.
#[test]
fn a_program_keeps_its_own_cut() -> std::io::Result<()> {
    let directory = package(
        "frame_bins_own",
        &[("main.byn", OWN), ("shapes.byn", SHAPES)],
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert_eq!(printed, "[1. 2.] [4] [1.]\n1.5 1.0 6 7\n");
    Ok(())
}

/// Calls that pandas refuses with a `ValueError`, each with what the panic says.
const WRONG: [(&str, &str); 7] = [
    ("cut(a, [2, 1], labels=False)", "must not go down"),
    (
        "cut(a, [1, 1, 2], labels=False)",
        "`duplicates=\"drop\"` leaves out",
    ),
    ("cut(a, 0, labels=False)", "a positive number of intervals"),
    ("cut(a * inf, 2, labels=False)", "from infinite values"),
    ("cut(a[0:0], 2, labels=False)", "`cut` needs a value"),
    ("qcut(a, 0, labels=False)", "a positive number of parts"),
    ("qcut(a, [0.2, 1.5], labels=False)", "shares from 0 to 1"),
];

/// Edges and numbers of intervals that make no intervals stop the program and say why.
#[test]
fn edges_that_make_no_intervals_panic() -> std::io::Result<()> {
    let calls: Vec<String> = (0..WRONG.len())
        .map(|at| {
            format!(
                "    if sys.argv[1] == \"{at}\":\n        print({})\n",
                WRONG[at].0
            )
        })
        .collect();
    let program = format!(
        "import sys\nfrom math import inf\n\n\ndef main() -> None:\n    a = Array([1.0, 2.0])\n{}",
        calls.concat()
    );
    let directory = package("frame_bins_wrong", &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (at, (call, expected)) in WRONG.iter().enumerate() {
        let ran = Command::new(&executable).arg(at.to_string()).output()?;
        let error = stderr(&ran);
        assert!(
            !ran.status.success() && error.contains(expected),
            "{call}: {error}"
        );
    }
    Ok(())
}

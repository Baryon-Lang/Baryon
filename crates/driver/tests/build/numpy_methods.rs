//! `a.clip(lo, hi)`, `a.round(decimals)` and `a.nonzero()` (roadmap 1.14.12), `clip` with one
//! bound (1.14.23) and `nonzero` past one dimension (1.14.24), built and run: each program
//! prints what the same lines print in `NumPy` 2.5.3, and the rounded floats have `NumPy`'s bits.

use super::{baryon_build, package};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name` and runs it, giving its exit status, what it printed
/// and what it wrote to standard error.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable).output()?;
    Ok((
        ran.status.code(),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    ))
}

/// `clip` of floats with a NaN element and a NaN bound, of whole numbers with whole and float
/// bounds, and with the bounds crossed; `round` to places, to tens and hundreds, of whole
/// numbers, of `f32` and of a matrix; `nonzero` with `-0.0` and NaN, and of `bool`s. Every
/// line is `NumPy`'s, with each rounded float written to 17 digits to compare its bits.
#[test]
fn clip_round_and_nonzero_are_numpys() {
    let program = "\
import math


def main() -> None:
    a = Array([[1.0, math.nan], [5.0, -3.0]])
    print(a.clip(0.0, 2.0))
    print(Array([1, 5, 9]).clip(2.5, 7), Array([1, 5, 9]).clip(2, 7))
    print(Array([1, 5, 9]).clip(7, 2), Array([1.0, 5.0]).clip(math.nan, 2.0))
    r = Array([0.125, 2.675, 1.005, -2.5, 1234.5678, 1e300, 5e-324]).round(2)
    for i in range(len(r)):
        print(f\"{r[i]:.17g}\")
    print(Array([1234.5678, 1250.0, 1350.0]).round(decimals=-2))
    print(Array([15, 25, -15, -25, 14]).round(-1), Array([15, 25]).round(3))
    print(Array([1.25, 2.35]).astype(f32).round(1), Array([[1.25, 2.35], [-0.5, 7.0]]).round(1))
    print(Array([0.0, -0.0, 3.0, math.nan, 0.5]).nonzero()[0])
    (positions,) = Array([True, False, True]).nonzero()
    print(positions, len(Array([0, 0]).nonzero()[0]))
";
    let (status, printed, errors) = run("numpy-methods", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[[ 1. nan]
 [ 2.  0.]]
[2.5 5.  7. ] [2 5 7]
[2 2 2] [nan nan]
0.12
2.6800000000000002
1
-2.5
1234.5699999999999
1.0000000000000001e+300
0
[1200. 1200. 1400.]
[ 20  20 -20 -20  10] [15 25]
[1.2 2.4] [[ 1.2  2.4]
 [-0.5  7. ]]
[2 3 4]
[0 2] 0
"
    );
}

/// `clip` with one bound by position, left out or `None`, with none, and with the bounds named
/// `min=` and `max=`, on floats and whole numbers, and with a NaN bound on one side (roadmap
/// 1.14.23): every line is `NumPy`'s.
#[test]
fn clip_with_one_bound_is_numpys() {
    let program = "\
def main():
    a = Array([1.0, 5.0, -3.0, 0.5])
    print(a.clip(0.0, 2.0))
    print(a.clip(None, 2.0))
    print(a.clip(0.0, None))
    print(a.clip(0.0))
    print(a.clip(min=0.0))
    print(a.clip(max=1.0))
    print(a.clip(0.0, max=1.0))
    print(a.clip(min=-1.0, max=1.0))
    print(a.clip())
    n = Array([[1, 5], [-3, 8]])
    print(n.clip(None, 2.5))
    print(n.clip(2))
    print(n.clip(max=4))
    print(n.clip(min=-1, max=6))
    nan = 0.0 / 0.0
    print(a.clip(None, nan))
";
    let (status, printed, errors) = run("clip-one-bound", program).unwrap();
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert_eq!(
        printed,
        "\
[1.  2.  0.  0.5]
[ 1.   2.  -3.   0.5]
[1.  5.  0.  0.5]
[1.  5.  0.  0.5]
[1.  5.  0.  0.5]
[ 1.   1.  -3.   0.5]
[1.  1.  0.  0.5]
[ 1.   1.  -1.   0.5]
[ 1.   5.  -3.   0.5]
[[ 1.   2.5]
 [-3.   2.5]]
[[2 5]
 [2 8]]
[[ 1  4]
 [-3  4]]
[[ 1  5]
 [-1  6]]
[nan nan nan nan]
"
    );
}

/// `nonzero` of a matrix of floats with `-0.0` and NaN, of a rank-3 array of `bool`s, of an
/// array with no element that is not zero, and of whole numbers (roadmap 1.14.24): one array
/// of positions for each dimension, in row-major order, as `NumPy` gives them.
#[test]
fn nonzero_of_any_rank_is_numpys() {
    let program = "\
import math


def main() -> None:
    a = Array([[0.0, 1.5, 0.0], [-0.0, math.nan, 2.0]])
    (rows, columns) = a.nonzero()
    print(rows, columns)
    flags = Array([[[True, False], [False, True]], [[True, True], [False, False]]])
    (i, j, k) = flags.nonzero()
    print(i, j, k)
    none = Array.zeros((2, 3), int)
    print(len(none.nonzero()[0]), len(none.nonzero()[1]))
    found: tuple[Array[int, 1], Array[int, 1]] = Array([[3, 0], [0, -4]]).nonzero()
    print(found[0], found[1])
";
    let (status, printed, errors) = run("numpy-nonzero", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[0 1 1] [1 1 2]
[0 0 1 1] [0 1 0 0] [0 1 0 1]
0 0
[0 1] [0 1]
"
    );
}

/// `clip` on a tie between `0.0` and `-0.0` (roadmap 1.9.91): one bound, by position, by name
/// or on `f32`s, gives the bound, as `NumPy`'s `maximum` and `minimum` do; two bounds keep the
/// element, as `NumPy`'s `clip` does. Every line is `NumPy` 2.5.3's.
#[test]
fn clip_on_a_tie_between_zeros_is_numpys() {
    let program = "\
def main() -> None:
    z = Array([-0.0, 0.0])
    print(z.clip(0.0), z.clip(None, -0.0), z.clip(min=-0.0), z.clip(0.0, 0.0))
    print(z.astype(f32).clip(0.0))
";
    let (status, printed, errors) = run("numpy-clip-zeros", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(printed, "[0. 0.] [-0. -0.] [-0. -0.] [-0.  0.]\n[0. 0.]\n");
}

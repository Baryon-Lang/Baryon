//! The `math` functions and `abs` on arrays (decision 0073, roadmap 1.14.13 and 1.14.17), built
//! and run: each call gives what `NumPy`'s function of the same name prints, except that
//! `floor`, `ceil` and `trunc` give `int`s, as they do on one number, `abs` of the most negative
//! whole number panics, and arguments that do not broadcast panic as `+` does. The library
//! functions marked `@elementwise` give what `SciPy` prints.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns its exit code, standard output
/// and panic report.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    Ok((
        run.status.code(),
        String::from_utf8_lossy(&run.stdout).into_owned(),
        panic_report(&run),
    ))
}

/// One-number functions of `f64`, `int` and `f32` arrays, two-number functions broadcasting a
/// matrix against a vector and a number, the tests of NaN and infinity, a generic function at
/// `f32` and `f64`, a `Fixed` array, and `a = sin(a)` in place. Every line is what `NumPy` 2.5
/// prints for the same calls, with `floor`, `ceil` and `trunc` converted to `int`.
#[test]
fn calls_on_arrays_print_what_numpy_prints() {
    let program = PROGRAM;
    let (code, stdout, report) = run("array-math", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, NUMPY);
}

/// Two arrays that do not broadcast panic where the call is, with the dimension and both
/// lengths, as `a + b` does.
#[test]
fn arguments_that_do_not_broadcast_panic() {
    let program = "\
from math import hypot


def main():
    a = Array([1.0, 2.0, 3.0])
    b = Array([1.0, 2.0])
    print(hypot(a, b))
";
    let (code, _, report) = run("array-math-mismatch", program).unwrap();
    assert_eq!(code, Some(101));
    assert_eq!(
        report,
        "panic: array lengths differ in dimension 0: 3 and 2\n  --> main.byn:7:11\n"
    );
}

/// `abs` of arrays of whole numbers (roadmap 1.14.17): `i64` up to its largest value and one
/// above its most negative, a matrix, a call inside a larger expression, `i8`, `u16`, which
/// is left as it is, reductions of the result and floats beside them. Every line is what
/// `NumPy` 2.5 prints; a `Fixed` vector gives the same.
#[test]
fn abs_of_whole_numbers_prints_what_numpy_prints() {
    let program = "\
def main() -> None:
    a = Array([-5, 3, 0, -1, 9223372036854775807, -9223372036854775807])
    print(abs(a))
    m = Array([[-1, 2], [3, -4]])
    print(abs(m))
    print(2 * abs(m - 3) + 1)
    small: Array[i8, 1] = Array([-8, 8, -1, 0, -127])
    print(abs(small))
    u: Array[u16, 1] = Array([0, 7, 65535])
    print(abs(u))
    print(abs(a).max(), abs(a[:4] - 1).sum())
    f: Array[f64, 1] = Array([-1.5, 2.0])
    print(abs(f))
";
    let (code, printed, report) = run("array-math-abs-whole", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(code, Some(0));
    assert_eq!(
        printed,
        "\
[                  5                   3                   0
                   1 9223372036854775807 9223372036854775807]
[[1 2]
 [3 4]]
[[ 9  3]
 [ 1 15]]
[  8   8   1   0 127]
[    0     7 65535]
9223372036854775807 11
[1.5 2. ]
"
    );
    let fixed = "\
Vec3 = Fixed[i32, (3,)]

def main() -> None:
    v = Vec3(-1, 2, -3)
    print(abs(v))
    w: Vec3 = abs(v) * 2
    print(w)
";
    let (code, printed, report) = run("array-math-abs-fixed", fixed).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(printed, "[1 2 3]\n[2 4 6]\n");
}

/// The absolute value of the most negative `i64` does not fit, so `abs` of an array holding it
/// panics, as `abs` of that one number does; `NumPy` gives the negative value back.
#[test]
fn abs_of_the_most_negative_whole_number_panics() {
    let program = "\
def main() -> None:
    a = Array([-5, -9223372036854775807 - 1])
    print(abs(a))
";
    let (code, printed, report) = run("array-math-abs-overflow", program).unwrap();
    assert_eq!((code, printed.as_str()), (Some(101), ""));
    assert_eq!(
        report,
        "panic: integer overflow in `-`\n  --> main.byn:3:11\n"
    );
}

/// The special-function helpers the library marks `@elementwise` (decision 0073), on a vector,
/// a column broadcast against it, and a number. Every line is what `SciPy` 1.18 prints for the
/// same calls.
#[test]
fn marked_library_functions_print_what_scipy_prints() {
    let (code, stdout, report) = run("array-special", SPECIAL).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, SCIPY);
}

/// The program of [`marked_library_functions_print_what_scipy_prints`].
const SPECIAL: &str = "\
from special import binom, entr, expit, kl_div, log_expit, logit, rel_entr, xlogy, xlog1py


def main():
    x = Array([0.0, 0.5, 1.0, 2.0])
    y = Array([[1.0], [3.0]])
    print(expit(x), log_expit(x))
    print(logit(x * 0.25))
    print(xlogy(x, y))
    print(xlog1py(x, 0.5), entr(x))
    print(rel_entr(x, 1.5), kl_div(x, y))
    print(binom(Array([5.0, 10.0, 2.5]), 2.0))
";

/// What `SciPy` 1.18 prints for [`SPECIAL`]'s calls.
const SCIPY: &str = "\
[0.5        0.62245933 0.73105858 0.88079708] [-0.69314718 -0.47407698 -0.31326169 -0.12692801]
[       -inf -1.94591015 -1.09861229  0.        ]
[[0.         0.         0.         0.        ]
 [0.         0.54930614 1.09861229 2.19722458]]
[0.         0.20273255 0.40546511 0.81093022] [ 0.          0.34657359 -0.         -1.38629436]
[ 0.         -0.54930614 -0.40546511  0.57536414] [[1.         0.15342641 0.         0.38629436]
 [3.         1.60412027 0.90138771 0.18906978]]
[10.    45.     1.875]
";

/// The program of [`calls_on_arrays_print_what_numpy_prints`].
const PROGRAM: &str = "\
from math import (
    sin, cos, sqrt, exp, log, log10, floor, ceil, trunc, isnan, isinf, isfinite, hypot,
    atan2, copysign, fmod, pow, degrees, radians, inf, nan
)

Row = Fixed[f64, (3,)]


def root[T: Float](a: Array[T, 1]) -> Array[T, 1]:
    return sqrt(a)


def main():
    a = Array([0.0, 0.5, -1.25, 2.0])
    n = Array([1, 4, 9, 16])
    grid = Array([[1.0, -2.0, 3.0, -4.0], [0.5, 1.5, -2.5, 3.5]])
    print(sin(a) + cos(a))
    print(sqrt(n), log10(n))
    print(exp(a) * 2.0 - 1.0)
    print(floor(a), ceil(a), trunc(a))
    print(abs(a), abs(grid))
    print(hypot(grid, a))
    print(atan2(grid, 2.0), copysign(1.0, grid))
    print(fmod(grid, 1.5), pow(n, 0.5))
    print(log(n, 2), degrees(radians(a)))
    z = Array([1.0, nan, inf, -inf])
    print(isnan(z), isinf(z), isfinite(z))
    small = Array([0.5, 1.0, 4.0]).astype(f32)
    print(sqrt(small), abs(small - 1.0))
    print(root(n * 1.0), root(small))
    v: Row = Row(1.0, -2.0, 3.0)
    print(sin(v) * 2.0, floor(v))
    a = sin(a)
    print(a)
";

/// What `NumPy` 2.5 prints for [`PROGRAM`]'s calls.
const NUMPY: &str = "\
[ 1.          1.3570081  -0.63366226  0.49315059]
[1. 2. 3. 4.] [0.         0.60205999 0.95424251 1.20411998]
[ 1.          2.29744254 -0.42699041 13.7781122 ]
[ 0  0 -2  2] [ 0  1 -1  2] [ 0  0 -1  2]
[0.   0.5  1.25 2.  ] [[1.  2.  3.  4. ]
 [0.5 1.5 2.5 3.5]]
[[1.         2.06155281 3.25       4.47213595]
 [0.5        1.58113883 2.79508497 4.03112887]]
[[ 0.46364761 -0.78539816  0.98279372 -1.10714872]
 [ 0.24497866  0.64350111 -0.89605538  1.05165021]] [[ 1. -1.  1. -1.]
 [ 1.  1. -1.  1.]]
[[ 1.  -0.5  0.  -1. ]
 [ 0.5  0.  -1.   0.5]] [1. 2. 3. 4.]
[0.       2.       3.169925 4.      ] [ 0.    0.5  -1.25  2.  ]
[False  True False False] [False False  True  True] [ True False False False]
[0.70710677 1.         2.        ] [0.5 0.  3. ]
[1. 2. 3. 4.] [0.70710677 1.         2.        ]
[ 1.68294197 -1.81859485  0.28224002] [ 1 -2  3]
[ 0.          0.47942554 -0.94898462  0.90929743]
";

/// Unary `+`, `-` and `~` on arrays, alone and inside larger expressions. `+a` is `a` itself, as
/// in `NumPy`; before, lowering recursed on it until the compiler's stack overflowed (roadmap
/// 1.9.447, re-scan R50). Every line is what `NumPy` 2.5 prints.
#[test]
fn unary_operators_on_arrays_print_what_numpy_prints() {
    let program = "\
def main() -> None:
    a = Array([1.5, 2.5])
    m = Array([True, False])
    print(+Array([1.5, 2.5]), +a * 2.0, -(+a), ~m, ~Array([1, 2]), +(-a))
";
    let (code, printed, report) = run("unary-operators-on-arrays", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        printed,
        "[1.5 2.5] [3. 5.] [-1.5 -2.5] [False  True] [-2 -3] [-1.5 -2.5]\n"
    );
}

/// `floor`, `ceil` and `trunc` of integers of every width give `int`s, alone and inside a larger
/// expression, and panic for a `u64` past the largest one; `abs` of `bool`s is themselves, as in
/// `NumPy` (roadmap 1.9.2217, issue #3071).
#[test]
fn integers_floor_to_ints_and_bools_are_their_absolute_values() {
    let program = "\
from math import ceil, floor, trunc


def main() -> None:
    small = Array([-128, 127])
    print(floor(small.astype(i8)), ceil(small.astype(i16)), trunc(small.astype(i32)))
    large = Array([0, 200])
    print(floor(large.astype(u8)), ceil(large.astype(u16)))
    top = Array([4294967295]).astype(u32)
    print(trunc(top) + 1, floor(top + top.astype(u32) * 0) * 2)
    print(floor(Array([9223372036854775807]).astype(u64)), abs(Array([True, False])))
    print(floor(Array([9223372036854775807]).astype(u64) + 1))
";
    let (code, printed, report) = run("floor-of-integer-arrays", program).unwrap();
    assert_eq!(code, Some(101));
    assert!(
        report.starts_with("panic: the value does not fit in `i64`"),
        "{report}"
    );
    assert_eq!(
        printed,
        "\
[-128  127] [-128  127] [-128  127]
[  0 200] [  0 200]
[4294967296] [8589934590]
[9223372036854775807] [ True False]
"
    );
}

//! Element-wise comparisons of arrays (roadmap 3.13.1), built and run: `a > b` gives an array
//! of `bool`s, `&`, `|`, `^` and `~` combine such arrays, `x in a` asks whether any element
//! equals `x` (1.14.25), and every line prints what `NumPy` prints for the same program.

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

/// An array against a number, against an array of another element type, combined with `&`,
/// `|`, `^` and `~`, broadcast against a row, on a `Fixed` array, an expression on each side,
/// and `~` of integers: every line is what `NumPy` 2.5 prints for the same steps.
#[test]
fn comparisons_print_what_numpy_prints() {
    let program = "\
Vec3 = Fixed[f64, (3,)]


def main():
    prices = Array([189.5, 410.0, 190.25, 171.0])
    volume = Array([100, 250, 300, 50])
    print(volume > 75)
    both = (prices > 180.0) & (volume >= 250)
    print(both)
    print(~both)
    print(volume > 99.5)
    print(prices == 410.0)
    print((prices > 180.0) | ~(volume != 50))
    print((prices < 180.0) ^ (volume < 200))
    print(prices * 2.0 <= volume + 100)
    print(100 < volume)
    grid: Array[f64, 2] = Array.zeros((2, 3))
    grid[1, 2] = 400.0
    print(grid > prices[:3])
    print(Vec3(1.0, 5.0, 3.0) > 2.0)
    print(~volume)
";
    let (code, stdout, report) = run("comparisons-numpy", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "\
[ True  True  True False]
[False  True  True False]
[ True False False  True]
[ True  True  True False]
[False  True False False]
[ True  True  True  True]
[ True False False False]
[False False  True False]
[False  True  True False]
[[False False False]
 [False False  True]]
[False  True  True]
[-101 -251 -301  -51]
"
    );
}

/// Arrays whose shapes do not broadcast panic at the comparison, as whole-array arithmetic
/// does.
#[test]
fn a_comparison_of_shapes_that_do_not_broadcast_panics() {
    let program = "\
def main():
    a = Array([1.0, 2.0, 3.0])
    b = Array([1.0, 2.0])
    print(a > b)
";
    let (code, stdout, report) = run("comparisons-shapes", program).unwrap();
    assert_eq!((code, stdout.as_str()), (Some(101), ""));
    assert_eq!(
        report,
        "panic: array lengths differ in dimension 0: 3 and 2\n  --> main.byn:4:11\n"
    );
}

/// `a[mask]` and `a[positions]` are new arrays of the chosen elements, of numbers, of structs
/// and in a generic function; a choice from a choice, from a slice, as an argument, as a loop's
/// sequence and assigned back to its own array; and `a[mask] = value` and
/// `a[positions] = value` set the chosen elements. Every line is what `NumPy` 2.5 prints.
#[test]
fn chosen_elements_print_what_numpy_prints() {
    let program = "\
class Point(Struct, Copy):
    x: f64
    y: f64


def pick[T: Copy](a: Array[T, 1], rows: Array[i64, 1]) -> Array[T, 1]:
    return a[rows]


def clip(a: InOut[Array[f64, 1]]):
    a[a < 0.0] = 0


def main():
    prices = Array([189.5, 410.0, 190.25, 171.0])
    volume = Array([100, 250, 300, 50])
    print(prices[volume > 75])
    order = Array([3, 0, 0, 2])
    print(prices[order])
    print(volume[order][volume[order] > 60])
    print(len(volume[volume > 1000]))
    print(pick(volume, order))
    points = Array([Point(1.0, 2.0), Point(3.0, 4.0)])
    kept = points[Array([False, True])]
    print(len(kept), kept[0].x)
    print(prices[prices > 180.0].sum())
    print(volume[1:][Array([True, False, True])])
    for v in volume[volume > 60]:
        print(v)
    prices = prices[prices < 200.0]
    print(prices)
    signed = Array([1.0, -2.0, 3.0, -4.0])
    clip(signed)
    print(signed)
    signed[Array([0, 3])] = signed[2] * 2.0
    print(signed)
";
    let (code, stdout, report) = run("comparisons-chosen", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "\
[189.5  410.   190.25]
[171.   189.5  189.5  190.25]
[100 100 300]
0
[ 50 100 100 300]
1 3.0
789.75
[250  50]
100
250
300
[189.5  190.25 171.  ]
[1. 0. 3. 0.]
[6. 0. 3. 6.]
"
    );
}

/// A position past the end, a negative position and a mask of another length panic, each
/// naming what was out of range.
#[test]
fn a_choice_out_of_range_panics() {
    let cases = [
        (
            "Array([5])",
            "panic: index 5 is out of range for dimension 0 of length 4\n  --> main.byn:3:13\n",
        ),
        (
            "Array([0, -1])",
            "panic: index -1 is out of range for dimension 0 of length 4\n  --> main.byn:3:13\n",
        ),
        (
            "Array([True, False])",
            "panic: array lengths differ in dimension 0: 4 and 2\n  --> main.byn:3:13\n",
        ),
    ];
    for (index, (choice, expected)) in cases.into_iter().enumerate() {
        let program =
            format!("def main():\n    a = Array([1.0, 2.0, 3.0, 4.0])\n    print(a[{choice}])\n");
        let name = format!("comparisons-range-{index}");
        let (code, stdout, report) = run(&name, &program).unwrap();
        assert_eq!((code, stdout.as_str()), (Some(101), ""));
        assert_eq!(report, expected);
    }
}

/// `a.argsort()` gives the positions that sort a float array with a NaN, which goes last, and
/// with two equal elements, which keep their order; it sorts integers, `bool`s and `f32`s, an
/// empty array and an expression, and leaves the array as it was. Every line is what `NumPy`
/// prints for `argsort(kind="stable")`.
#[test]
fn argsort_gives_the_positions_that_sort_an_array() {
    let program = r"
import math


def order(values: Array[f64, 1]) -> Array[i64, 1]:
    return values.argsort()


def main():
    prices = Array([189.5, 410.0, math.nan, 171.0, 189.5, 20.0])
    by_price = prices.argsort()
    print(by_price)
    print(prices[by_price])
    print(order(prices)[0], prices[prices.argsort()[0]])
    print(Array([3, 1, 2, 1]).argsort())
    print(Array([True, False, True, False]).argsort())
    print(Array([f32(2.5), f32(-1.0)]).argsort())
    print(prices[prices > 1000.0].argsort())
    print((prices * -1.0).argsort())
    print(prices)
";
    let expected = [
        "[5 3 0 4 1 2]\n",
        "[ 20.  171.  189.5 189.5 410.    nan]\n",
        "5 20.0\n",
        "[1 3 2 0]\n",
        "[1 3 0 2]\n",
        "[1 0]\n",
        "[]\n",
        "[1 0 4 3 5 2]\n",
        "[189.5 410.    nan 171.  189.5  20. ]\n",
    ];
    let (code, stdout, report) = run("comparisons-argsort", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, expected.concat());
}

/// `Array.zeros` of a type parameter builds in a generic function under a `Number` bound
/// (roadmap 3.13.1), which is how a column loop written once serves every column type: the
/// element type named, `Array.zeros(n, T)`, and taken from the annotation. Each call builds
/// the function at its own element type, integers and complex numbers included.
#[test]
fn zeros_of_a_type_parameter_builds_at_every_number_type() {
    let program = r"
def twice[T: Number](values: Array[T, 1]) -> Array[T, 1]:
    result = Array.zeros(len(values), T)
    for at in range(len(values)):
        result[at] = values[at] + values[at]
    return result


def blank[T: Number](values: Array[T, 1]) -> Array[T, 1]:
    result: Array[T, 1] = Array.zeros(len(values))
    return result


def main():
    print(twice(Array([1.5, 2.0])), twice(Array([1, 2, 3])), twice(Array([f32(0.5)])))
    print(blank(Array([1.5, 2.0])), blank(Array([7])), blank(Array([1j])))
";
    let expected = ["[3. 4.] [2 4 6] [1.]\n", "[0. 0.] [0] [0.+0.j]\n"];
    let (code, stdout, report) = run("comparisons-zeros", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, expected.concat());
}

/// `x in a` and `x not in a` (roadmap 1.14.25) on floats with NaN, `-0.0` and a whole number,
/// on `f32`s with a float literal, on whole numbers with a variable, a float and a `bool`, on
/// `bool`s, on complex numbers, on a row slice, a block and a transpose, and on an empty array:
/// every line is what `NumPy` 2.5.3 prints.
#[test]
fn membership_in_arrays_is_numpys() {
    let program = "\
import math


def main() -> None:
    a = Array([[1.0, 2.0], [3.0, math.nan]])
    print(2.0 in a, 2 in a, 5.0 not in a, math.nan in a, -0.0 in Array([0.0]))
    small = Array([0.1, 0.5]).astype(f32)
    print(0.1 in small, 0.5 in small)
    whole = Array([[1, 2], [3, 4]])
    x = 3
    print(x in whole, 2.5 in whole, 4.0 in whole, True in whole, 7 not in whole)
    flags = Array([False, False])
    print(True in flags, 0 in flags, False not in flags)
    print(1j in Array([1.0, 2.0]).astype(complex128), 2.0 in Array([2 + 0j]))
    print(2.0 in a[0, :], 3.0 in a[0, :], 4.0 in a[1:, :], 2.0 in a.T)
    empty = Array.zeros(0)
    print(1.0 in empty, 1.0 not in empty)
";
    let (status, printed, report) = run("array-membership", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
True True True False True
True True
True False True True True
False True False
False True
True False False True
False True
"
    );
}

/// `x in xs` on a list compares each element with `x` in the type both convert to, as `==`
/// does: a float is not truncated to a list of integers' element type (roadmap 1.9.423,
/// re-scan R37), and a number literal takes the elements' type, so `0.1` is an `f32` in a list
/// of `f32`s and `3` a `u64` in a list of `u64`s (1.9.434, R45). A value no element's type
/// can hold is not found, so `-1` is in no `list[u64]` and 2**64 - 1 in no `list[i64]`, and
/// a `bool` compares as 0 or 1 (1.9.435, R46). Before, `2.5 in [1, 2, 3]` answered `True`,
/// `0.1 in ys` `False`, and `3 in us` stopped the program past the `i64` range. Every line is
/// what Python, with `NumPy`'s number types, prints.
#[test]
fn membership_in_lists_compares_in_the_common_type() {
    let program = "\
def main() -> None:
    xs = [1, 2, 3]
    x = 2.5
    print(x in xs, 2.5 in xs, x not in xs, -0.5 in [0], 2.0 in xs)
    print([v for v in [0.5, 1.0, 2.5, 3.9] if v in xs])
    small: list[u8] = [44, 1]
    n = 300
    print(44 in small, n in small, n not in small)
    flags = [True, False]
    print(1 in flags, 2 in flags, complex(1.0, 0.0) in [1.0, 2.0])
    ys: list[f32] = [f32(0.1), f32(0.5)]
    half: u64 = 9223372036854775807
    us: list[u64] = [half + half + u64(1), u64(3)]
    print(0.1 in ys, 0.2 in ys, 3 in us, 4 in us, 0.5 not in ys)
    minus = -1
    print(minus in us, us[0] in [-1, 3], us[0] in us, us[0] in flags, us[1] in [3])
    print(300 in small, -1 in us, -1 not in small, 1000 in Array([1, 2]).astype(u8))
";
    let (status, printed, report) = run("list-membership-common-type", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
False False True False True
[1.0]
True False True
True False True
True False True False False
False False True False True
False False True False
"
    );
}

/// A 32- or 64-bit integer is compared with an `f32` in `f64`, and with a `complex64` in
/// `complex128`, so no digit of it is lost first (roadmap 1.9.2217, issue #3070): on single
/// numbers, in a chain, in tuples and lists, on arrays, an array with one number and an array
/// with missing values. Every line is what `NumPy` 2.5 prints; past 2⁵³ an `i64` is rounded to
/// `f64` first, there as here.
#[test]
fn an_integer_is_not_rounded_to_an_f32_before_it_is_compared() {
    let program = "\
def numbers(k: i32, n: i64, u: u64, f: f32, z: complex64) -> None:
    print(k == f, k != f, k < f, k <= f, k > f, k >= f)
    print(f == n, f != n, f < n, f <= n, f > n, f >= n)
    print(u == f, u > f, f <= k <= f, f < k < 16777218, k == z, z != n)
    print((k, 1) == (f, 1), (f, 1) < (k, 1), [k] == [f], [f] < [k], k in [f])


def main() -> None:
    f = f32(16777216.0)
    numbers(16777217, 16777217, 16777217, f, complex64(f))
    k = Array([16777215, 16777216, 16777217, 2147483647]).astype(i32)
    n = Array([16777217, 9007199254740993])
    row = Array([16777216.0, 16777216.0, 16777216.0, 2147483648.0]).astype(f32)
    print(k == row, k < row, row < k, row >= k)
    print(k > f, f != k, row == k[2], k[2] > row)
    print(n == f, n == 9007199254740992.0, n.astype(u64) > f)
    missing: Array[i32 | None, 1] = Array([16777217, None])
    print(missing > f, missing == row[:2])
    bytes = Array([255, 1]).astype(u8)
    print(bytes == f32(255.0), bytes < Array([255.5, 1.0]).astype(f32))
";
    let (status, printed, report) = run("integers-against-f32", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
False True False False True True
False True True True False False
False True False True False True
False True False True False
[False  True False False] [ True False False  True] [False False  True False] [ True  True False  True]
[False False  True  True] [ True False  True  True] [False False False False] [ True  True  True False]
[False False] [False  True] [ True  True]
[True None] [False None]
[ True False] [ True False]
"
    );
}

//! `Array.arange`, `Array.linspace` and `a.astype(dtype)` (roadmap 1.14.7), built and run:
//! each program prints what the same lines print in `NumPy` 2.5.3, where the values fit, and
//! arguments that give no array, or a value the new type cannot hold, panic.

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

/// Whole numbers and floats, counting up and down, empty ranges, a step that is not exact in
/// binary, both ends of `linspace`, its `num` of 0 and 1 and equal ends: every line is what
/// `numpy.arange` and `numpy.linspace` print for the same arguments.
#[test]
fn evenly_spaced_numbers_are_numpys() {
    let program = "\
def main() -> None:
    n = 4
    print(Array.arange(5))
    print(Array.arange(2, 3 * n, 3))
    print(Array.arange(10, 0, step=-3))
    print(len(Array.arange(3, 3)), len(Array.arange(5, 2)), len(Array.arange(-2)))
    print(Array.arange(0.0, 1.0, 0.25))
    print(Array.arange(2.5))
    print(Array.arange(1.0, 1.3, 0.1))
    print(Array.arange(1.0, -1.0, -0.5))
    print(len(Array.arange(0.0, -1.0)), Array.arange(0.5, 100.0, 0.1)[994])
    print(Array.linspace(0, 1, 5))
    print(Array.linspace(0.0, n, num=3, endpoint=False))
    print(Array.linspace(2.0, -1.0, 4))
    print(len(Array.linspace(1, 2)), Array.linspace(1, 2)[17])
    print(Array.linspace(0.0, 0.3, 4)[3], Array.linspace(0, 0.1, 3, endpoint=False)[2])
    print(Array.linspace(3, 7.5, 1), len(Array.linspace(0, 1, 0)), Array.linspace(4.0, 4.0, 3))
    grid = Array.linspace(0.0, 1.0, 11)
    print((grid * grid).sum())
";
    let (status, printed, errors) = run("array-ranges-spaced", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[0 1 2 3 4]
[ 2  5  8 11]
[10  7  4  1]
0 0 0
[0.   0.25 0.5  0.75]
[0. 1. 2.]
[1.  1.1 1.2 1.3]
[ 1.   0.5  0.  -0.5]
0 99.89999999999998
[0.   0.25 0.5  0.75 1.  ]
[0.         1.33333333 2.66666667]
[ 2.  1.  0. -1.]
50 1.346938775510204
0.3 0.06666666666666667
[3.] 0 [4. 4. 4.]
3.8500000000000005
"
    );
}

/// Floats to integers toward zero, integers to floats and to narrower integers, `bool`s to
/// numbers, real to complex and complex to complex, a matrix and a view of one, the same type
/// as a copy, and whole numbers past what a float holds: every line is what `NumPy`'s `astype`
/// prints.
#[test]
fn astype_converts_each_element_as_numpy_does() {
    let program = "\
def halves(values: Array[int, 1]) -> Array[f64, 1]:
    return values.astype(f64) / 2.0


def main() -> None:
    a = Array([1.9, -2.9, 3.0, 1.0e10, -0.5])
    print(a.astype(int))
    print(a.astype(f32))
    b = Array([1, 2, 300])
    print(halves(b))
    print(b.astype(dtype=i32), b.astype(u16), b.astype(float))
    print(b.astype(complex128))
    mask = b > 1
    print(mask.astype(int).sum(), mask.astype(f64), mask.astype(u8))
    grid = Array.zeros((2, 3))
    grid[1, 2] = 7.5
    grid[0, 1] = -1.25
    small = grid.astype(i16)
    print(small, small.shape)
    print(grid[:, ::2].astype(f32))
    same = b.astype(int)
    same[0] = 99
    print(b, same)
    print(Array.arange(6).astype(f32)[::2].astype(u8))
    z = Array([1.5, 2.0]).astype(complex128).astype(complex64)
    print(z)
    big = Array([16777217, -9007199254740993])
    print(big.astype(f32)[0], big.astype(f64)[1])
    print(len(Array.arange(0).astype(f64)))
";
    let (status, printed, errors) = run("array-ranges-astype", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[          1          -2           3 10000000000           0]
[ 1.9e+00 -2.9e+00  3.0e+00  1.0e+10 -5.0e-01]
[  0.5   1.  150. ]
[  1   2 300] [  1   2 300] [  1.   2. 300.]
[  1.+0.j   2.+0.j 300.+0.j]
2 [0. 1. 1.] [0 1 1]
[[ 0 -1  0]
 [ 0  0  7]] (2, 3)
[[0.  0. ]
 [0.  7.5]]
[  1   2 300] [ 99   2 300]
[0 2 4]
[1.5+0.j 2. +0.j]
1.6777216e+07 -9007199254740992.0
0
"
    );
}

/// A conversion to floats that a longer expression or a reduction reads gives what the stored
/// array would (roadmap 3.13.54): every kind of number, views, two dimensions and no elements.
#[test]
fn a_conversion_joined_with_its_reader_changes_no_number() -> io::Result<()> {
    let program = "\
from math import inf, nan


def main():
    mask = Array([True, False, True, True])
    print(mask.astype(f64).sum(), mask.astype(f32).sum(), mask.astype(f64).mean())
    wide = Array([9223372036854775807, -9223372036854775807, 9007199254740993, 16777217, 0])
    print(wide.astype(f64).sum(), wide.astype(f32).sum(), wide.astype(f64).max())
    most = Array([u64(9223372036854775807) + u64(9223372036854775807), u64(3)])
    print(most.astype(f64), most.astype(f32))
    short = Array([1.5, nan, -0.0, inf, 1e-45, 3.3]).astype(f32)
    print(1.0 / short.astype(f64)[2], short.astype(f64)[4:], short.astype(f64).sum())
    grid = Array([[1, 2, 3], [4, 5, 6]])
    print((grid.T.astype(f64) * 0.5).sum(axis=0), grid[:, 1].astype(f64).var(), grid[:, ::2].astype(f32))
    print((grid > 2).astype(f64).mean(), grid.astype(f64) @ grid.T.astype(f64))
    floats = grid.astype(f64)
    floats = floats + grid.astype(f64) * floats
    print(floats, grid)
    print(Array.zeros(0, dtype=i32).astype(f64).sum())
    bytes = Array([250, 7]).astype(u8)
    print((bytes.astype(f64) * 2.0).sum(), sum(bytes.astype(f64)), bytes.astype(int).sum())
";
    let expected = "\
3.0 3.0 0.75
9007199271518208.0 9.007199e+15 9.223372036854776e+18
[1.84467441e+19 3.00000000e+00] [1.8446744e+19 3.0000000e+00]
-inf [1.40129846e-45 3.29999995e+00] nan
[3.  7.5] 2.25 [[1. 3.]
 [4. 6.]]
0.6666666666666666 [[14. 32.]
 [32. 77.]]
[[ 2.  6. 12.]
 [20. 30. 42.]] [[1 2 3]
 [4 5 6]]
0.0
514.0 257.0 257
";
    let (code, printed, errors) = run("astype-joined", program)?;
    assert_eq!((code, printed.as_str()), (Some(0), expected), "{errors}");
    Ok(())
}

/// A step of zero, a float length that is infinite or not a number, a negative `num`, and an
/// element the new type cannot hold each panic, where `NumPy` raises an error or wraps.
#[test]
fn arguments_that_give_no_array_panic() {
    for (name, call, message) in [
        (
            "step",
            "Array.arange(0, 5, 0)",
            "panic: assertion failed: division by zero",
        ),
        (
            "endless",
            "Array.arange(0.0, 1.0, 0.0)",
            "panic: assertion failed: Maximum allowed size exceeded",
        ),
        (
            "huge",
            "Array.arange(0.0, 1.0e30)",
            "panic: assertion failed: Maximum allowed size exceeded",
        ),
        (
            "unknown",
            "Array.arange(0.0, 0.0, 0.0)",
            "panic: assertion failed: arange: cannot compute length",
        ),
        (
            "negative",
            "Array.linspace(0, 1, -2)",
            "panic: assertion failed: Number of samples must be non-negative.",
        ),
        (
            "narrow",
            "Array([1, 256]).astype(u8)",
            "panic: the value does not fit in `u8`",
        ),
        (
            "sign",
            "Array([-1.0]).astype(u32)",
            "panic: the value does not fit in `u32`",
        ),
        (
            "wide",
            "Array([3.0e9]).astype(i32)",
            "panic: the value does not fit in `i32`",
        ),
        (
            "nan",
            "Array([1.5, nan]).astype(int)",
            "panic: the value does not fit in `i64`",
        ),
    ] {
        let program = format!(
            "from math import nan\n\n\ndef main() -> None:\n    got = {call}\n    \
             print(len(got), nan)\n"
        );
        let (status, printed, errors) = run(&format!("array-ranges-{name}"), &program).unwrap();
        assert_eq!(status, Some(101), "{call}");
        assert_eq!(printed, "", "{call}");
        assert_eq!(errors.lines().next(), Some(message), "{call}");
    }
}

/// A float between -1 and 0 truncates to 0 for every unsigned type, `u64` too, as for `u8`;
/// -1.0 does not fit and panics.
#[test]
fn small_negative_floats_truncate_to_zero_in_every_unsigned_type() {
    let program = "\
def main() -> None:
    half = -0.5
    print(u64(half), u64(-0.99999), u32(half), u8(half))
    print(Array([-0.5, 2.0]).astype(u64))
    print(u64(half - 0.5))
";
    let (status, printed, errors) = run("array-ranges-unsigned", program).unwrap();
    assert_eq!(status, Some(101));
    assert_eq!(printed, "0 0 0 0\n[0 2]\n");
    assert_eq!(
        errors.lines().next(),
        Some("panic: the value does not fit in `u64`")
    );
}

/// The examples of the reference's "Ranges and conversions of arrays" print
/// what their comments say.
#[test]
fn the_reference_examples_print_what_they_say() {
    let program = "\
def main() -> None:
    print(Array.arange(5))
    print(Array.arange(10, 0, -3))
    print(Array.arange(0.0, 1.0, 0.25))
    print(Array.linspace(0, 1, 5))
    print(Array.linspace(0.0, 4.0, 3, endpoint=False))
    counts = Array([1, 2, 300])
    print(counts.astype(f64) / 2.0)
    print(Array([1.9, -2.9]).astype(int))
    print((counts > 1).astype(int))
";
    let (status, printed, errors) = run("array-ranges-reference", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[0 1 2 3 4]
[10  7  4  1]
[0.   0.25 0.5  0.75]
[0.   0.25 0.5  0.75 1.  ]
[0.         1.33333333 2.66666667]
[  0.5   1.  150. ]
[ 1 -2]
[0 1 1]
"
    );
}

/// Grids of rows and columns, of whole numbers and of floats, and of two axes in both orders;
/// `interp` at one number. Every line is what `NumPy` prints.
#[test]
fn grids_of_coordinates_are_numpys() {
    let program = r#"
def main() -> None:
    i, j = Array.indices(dimensions=(2, 3))
    print(i)
    print(j)
    y, x = Array.indices((2, 3), f64)
    print(x * 0.5 + y)
    print(((x - 1.0) ** 2 + (y - 1.0) ** 2) < 1.5)
    a, b = Array.meshgrid(Array([1.0, 2.0, 3.0]), Array([10.0, 20.0]))
    print(a)
    print(b)
    c, d = Array.meshgrid(Array([1, 2, 3]), Array([10, 20]), indexing="ij")
    print(c, d)
    r = Array([0.0, 1.0, 2.0])
    v = Array([0.0, 10.0, 40.0])
    print(Array.interp(1.5, r, v), Array.interp(r + 0.25, r, v), Array.interp(9.0, r, v, right=-1.0))
    data = Array.zeros((4, 5))
    rows, columns = Array.indices(data.shape)
    print(rows.sum(), columns.sum())
"#;
    let (status, printed, errors) = run("array-grids", program.trim_start()).unwrap();
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert_eq!(
        printed,
        "\
[[0 0 0]
 [1 1 1]]
[[0 1 2]
 [0 1 2]]
[[0.  0.5 1. ]
 [1.  1.5 2. ]]
[[False  True False]
 [ True  True  True]]
[[1. 2. 3.]
 [1. 2. 3.]]
[[10. 10. 10.]
 [20. 20. 20.]]
[[1 1]
 [2 2]
 [3 3]] [[10 20]
 [10 20]
 [10 20]]
25.0 [ 2.5 17.5 40. ] -1.0
30 40
"
    );
}

/// An order of axes `meshgrid` does not know panics with `NumPy`'s message.
#[test]
fn meshgrid_panics_on_another_indexing() {
    let program = "\
def main() -> None:
    x, y = Array.meshgrid(Array([1.0]), Array([2.0]), indexing=\"yx\")
    print(x, y)
";
    let (status, printed, errors) = run("array-meshgrid-indexing", program).unwrap();
    assert_eq!((status, printed.as_str()), (Some(101), ""));
    assert!(
        errors.contains("Valid values for `indexing` are 'xy' and 'ij'."),
        "{errors}"
    );
}

/// `Array.logspace` gives `NumPy`'s numbers between two powers, with `num`, `endpoint` and `base`,
/// from whole numbers and floats.
#[test]
fn logspace_is_even_in_the_logarithm() {
    let program = "\
def main() -> None:
    print(Array.logspace(1, 4, 4))
    print(Array.logspace(0, 3, 3, endpoint=False, base=2.0))
    print(Array.logspace(-1, 0.5, 4))
    print(Array.logspace(0.5, -1, 4))
    print(len(Array.logspace(0.0, 1.0)), len(Array.logspace(0.0, 1.0, 0)))
";
    let (status, printed, errors) = run("array-logspace", program).unwrap();
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert_eq!(
        printed,
        "\
[   10.   100.  1000. 10000.]
[1. 2. 4.]
[0.1        0.31622777 1.         3.16227766]
[3.16227766 1.         0.31622777 0.1       ]
50 0
"
    );
}

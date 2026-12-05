//! `a.argmax()`, `a.argmin()`, `a.cumsum()`, `a.cumprod()` and `Array.diff(a)` (roadmap
//! 1.14.9), built and run: the program prints what the same lines print in `NumPy` 2.5.3, and
//! the position of an extreme of no elements panics.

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

/// Floats with ties, whole numbers, NaNs, `bool`s, complex numbers, `f32`s, a running sum that
/// differs from the pairwise `sum`, empty arrays, views of a matrix and of a reversed array,
/// and `u8`s: every line is what `NumPy` prints for the same lines.
#[test]
fn positions_and_running_totals_are_numpys() {
    let program = "\
from math import nan


def main() -> None:
    a = Array([1.5, 4.0, -2.0, 4.0, -2.0])
    print(a.argmax(), a.argmin(), a.cumsum(), a.cumprod(), Array.diff(a))
    b = Array([3, 1, 2, 1])
    print(b.argmax(), b.argmin(), b.cumsum(), b.cumprod(), Array.diff(b))
    c = Array([1.0, nan, 5.0, nan])
    print(c.argmax(), c.argmin(), c.cumsum(), Array.diff(c))
    mask = b > 1
    print(mask.argmax(), mask.argmin(), mask.cumsum(), mask.cumprod())
    z = Array([1.5, 2.0]).astype(complex128)
    print(z.cumsum(), z.cumprod(), Array.diff(z))
    small = Array([0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9]).astype(f32)
    print(small.cumsum()[8], small.cumprod()[8], small.argmax(), Array.diff(small)[7])
    tenth = Array.fill(10, 0.1)
    print(tenth.cumsum()[9], tenth.sum())
    e: Array[f64, 1] = Array.zeros(0)
    print(e.cumsum(), e.cumprod(), Array.diff(e), Array.diff(Array([7])))
    grid = Array.zeros((2, 3))
    grid[1, 0] = 2.0
    grid[1, 2] = 5.0
    print(grid[1, :].argmax(), grid[:, 0].cumsum(), Array.diff(a[::2]), a[::-1].argmax())
    u = Array([1, 5, 9]).astype(u8)
    print(u.cumsum(), Array.diff(u), u.argmin())
";
    let (status, printed, errors) = run("array-walks-values", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
1 2 [1.5 5.5 3.5 7.5 5.5] [  1.5   6.  -12.  -48.   96. ] [ 2.5 -6.   6.  -6. ]
0 1 [3 4 6 7] [3 3 6 6] [-2  1 -1]
1 1 [ 1. nan nan nan] [nan nan nan]
0 1 [1 1 2 2] [1 0 0 0]
[1.5+0.j 3.5+0.j] [1.5+0.j 3. +0.j] [0.5+0.j]
4.5 0.00036288003 8 0.099999964
0.9999999999999999 1.0
[] [] [] []
2 [0. 2.] [-3.5  0. ] 1
[ 1  6 15] [4 4] 0
"
    );
}

/// `argmax` and `argmin` of an empty array panic with the message `NumPy`'s `ValueError`
/// carries.
#[test]
fn the_position_of_an_extreme_of_nothing_panics() {
    for method in ["argmax", "argmin"] {
        let program = format!(
            "def main() -> None:\n    e: Array[f64, 1] = Array.zeros(0)\n    \
             print(e.{method}())\n"
        );
        let (status, printed, errors) = run(&format!("array-walks-{method}"), &program).unwrap();
        assert_eq!(status, Some(101), "{method}");
        assert_eq!(printed, "", "{method}");
        let message = format!(
            "panic: assertion failed: len(a) > 0, \"attempt to get {method} of an empty sequence\""
        );
        assert_eq!(errors.lines().next(), Some(message.as_str()), "{method}");
    }
}

/// The example of the reference's "Positions and running totals" prints what its comments
/// say.
#[test]
fn the_reference_example_prints_what_it_says() {
    let program = "\
def main() -> None:
    flow = Array([1.5, 4.0, -2.0, 4.0])
    print(flow.argmax(), flow.argmin())
    print(flow.cumsum())
    print(flow.cumprod())
    print(Array.diff(flow))
    print((flow > 2.0).argmax())
";
    let (status, printed, errors) = run("array-walks-reference", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "1 2\n[1.5 5.5 3.5 7.5]\n[  1.5   6.  -12.  -48. ]\n[ 2.5 -6.   6. ]\n1\n"
    );
}

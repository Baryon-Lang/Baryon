//! The functions of `docs/reference/numpy-functions.md` (roadmap 1.14.47 and 1.14.63 to 1.14.66),
//! `Array.eye`, `Array.roll`, `Array.gradient` and the others: each prints what `NumPy` 2.5.5
//! prints for the same arguments, the page's examples run, and arguments that cannot be are panics
//! with `NumPy`'s messages.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Every function in every form it takes, a value a line. The expected output is `NumPy`'s, which
/// `run_numpy.py` beside the program wrote.
#[test]
fn each_function_prints_what_numpy_prints() -> io::Result<()> {
    prints(
        "numpy-functions",
        include_str!("../fixtures/numpy_functions/main.byn"),
        include_str!("../fixtures/numpy_functions/expected.txt"),
    )
}

/// `f32` numbers stay `f32` in `sign` and `sinc`, and in the functions that take any number.
#[test]
fn single_precision_is_kept() -> io::Result<()> {
    let program = "\
def main() -> None:
    a = Array([-0.5, 0.0, 2.0]).astype(f32)
    signs: Array[f32, 1] = Array.sign(a)
    waves: Array[f32, 1] = Array.sinc(a)
    moved: Array[f32, 1] = Array.roll(a, 1)
    print(signs, waves, moved, Array.sign(a[0]))
";
    prints(
        "numpy-functions-single",
        program,
        "[-1.  0.  1.] [ 6.3661975e-01  1.0000000e+00 -3.8981717e-17] [ 2.  -0.5  0. ] -1.0\n",
    )
}

/// Numbers that lie close together, which `isin` looks up in a table, and numbers far apart, which
/// it looks up in an ordered array, are found alike, and a long `convolve`, taken in pieces, adds
/// every product.
#[test]
fn long_arrays_give_what_short_ones_do() -> io::Result<()> {
    let program = "\
def main() -> None:
    a = Array.arange(10000) % 7
    near = Array.isin(a, Array([2, 5]))
    far = Array.isin(a, Array([2, 5, 1 << 62]))
    print(near.sum(), (near == far).all())
    b = Array.arange(5000)
    long = Array.convolve(b, Array([1, 2, 3]))
    print(len(long), (long[2:5000] == 6 * b[2:] - 8).all(), long[5000], long[5001])
    print((Array.correlate(b, Array([3, 2, 1]), \"full\") == long).all())
";
    prints(
        "numpy-functions-long",
        program,
        "2857 True\n5002 True 24992 14997\nTrue\n",
    )
}

/// The examples on the page print what it shows.
#[test]
fn the_examples_of_the_page_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/numpy-functions.md");
    let blocks = |fence: &str| -> Vec<&str> {
        page.split(fence)
            .skip(1)
            .filter_map(|opened| opened.split("```").next())
            .collect()
    };
    let (programs, outputs) = (blocks("```python\n"), blocks("```text\n"));
    assert_eq!((programs.len(), outputs.len()), (6, 6));
    for (index, (program, output)) in programs.iter().zip(outputs).enumerate() {
        prints(&format!("numpy-functions-example-{index}"), program, output)?;
    }
    Ok(())
}

/// What `NumPy` raises an error for is a panic with its message.
#[test]
fn arguments_that_cannot_be_panic_as_numpy_raises() -> io::Result<()> {
    panics_with(&[
        (
            "gradient-short",
            "Array.gradient(a[:1])",
            "Shape of array too small to calculate a numerical gradient, at least (edge_order + 1) \
             elements are required.",
        ),
        (
            "gradient-lengths",
            "Array.gradient(a, a[1:])",
            "when 1d, distances must match the length of the corresponding dimension",
        ),
        (
            "bincount-negative",
            "Array.bincount(Array([1, -1]))",
            "'list' argument must have no negative elements",
        ),
        (
            "tile-negative",
            "Array.tile(a, -1)",
            "negative dimensions are not allowed",
        ),
        (
            "roll-axis",
            "Array.roll(Array.eye(2), 1, 2)",
            "axis 2 is out of bounds for array of dimension 2",
        ),
        (
            "diff-negative",
            "Array.diff(a, -1)",
            "order must be non-negative but got -1",
        ),
        (
            "diff-axis",
            "Array.diff(Array.eye(2), axis=2)",
            "axis 2 is out of bounds for array of dimension 2",
        ),
        (
            "repeat-counts",
            "Array.repeat(a, Array([1, 2]))",
            "operands could not be broadcast together with shape (3,) (2,)",
        ),
        (
            "pad-negative",
            "Array.pad(a, (1, -1))",
            "index can't contain negative values",
        ),
        (
            "pad-mode",
            "Array.pad(a, 1, \"mirror\")",
            "mode 'mirror' is not supported",
        ),
        (
            "polyder-negative",
            "Array.polyder(a, -1)",
            "Order of derivative must be positive (see polyint)",
        ),
        (
            "digitize-order",
            "Array.digitize(a, Array([1.0, 3.0, 2.0]))",
            "bins must be monotonically increasing or decreasing",
        ),
        (
            "convolve-empty",
            "Array.convolve(a, a[:0])",
            "v cannot be empty",
        ),
        (
            "correlate-mode",
            "Array.correlate(a, a, \"both\")",
            "mode must be one of 'valid', 'same', or 'full' (got 'both')",
        ),
        (
            "isclose-shapes",
            "Array.isclose(a, a[1:])",
            "isclose needs two arrays of the same shape",
        ),
    ])
}

/// The same of the functions that add and leave out elements, `cross`,
/// `geomspace`, `split` and `ravel_multi_index`.
#[test]
fn elements_that_are_not_there_panic_as_numpy_raises() -> io::Result<()> {
    panics_with(&[
        (
            "insert-place",
            "Array.insert(a, 4, 1.0)",
            "index 4 is out of bounds for axis 0 with size 3",
        ),
        (
            "delete-place",
            "Array.delete(Array.eye(2), 2, axis=1)",
            "index 2 is out of bounds for axis 1 with size 2",
        ),
        (
            "cross-length",
            "Array.cross(a[:2], a)",
            "3-dimensional vectors, but they are 2 and 3 dimensional instead.",
        ),
        (
            "geomspace-zero",
            "Array.geomspace(0.0, 1.0)",
            "Geometric sequence cannot include zero",
        ),
        (
            "split-parts",
            "Array.split(a, 2)",
            "array split does not result in an equal division",
        ),
        (
            "split-none",
            "Array.array_split(a, 0)",
            "number sections must be larger than 0.",
        ),
        (
            "ravel-place",
            "Array.ravel_multi_index((2, 0), (2, 3))",
            "invalid entry in coordinates array",
        ),
    ])
}

/// Checks that a program with each `call`, of the array `a` of three numbers, panics with
/// `message`; `name` is its package's.
fn panics_with(cases: &[(&str, &str, &str)]) -> io::Result<()> {
    for (name, call, message) in cases {
        let program =
            format!("def main() -> None:\n    a = Array([1.0, 2.0, 3.0])\n    print({call})\n");
        let directory = package(name, &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert_eq!(ran.status.code(), Some(101));
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}

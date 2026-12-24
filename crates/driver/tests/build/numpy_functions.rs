//! The functions of `docs/reference/numpy-functions.md` (roadmap 1.14.47), `Array.eye`, `Array.roll`,
//! `Array.gradient` and the others: each prints what `NumPy` 2.5.5 prints for the same arguments,
//! the page's examples run, and arguments that cannot be are panics with `NumPy`'s messages.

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
    assert_eq!((programs.len(), outputs.len()), (2, 2));
    for (index, (program, output)) in programs.iter().zip(outputs).enumerate() {
        prints(&format!("numpy-functions-example-{index}"), program, output)?;
    }
    Ok(())
}

/// What `NumPy` raises an error for is a panic with its message.
#[test]
fn arguments_that_cannot_be_panic_as_numpy_raises() -> io::Result<()> {
    for (name, call, message) in [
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
            "isclose-shapes",
            "Array.isclose(a, a[1:])",
            "isclose needs two arrays of the same shape",
        ),
    ] {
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

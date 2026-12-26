//! `AstroBaryon`'s models that give several values: `&`, `Mapping`, `Identity`, `Rotation2D` and
//! `AffineTransformation2D` of `astrobaryon.modeling.models` (roadmap 4.2.7.7), against what
//! `AstroPy` 8.0.3 prints for the same program, recorded in `tests/fixtures/astrobaryon_transforms/`
//! by its `record.py`, and what a wrong use is told.

use super::examples::prints;
use super::time_columns::run;
use super::{baryon_build, package, program_command, stderr};
use std::io;

/// Transforms of one to four values, joined by every operator, called on points, lines and grids
/// and turned round by `inverse`, give `AstroPy`'s values to eleven decimals and print its text.
/// The program runs under Valgrind on Linux.
#[test]
fn transforms_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_transforms/transforms.byn");
    let (shown, _) = run("astrobaryon-transforms", program, &[], &[])?;
    assert_eq!(
        shown,
        include_str!("../fixtures/astrobaryon_transforms/transforms.txt")
    );
    Ok(())
}

/// Lines and grids longer than a block of 4,096 points, and of no points, give at each point what
/// the point alone gives.
#[test]
fn long_lines_and_grids_give_each_point_its_own_value() -> io::Result<()> {
    let program = r"
from astrobaryon.modeling.models import Mapping, Rotation2D, Scale, Shift


def main():
    sky = Shift(1.0) & Shift(-2.0) & Scale(0.5) | Rotation2D(30.0) & Scale(3.0)
    count = 10000
    x = Array([0.5 * f64(k) for k in range(count)])
    y = Array([100.0 - f64(k) for k in range(count)])
    a, b, c = sky(x, y, x)
    wrong = 0
    for k in range(count):
        p, q, r = sky(x[k], y[k], x[k])
        if a[k] != p or b[k] != q or c[k] != r:
            wrong += 1
    print(wrong, len(a))
    for shape in [(100, 100), (2, 5000), (5000, 2), (1, 10000)]:
        rows, columns = shape
        d, e, f = sky(x.copy().reshape(shape), y.copy().reshape(shape), x.copy().reshape(shape))
        wrong = 0
        for i in range(rows):
            for j in range(columns):
                k = i * columns + j
                if d[i, j] != a[k] or e[i, j] != b[k] or f[i, j] != c[k]:
                    wrong += 1
        print(wrong, d.shape)
    none = Array.zeros(0)
    g, h = Mapping((0, 0))(none)
    print(len(g), len(h))
";
    prints(
        "astrobaryon-transforms-long",
        program,
        "0 10000\n0 (100, 100)\n0 (2, 5000)\n0 (5000, 2)\n0 (1, 10000)\n0 0\n",
    )
}

/// The program `line` in a `main`, with a line of points `x`.
fn using(line: &str) -> String {
    format!(
        "from astrobaryon.modeling.models import (\n    AffineTransformation2D, Gaussian1D, \
         Identity, Mapping, Rotation2D, Shift,\n)\n\n\ndef main() -> Raises[None, RuntimeError]:\n    \
         x = Array([1.0, 2.0])\n    {line}\n"
    )
}

/// The wrong number of names for the values does not compile, and neither do models whose values
/// and inputs can be counted and do not fit, five values, or a length the call does not show.
#[test]
fn wrong_counts_do_not_compile() -> io::Result<()> {
    let cases = [
        (
            "a, b, c = Rotation2D(30.0)(x, x)",
            "cannot be unpacked into 3 names",
        ),
        (
            "t = Shift(1.0) & Shift(2.0) | Shift(3.0)",
            "`|` cannot combine `Transform2` and `Shift`",
        ),
        (
            "t = Identity(4) & Shift(1.0)",
            "`&` cannot combine `Transform4` and `Shift`",
        ),
        ("t = Mapping([0, 1])", "write a tuple: `(0, 1)`"),
        ("t = Identity(len(x))", "must be written as a literal"),
    ];
    for (k, (line, message)) in cases.iter().enumerate() {
        let directory = package(
            &format!("astrobaryon-transforms-refused-{k}"),
            &[("main.byn", &using(line))],
        )?;
        let (output, _) = baryon_build(&directory)?;
        assert!(!output.status.success(), "{line} built");
        assert!(
            stderr(&output).contains(message),
            "{line}: {}",
            stderr(&output)
        );
    }
    Ok(())
}

/// The number of inputs, a matrix's shape, an index and a missing inverse are found when the
/// program runs, with `AstroPy`'s messages where it has one.
#[test]
fn wrong_inputs_stop_the_program() -> io::Result<()> {
    let cases = [
        (
            "print((Shift(1.0) & Shift(2.0))(1.0))",
            "Missing input arguments - expected 2, got 1",
        ),
        (
            "print(Mapping((0, 0))(x, x))",
            "Too many input arguments - expected 1, got 2",
        ),
        (
            "print(Rotation2D(1.0)(x, Array([1.0])))",
            "Expected input arrays to have the same shape",
        ),
        (
            "t = Mapping((0, 0)) + Rotation2D(1.0)",
            "Both operands must match numbers of inputs and outputs",
        ),
        (
            "t = Mapping((0, 0)) | (Mapping((0, 0)) | Rotation2D(1.0))",
            "n_outputs for the left-hand model must match n_inputs for the right-hand model.",
        ),
        (
            "t = Mapping((2,), n_inputs=2)",
            "an index names no input of the model",
        ),
        (
            "t = AffineTransformation2D(Array([[1.0, 2.0]]))",
            "Expected transformation matrix to be a 2x2 array",
        ),
        (
            "t = AffineTransformation2D(Array([[1.0, 2.0], [2.0, 4.0]])).inverse",
            "RuntimeError: Transformation matrix is singular; AffineTransformation2D model does not \
             have an inverse",
        ),
        (
            "t = (Gaussian1D() & Shift(1.0)).inverse",
            "RuntimeError: No analytical or user-supplied inverse transform has been implemented",
        ),
        (
            "t = Mapping((0, 2, 0)).inverse",
            "RuntimeError: Mappings such as (0, 2, 0) that drop one or more of their inputs are not \
             invertible at this time.",
        ),
        (
            "t = Mapping((0, 0)).inverse",
            "RuntimeError: inverse needs as many inputs as outputs, 2, not 1",
        ),
    ];
    for (k, (line, message)) in cases.iter().enumerate() {
        let directory = package(
            &format!("astrobaryon-transforms-stopped-{k}"),
            &[("main.byn", &using(line))],
        )?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{line}: {}", stderr(&output));
        let ran = program_command(&executable).output()?;
        assert!(!ran.status.success(), "{line} went on");
        let report = stderr(&ran);
        assert!(report.contains(message), "{line}: {report}");
    }
    Ok(())
}

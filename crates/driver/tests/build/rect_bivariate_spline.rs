//! End-to-end build and execution tests for `RectBivariateSpline` (roadmap 3.21.7):
//! FITPACK `regrid` / `fpgrre` (`s = 0`) and `fpbisp` / `pardtc` / `dblint` give `SciPy`
//! 1.18.1's bits for values, derivatives, overloaded `ev`, `bbox`, clamping, and double
//! integrals, and panic with `SciPy`'s messages on invalid inputs.
//!
//! Also includes the worked usage example matching `docs/reference/fitpack-splines.md`.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Baryon program exercising `RectBivariateSpline` across degrees, `bbox`, `__call__`,
/// overloaded `ev` (scalar, 1-D, 2-D, broadcasting, empty), clamping, accessors, and `integral`.
const PROGRAM: &str = r"from interpolate import RectBivariateSpline


def main():
    x = Array([0.0, 0.5, 1.3, 2.1, 3.0, 4.0])
    y = Array([0.0, 0.8, 1.9, 3.1, 4.2, 5.0])
    z: Array[f64, 2] = Array.zeros((6, 6))
    for i in range(6):
        for j in range(6):
            xi = x[i]
            yj = y[j]
            z[i, j] = (
                1.0 / (1.0 + 0.25 * xi * xi + 0.125 * yj * yj)
                + 0.01 * xi * xi * xi * xi * yj
                - 0.1 * xi * yj
            )

    rbs = RectBivariateSpline(x, y, z)
    tx, ty = rbs.get_knots()
    c = rbs.get_coeffs()
    print(rbs.degrees[0], rbs.degrees[1], len(tx), len(ty), len(c), rbs.get_residual())
    print(
        rbs(1.2, 2.3),
        rbs(1.2, 2.3, dx=1, dy=1),
        rbs(1.2, 2.3, dx=0, dy=2, grid=False),
    )
    print(rbs.ev(1.2, 2.3), rbs.ev(1.2, 2.3, dx=1, dy=0))

    ev1 = rbs.ev(Array([0.5, 2.5]), Array([1.0, 3.5]))
    print(ev1[0], ev1[1])
    ev1b = rbs.ev(Array([1.2]), Array([0.5, 2.5, 4.5]))
    print(ev1b[0], ev1b[1], ev1b[2])
    ev2 = rbs.ev(Array([[0.4], [2.4]]), Array([[0.9, 3.6]]))
    print(ev2.shape[0], ev2.shape[1], ev2[0, 0], ev2[0, 1], ev2[1, 0], ev2[1, 1])

    empty1: Array[f64, 1] = Array.zeros(0)
    empty_1d_len = len(rbs.ev(empty1, Array([1.0]), dx=9))
    empty_2d_cols = rbs.ev(Array.zeros((0, 1)), Array.zeros((1, 3))).shape[1]
    print(empty_1d_len, empty_2d_cols)

    r11 = RectBivariateSpline(x, y, z, kx=1, ky=1)
    print(r11(1.2, 2.3), r11(-2.0, 8.0))

    r52 = RectBivariateSpline(x, y, z, bbox=[-1.0, 5.0, -1.0, 6.0], kx=5, ky=2)
    print(r52(-0.5, -0.5), r52(-3.0, -3.0), r52(1.2, 2.3, dx=4, dy=1))

    print(
        rbs.integral(0.5, 3.0, 1.0, 4.0),
        rbs.integral(3.0, 0.5, 1.0, 4.0),
        rbs.integral(1.0, 1.0, 1.0, 4.0),
    )
";

/// Expected output matching `SciPy` 1.18.1 for [`PROGRAM`].
const EXPECTED: &str = "\
3 3 10 10 36 0.0
0.26621629599475444 0.05477791563126281 0.015942751583430042
0.26621629599475444 -0.2115217423253889
0.7929916322992148 0.7304914220684705
0.6693675209691368 0.21866839041968308 -0.19073276098400566
2 2 0.8410046717532801 0.23414511616850747 0.4746795810379776 0.5718188539612402
0 3
0.2775983625367944 0.24242424242424243
0.8357101872223535 0.24637685158779263 0.3519529580086552
3.3456762125327555 -3.3456762125327555 0.0
";

/// `RectBivariateSpline` compiles, runs, and prints `SciPy`'s exact values across fits,
/// overloads, clamping, derivatives, and integrals.
#[test]
fn rect_bivariate_spline_matches_scipy() {
    prints("rect-bivariate-spline", PROGRAM, EXPECTED).unwrap();
}

/// Single program dispatching invalid-input panic checks by `argv[1]`.
const PANICS_PROGRAM: &str = r#"from sys import argv
from interpolate import RectBivariateSpline


def main():
    case = argv[1].copy()
    x = Array([0.0, 1.0, 2.0, 3.0])
    z = Array.zeros((4, 4))
    rbs = RectBivariateSpline(x, x, z)
    if case == "x_dup":
        print(RectBivariateSpline(Array([0.0, 1.0, 1.0, 2.0]), x, z).fp)
    elif case == "y_dec":
        print(RectBivariateSpline(x, Array([0.0, 2.0, 1.0, 3.0]), z).fp)
    elif case == "z_rows":
        print(RectBivariateSpline(x, x, Array.zeros((5, 4))).fp)
    elif case == "z_cols":
        print(RectBivariateSpline(x, x, Array.zeros((4, 5))).fp)
    elif case == "bbox_len":
        print(RectBivariateSpline(x, x, z, bbox=[0.0, 3.0]).fp)
    elif case == "s_neg":
        print(RectBivariateSpline(x, x, z, s=-0.1).fp)
    elif case == "s_pos":
        print(RectBivariateSpline(x, x, z, s=0.5).fp)
    elif case == "mx_kx":
        print(RectBivariateSpline(Array([0.0, 1.0, 2.0]), x, Array.zeros((3, 4)), kx=3).fp)
    elif case == "my_ky":
        print(RectBivariateSpline(x, Array([0.0, 1.0, 2.0]), Array.zeros((4, 3)), ky=3).fp)
    elif case == "kx_0":
        print(RectBivariateSpline(x, x, z, kx=0).fp)
    elif case == "bbox_in":
        print(RectBivariateSpline(x, x, z, bbox=[0.5, 3.0, 0.0, 3.0]).fp)
    elif case == "dx_call":
        print(rbs(1.0, 1.0, dx=3, dy=0))
    elif case == "dy_ev":
        print(rbs.ev(1.0, 1.0, dx=0, dy=3))
    elif case == "ev_bcast":
        print(len(rbs.ev(Array([1.0, 2.0]), Array([0.0, 1.0, 2.0]))))
    else:
        assert False, f"unknown case {case}"
"#;

/// Invalid constructor arguments, invalid derivative orders, `s > 0`, and non-broadcastable
/// evaluation shapes panic with status 101 and expected diagnostic messages.
#[test]
fn invalid_inputs_panic_with_expected_messages() {
    let cases = [
        ("x_dup", "x must be strictly increasing"),
        ("y_dec", "y must be strictly increasing"),
        (
            "z_rows",
            "x dimension of z must have same number of elements as x",
        ),
        (
            "z_cols",
            "y dimension of z must have same number of elements as y",
        ),
        ("bbox_len", "bbox shape should be (4,)"),
        ("s_neg", "s should be s >= 0.0"),
        ("s_pos", "smoothing s > 0 is not built yet"),
        ("mx_kx", "mx must be > kx"),
        ("my_ky", "my must be > ky"),
        ("kx_0", "Error on entry, no approximation returned."),
        ("bbox_in", "Error on entry, no approximation returned."),
        ("dx_call", "Error code returned by parder: 10"),
        ("dy_ev", "Error code returned by pardeu: 10"),
        (
            "ev_bcast",
            "shape mismatch: objects cannot be broadcast to a single shape.",
        ),
    ];

    let dir = package("rect-bivariate-panics", &[("main.byn", PANICS_PROGRAM)]).unwrap();
    let (built, executable) = baryon_build(&dir).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    for &(case, needle) in &cases {
        let run = Command::new(&executable).arg(case).output().unwrap();
        let report = panic_report(&run);
        assert_eq!(run.status.code(), Some(101), "{case}: {report}");
        assert!(
            report.contains(needle),
            "{case}: expected `{needle}` in `{report}`"
        );
    }
}

/// The worked example in `docs/reference/fitpack-splines.md` compiles, runs, and prints
/// `SciPy`'s exact output.
#[test]
fn doc_worked_example_matches_scipy() {
    let example = r#"from math import cos, sin
from interpolate import RectBivariateSpline


def main():
    x = Array([0.0, 0.5, 1.3, 2.1, 3.0, 4.0])
    y = Array([0.0, 0.8, 1.9, 3.1, 4.2, 5.0])
    z: Array[f64, 2] = Array.zeros((6, 6))
    for i in range(6):
        for j in range(6):
            z[i, j] = sin(x[i]) * cos(0.5 * y[j]) + 0.2 * x[i] * y[j]
    rbs = RectBivariateSpline(x, y, z)
    print(f"z(1.2, 2.3) = {rbs(1.2, 2.3):.6f}, dz/dy = {rbs(1.2, 2.3, dx=0, dy=1):.6f}")
    slice_vals = rbs.ev(Array([1.2]), Array([0.5, 2.5, 4.5]))
    print(slice_vals[0], slice_vals[1], slice_vals[2])
    print(f"integral = {rbs.integral(0.5, 3.0, 1.0, 4.0):.6f}")
"#;
    let expected = "\
z(1.2, 2.3) = 0.932554, dz/dy = -0.185538
1.023347433267367 0.8936905238331205 0.49443906523300035
integral = 8.165533
";
    prints("rect-bivariate-doc-example", example, expected).unwrap();
}

/// A spline read at every point of a large grid, whose rows the cores share and whose terms are
/// added to many points at once, has the bits it has at each point alone (roadmap 3.21.15).
#[test]
fn a_large_grid_has_the_bits_of_its_points() -> io::Result<()> {
    let program = r#"
from interpolate import RectBivariateSpline


def axis(count: int, last: f64) -> Array[f64, 1]:
    return Array([f64(k) * last / f64(count - 1) for k in range(count)])


def main() -> Raises[None, ValueError]:
    values = Array([f64(k * 7919 % 10007) / 100.0 for k in range(140)]).reshape(10, 14).copy()
    for kx, ky in [(3, 3), (1, 2), (5, 3)]:
        spline = RectBivariateSpline(axis(10, 9.0), axis(14, 13.0), values, kx=kx, ky=ky)
        x = axis(131, 9.5)
        y = axis(257, 13.5)
        grid = spline(x, y)
        other = 0
        for i in range(131):
            for j in range(257):
                one = spline(x[i : i + 1], y[j : j + 1])
                other += int(one[0, 0] != grid[i, j])
        print(kx, ky, other)
"#;
    let directory = package("rect-bivariate-large", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "3 3 0\n1 2 0\n5 3 0\n",
        "{run:?}"
    );
    Ok(())
}

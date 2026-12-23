//! Empty input, extreme scales and damaged shapes, checked against `SciPy` 1.18.1, `NumPy` 2.5,
//! Python, `AstroPy`, `netCDF4` and `h5py`: least squares, the singular value decomposition,
//! splines, image filters, printing and array files (roadmap 1.9.1310 to 1.9.1319).

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns its exit code and panic report.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    Ok((run.status.code(), panic_report(&run)))
}

/// An image with no pixels reads `cval` at every point, mode and order, prefiltered or not
/// (roadmap 1.9.1310, issue #1862): the padding for "nearest" and "grid-constant" gave it
/// pixels of 0, which `map_coordinates` and `affine_transform` then read.
#[test]
fn an_empty_image_reads_cval() {
    prints(
        "ndimage-empty-image",
        r#"from ndimage import affine_transform, map_coordinates


def main() -> Raises[None, RuntimeError]:
    points = Array([[0.5, -2.0], [0.5, 1.0]])
    for wide in [False, True]:
        empty: Array[f64, 2] = Array.zeros((0, 3))
        if wide:
            empty = Array.zeros((3, 0))
        for mode in ["constant", "grid-constant", "nearest", "reflect", "wrap"]:
            one = map_coordinates(empty, points, order=3, mode=mode, cval=-7.0)
            two = map_coordinates(empty, points, mode=mode, cval=-7.0, prefilter=False)
            three = affine_transform(
                empty, Array([1.0, 1.0]), 0.0, output_shape=(1, 2), mode=mode, cval=-7.0,
            )
            print(mode, one, two, three)
"#,
        &"constant [-7. -7.] [-7. -7.] [[-7. -7.]]\n\
          grid-constant [-7. -7.] [-7. -7.] [[-7. -7.]]\n\
          nearest [-7. -7.] [-7. -7.] [[-7. -7.]]\n\
          reflect [-7. -7.] [-7. -7.] [[-7. -7.]]\n\
          wrap [-7. -7.] [-7. -7.] [[-7. -7.]]\n"
            .repeat(2),
    )
    .unwrap();
}

/// `gaussian_filter1d` with a `sigma` of 0, or one whose square is 0, raises where `SciPy`
/// divides by zero (roadmap 1.9.1311, issue #1863); it gave NaN. The two-axis filter leaves the
/// image as it is, as `SciPy`'s does.
#[test]
fn a_gaussian_of_no_width_raises() {
    prints(
        "ndimage-zero-sigma",
        r"from ndimage import gaussian_filter, gaussian_filter1d


def main() -> Raises[None, RuntimeError | ValueError]:
    line = Array([1.0, 2.0, 3.0])
    for sigma in [0.0, -0.0, 1e-170, 1e-20]:
        try:
            print(gaussian_filter1d(line, sigma, radius=2))
        except ValueError as error:
            print(error.message)
    image = Array([[1.0, 2.0], [3.0, 4.0]])
    try:
        print(gaussian_filter1d(image, 0.0, axis=0))
    except ValueError as error:
        print(error.message)
    print(gaussian_filter(image, 0.0))
",
        "float division by zero\nfloat division by zero\nfloat division by zero\n[1. 2. 3.]\n\
         float division by zero\n[[1. 2.]\n [3. 4.]]\n",
    )
    .unwrap();
}

/// `least_squares(method="lm")` of no parameters is refused with status -1 and no counted call,
/// as MINPACK refuses it (roadmap 1.9.1312, issue #1864); it reported success. Bounds of 1e160 to
/// 1e308 fit as in `SciPy` (roadmap 1.9.1313, issue #1865): the SVD never rotated two columns
/// of lengths 1e150 apart and gave up, and a trial point whose cost overflowed raised instead of
/// being refused. A singular value of 1e62 converges under a robust loss (roadmap 1.9.1314,
/// issue #1866): the secular derivative underflowed to 0 and the fit stayed at its start.
#[test]
fn fits_at_the_edges_end_as_in_scipy() {
    prints(
        "least-squares-scipy-edges",
        r#"from optimize import least_squares


def none(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array.zeros(0)


def two(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1.0, 2.0])


def rosen(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([10.0 * (x[1] - x[0] * x[0]), 1.0 - x[0]])


def scaled(x: Array[f64, 1], scale: f64) -> Array[f64, 1]:
    return Array([x[0] - 1.0, scale * (x[1] - 2.0), x[0] + x[1]])


def main() -> Raises[None, ValueError]:
    empty = least_squares(none, Array.zeros(0), method="lm")
    print(empty.status, empty.success, empty.nfev, empty.cost, empty.message)
    fit = least_squares(two, Array.zeros(0), method="lm")
    print(fit.status, fit.success, fit.nfev, fit.cost)
    for bound in [1.0e10, 1.0e200]:
        fit = least_squares(
            rosen, Array([0.0, 0.0]), bounds=(Array([-bound, -bound]), Array([bound, bound])),
        )
        print(fit.success, abs(fit.x[0] - 1.0) < 1e-6, abs(fit.x[1] - 1.0) < 1e-6)
    for bound in [1.0e300, 1.0e308]:
        fit = least_squares(
            rosen, Array([0.0, 0.0]), bounds=(Array([-bound, -bound]), Array([bound, bound])),
        )
        print(fit.status, fit.success, fit.cost, fit.x)
    for scale in [1.0e50, 1.0e62, 1.0e80]:
        arctan = least_squares(scaled, Array([0.0, 1.0]), args=(scale,), loss="arctan")
        cauchy = least_squares(scaled, Array([0.0, 1.0]), args=(scale,), loss="cauchy")
        print(arctan.success, arctan.cost < 1.44, cauchy.success, cauchy.cost < 1.0987)
"#,
        "-1 False 0 0.0 Improper input parameters status returned from `leastsq`\n\
         -1 False 0 2.5\nTrue True True\nTrue True True\n3 True 0.5 [0. 0.]\n3 True 0.5 [0. 0.]\n\
         True True True True\nTrue True True True\nTrue True True True\n",
    )
    .unwrap();
}

/// `svd` of matrices whose columns differ in length by up to 1e300 converges and multiplies back
/// to the matrix (roadmap 1.9.1313, issue #1865): many such matrices ran out of sweeps.
#[test]
fn columns_of_very_different_lengths_have_an_svd() {
    prints(
        "svd-graded-columns",
        r"from linalg import LinAlgError, svd
from random import Philox


def main() -> Raises[None, LinAlgError]:
    draws = Philox(4)
    worst = 0.0
    for trial in range(200):
        a: Array[f64, 2] = Array.zeros((5, 3))
        largest = 0.0
        for j in range(3):
            size = 10.0 ** (-300.0 * draws.uniform())
            for i in range(5):
                a[i, j] = size * (draws.uniform() - 0.5)
                largest = max(largest, abs(a[i, j]))
        u, s, vh = svd(a, False)
        for i in range(5):
            for j in range(3):
                total = 0.0
                for k in range(3):
                    total += u[i, k] * s[k] * vh[k, j]
                worst = max(worst, abs(total - a[i, j]) / largest)
        for p in range(3):
            for q in range(3):
                total = 0.0
                for i in range(5):
                    total += u[i, p] * u[i, q]
                worst = max(worst, abs(total - (1.0 if p == q else 0.0)))
    print(worst < 1e-14)
",
        "True\n",
    )
    .unwrap();
}

/// Residuals that change length during a `method="lm"` fit stop the program with `SciPy`'s
/// message (roadmap 1.9.1316, issue #1868): a longer array was cut to the first length without a
/// word and the fit reported success, and a shorter one was read past its end.
#[test]
fn residuals_that_change_length_panic() {
    for (name, condition, other) in [
        ("lm-shorter", "x[0] > 0.0", "1.0"),
        ("lm-longer", "x[0] > 0.0", "1.0, 2.0, 3.0"),
        ("lm-longer-trial", "x[0] < -0.1", "1.0, 2.0, 3.0"),
    ] {
        let program = format!(
            "from optimize import least_squares


def residuals(x: Array[f64, 1]) -> Array[f64, 1]:
    if {condition}:
        return Array([{other}])
    return Array([x[0] - 1.0, x[0] + 2.0])


def main() -> Raises[None, ValueError]:
    fit = least_squares(residuals, Array([0.0]), method=\"lm\")
    print(fit.status)
"
        );
        let (code, report) = run(name, &program).unwrap();
        assert_eq!(code, Some(101));
        let message = "The array returned by a function changed size between calls";
        assert!(report.contains(message), "{report}");
    }
}

/// `make_interp_spline` of points without values panics with `SciPy`'s message (roadmap
/// 1.9.1315, issue #1867), not on an index into the empty array.
#[test]
fn a_spline_of_no_values_names_the_shapes() {
    for (name, boundary) in [
        ("spline-no-values", ""),
        ("spline-periodic", ", bc_type=\"periodic\""),
    ] {
        let program = format!(
            "from interpolate import make_interp_spline


def main():
    spline = make_interp_spline(Array([0.0, 1.0, 2.0, 3.0]), Array.zeros(0), 3{boundary})
    print(spline(0.0))
"
        );
        let (code, report) = run(name, &program).unwrap();
        assert_eq!(code, Some(101));
        assert!(report.contains("Shapes of x ("), "{report}");
    }
}

/// An empty array whose other axes multiply past an `i64` raises, as the readers `AstroPy`,
/// `netCDF4` and `h5py` do (roadmap 1.9.1319, issue #1873): its size of 0 was accepted, and
/// copying it looped 2^64 times. A selection that picks less of the long axes reads as empty.
#[test]
fn an_empty_array_with_huge_axes_raises() {
    let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/empty_axes");
    prints(
        "empty-array-huge-axes",
        &format!(
            r#"import fits
import h5by
import netCDF4


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    try:
        image: Array[i16, 3] = fits.getdata("{fixtures}/image.fits", ext=0)
        print(image.shape)
    except OSError as error:
        print(error.strerror)
    with netCDF4.Dataset("{fixtures}/variable.nc", "r") as data:
        try:
            whole: Array[i16, 3] = data.variables["v"][:]
            print(whole.shape)
        except OSError as error:
            print(error.strerror)
        part: Array[i16, 3] = data.variables["v"][:, :2, :3]
        print(part.shape)
    with h5by.File("{fixtures}/dataset.h5", "r") as file:
        try:
            every: Array[i16, 3] = file["d"][...]
            print(every.shape)
        except OSError as error:
            print(error.strerror)
        some: Array[i16, 3] = file["d"][:, :2, :3]
        print(some.shape)
"#
        ),
        "HDU 0 of the FITS file holds an image larger than memory can hold\n\
         the values picked of the NetCDF variable v are more than an array can hold\n(0, 2, 3)\n\
         the HDF5 dataset /d picks more values than an array can hold\n(0, 2, 3)\n",
    )
    .unwrap();
}

/// Numbers beside a longer one in scientific notation are filled with their exact digits, as
/// `NumPy` prints them (roadmap 1.9.1318, issue #1872), not with zeros; and `#` puts no point
/// after a percentage that overflows to `inf`, as in Python (roadmap 1.9.1317, issue #1871).
#[test]
fn numbers_are_written_with_their_exact_digits() {
    prints(
        "exact-digits",
        r#"def main():
    print(Array([5e-324, 1.7976931348623157e308]))
    print(Array([5e-324, 1.0]))
    print(Array([8.7623e-320, -1.0 / 3.0]))
    print(Array([f32(1.4e-45), f32(1.2345678e20)]))
    print(Array([f32(1.0190432e-18), f32(2.61e-32)]))
    print(f"{1e307:#.0%} {-1e307:#.0%} {1e307:.0%} {1.5:#.0%} {1e307:#.2%}")
"#,
        "[4.94065646e-324 1.79769313e+308]\n[5.e-324 1.e+000]\n\
         [ 8.76225423e-320 -3.33333333e-001]\n[1.4012985e-45 1.2345678e+20]\n\
         [1.0190432e-18 2.6100001e-32]\ninf% -inf% inf% 150.% inf%\n",
    )
    .unwrap();
}

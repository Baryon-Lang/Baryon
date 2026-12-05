//! `interpolate`'s `UnivariateSpline`, `InterpolatedUnivariateSpline` and `LSQUnivariateSpline`
//! (roadmap 3.21.4), built and run. [`FITS`] fits a smoothing spline with the default `s` and
//! then `s = 0.5`, a weighted one of degree 4 on a wider `bbox` with `ext=3`, an interpolating
//! quintic with `ext=1`, and a least-squares spline on given knots, then smooths it. Every number
//! is `SciPy` 1.18.1's to the last bit; the expected lines were printed by this script:
//!
//! ```text
//! import numpy as np
//! from scipy.interpolate import UnivariateSpline, InterpolatedUnivariateSpline, LSQUnivariateSpline
//! r = lambda v: repr(float(v))
//! n = 30
//! i = np.arange(n)
//! x = 0.3 * i + 0.01 * ((i * 7) % 5)
//! y = x * (x - 4.0) * (x - 8.0) / 10.0 + 0.3 * ((i * 13) % 7 - 3) / 3.0
//! w = 1.0 + 0.5 * ((i * 3) % 4) / 3.0
//! spl = UnivariateSpline(x, y)
//! print("default", r(spl(1.33)), r(spl(1.33, 1)), r(spl.get_residual()), *map(r, spl.get_knots()))
//! spl.set_smoothing_factor(0.5)
//! print("s=0.5", r(spl(1.33)), r(spl.get_residual()), len(spl.get_knots()), r(spl.get_coeffs()[0]))
//! weighted = UnivariateSpline(x, y, w, [-0.5, 9.5], 4, 2.0, 3)
//! print("weighted", r(weighted(4.4)), r(weighted(-1.0)), r(weighted(-1.0, 0, 0)), r(weighted.integral(-2.0, 3.0)))
//! ius = InterpolatedUnivariateSpline(x, y, k=5, ext=1)
//! print("interpolating", r(ius(1.33)), r(ius(x[11])), r(y[11]), r(ius(9.5)), len(ius.get_coeffs()))
//! lsq = LSQUnivariateSpline(x, y, [2.0, 4.5, 6.0], w)
//! print("lsq", r(lsq(1.33)), r(lsq.get_residual()), *map(r, lsq.get_coeffs()))
//! lsq.set_smoothing_factor(1.5)
//! print("lsq smoothed", r(lsq(1.33)), r(lsq.get_residual()), len(lsq.get_knots()))
//! ```

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const FITS: &str = "\
from interpolate import InterpolatedUnivariateSpline, LSQUnivariateSpline, UnivariateSpline


def main():
    # Thirty points of a noisy cubic, the noise a fixed pattern so the test is deterministic.
    # Only `+`, `-`, `*` and `/`, which round alike everywhere.
    n = 30
    x: Array[f64, 1] = Array.zeros(n)
    y: Array[f64, 1] = Array.zeros(n)
    w: Array[f64, 1] = Array.zeros(n)
    for i in range(n):
        x[i] = 0.3 * f64(i) + 0.01 * f64((i * 7) % 5)
        y[i] = x[i] * (x[i] - 4.0) * (x[i] - 8.0) / 10.0 + 0.3 * f64((i * 13) % 7 - 3) / 3.0
        w[i] = 1.0 + 0.5 * f64((i * 3) % 4) / 3.0
    spl = UnivariateSpline(x, y)
    knots = spl.get_knots()
    print(
        f\"default {spl(1.33)} {spl(1.33, 1)} {spl.get_residual()} {knots[0]} \"
        + f\"{knots[len(knots) - 1]}\"
    )
    spl.set_smoothing_factor(0.5)
    print(
        f\"s=0.5 {spl(1.33)} {spl.get_residual()} {len(spl.get_knots())} {spl.get_coeffs()[0]}\"
    )
    weighted = UnivariateSpline(x, y, w, [-0.5, 9.5], 4, 2.0, 3)
    print(
        f\"weighted {weighted(4.4)} {weighted(-1.0)} {weighted(-1.0, 0, 0)} \"
        + f\"{weighted.integral(-2.0, 3.0)}\"
    )
    ius = InterpolatedUnivariateSpline(x, y, k=5, ext=1)
    print(
        f\"interpolating {ius(1.33)} {ius(x[11])} {y[11]} {ius(9.5)} {len(ius.get_coeffs())}\"
    )
    lsq = LSQUnivariateSpline(x, y, Array([2.0, 4.5, 6.0]), w)
    line = f\"lsq {lsq(1.33)} {lsq.get_residual()}\"
    coefficients = lsq.get_coeffs()
    for i in range(len(coefficients)):
        line += f\" {coefficients[i]}\"
    print(line)
    lsq.set_smoothing_factor(1.5)
    print(f\"lsq smoothed {lsq(1.33)} {lsq.get_residual()} {len(lsq.get_knots())}\")
";

/// [`FITS`] prints what `SciPy` prints.
#[test]
fn univariate_splines_give_scipys_bits() {
    let expected = concat!(
        "default 2.3819811361364662 0.5388151103739025 1.296908416404183 0.0 8.729999999999999\n",
        "s=0.5 2.2558390312377057 0.5000074899925708 11 -0.26212002714463045\n",
        "weighted -0.6396997400926112 -1.6599327534290342 -4.092588892631723 5.3407667290031755\n",
        "interpolating 2.3204622431757356 1.0565568000000005 1.0565568000000003 0.0 30\n",
        "lsq 2.425219758727488 1.9449775949625925 0.03246977684640388 2.322620858461406 3.1892188603551106 -0.4527383816661438 -3.3511303882383516 -1.7882031285544298 3.1538370223745025\n",
        "lsq smoothed 2.3491265099471996 1.5000657350617528 9\n",
    );
    prints("interpolate-univariate", FITS, expected).unwrap();
}

/// Input that does not fit panics with `SciPy`'s message, where `SciPy` raises `ValueError`, and
/// with the first line of `SciPy`'s warning where `FITPACK` rejects the input and `SciPy` only
/// warns: each line is a statement of `main` and the report it stops with.
const BAD_INPUT: [(&str, &str); 15] = [
    (
        "print(UnivariateSpline(Array([0.0, 2.0, 1.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]))(1.0))",
        "panic: assertion failed: x[i + 1] - x[i] >= 0.0, \"x must be increasing if s > 0\"\n  \
         --> <std>/interpolate_univariate.byn:185:13\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 1.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]), s=0.0)(1.0))",
        "panic: assertion failed: x[i + 1] - x[i] > 0.0, \"x must be strictly increasing if s = 0\"\n  \
         --> <std>/interpolate_univariate.byn:188:13\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0]))(1.0))",
        "panic: assertion failed: len(x) == len(y), \"x and y should have a same length\"\n  \
         --> <std>/interpolate_univariate.byn:189:5\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]), Array([1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]))(1.0))",
        "panic: assertion failed: len(x) == len(w), \"x, y, and w should have a same length\"\n  \
         --> <std>/interpolate_univariate.byn:191:9\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]), bbox=[0.0])(1.0))",
        "panic: assertion failed: len(bbox) == 0 or len(bbox) == 2, \"bbox shape should be (2,)\"\n  \
         --> <std>/interpolate_univariate.byn:192:5\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]), k=6)(1.0))",
        "panic: assertion failed: 1 <= k and k <= 5, \"k should be 1 <= k <= 5\"\n  \
         --> <std>/interpolate_univariate.byn:193:5\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]), s=-1.0)(1.0))",
        "panic: assertion failed: s >= 0.0, \"s should be s >= 0.0\"\n  \
         --> <std>/interpolate_univariate.byn:195:9\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]), ext=4)(1.0))",
        "panic: assertion failed: 0 <= ext and ext <= 3, f\"Unknown extrapolation mode {ext}.\"\n  \
         --> <std>/interpolate_univariate.byn:196:5\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, math.nan, 1.0, 3.0, 2.0, 1.0, 0.0]), check_finite=True)(1.0))",
        "panic: assertion failed: finite, \"x and y array must not contain NaNs or infs.\"\n  \
         --> <std>/interpolate_univariate.byn:182:9\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 2.0]), Array([1.0, 2.0, 0.0]))(1.0))",
        "panic: assertion failed: len(x) > k, \"m must be > k\"\n  \
         --> <std>/interpolate_univariate.byn:126:5\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]), bbox=[0.5, 7.0])(1.0))",
        "panic: assertion failed: ier != 10, \"Error on entry, no approximation returned.\"\n  \
         --> <std>/interpolate_univariate.byn:134:5\n",
    ),
    (
        "print(InterpolatedUnivariateSpline(Array([0.0, 1.0, 1.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]))(1.0))",
        "panic: assertion failed: x[i + 1] - x[i] > 0.0, \"x must be strictly increasing\"\n  \
         --> <std>/interpolate_univariate.byn:299:13\n",
    ),
    (
        "print(LSQUnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]), Array([4.0, 3.0]))(1.0))",
        "panic: assertion failed: step > 0.0, \"Interior knots t must satisfy Schoenberg-Whitney conditions\"\n  \
         --> <std>/interpolate_univariate.byn:367:13\n",
    ),
    (
        "print(LSQUnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]), Array([0.5, 0.6]))(1.0))",
        "panic: assertion failed: checked == 0, \"The input parameters have been rejected by fpchec.\"\n  \
         --> <std>/interpolate_univariate.byn:369:9\n",
    ),
    (
        "print(UnivariateSpline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0]))(1.0, 0, 5))",
        "panic: assertion failed: 0 <= ext and ext <= 3, f\"Unknown extrapolation mode {ext}.\"\n  \
         --> <std>/interpolate_univariate.byn:61:13\n",
    ),
];

/// Each line of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn input_that_does_not_fit_panics() {
    for (index, (statement, report)) in BAD_INPUT.iter().enumerate() {
        let program = format!(
            "import math\nfrom interpolate import InterpolatedUnivariateSpline, LSQUnivariateSpline, \
             UnivariateSpline\n\n\ndef main():\n    {statement}\n"
        );
        let name = format!("univariate-panic-{index}");
        let directory = package(&name, &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{statement}");
        assert_eq!(panic_report(&run), *report, "{statement}");
    }
}

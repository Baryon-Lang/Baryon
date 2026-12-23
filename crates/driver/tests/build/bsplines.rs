//! `interpolate`'s `BSpline` and `make_interp_spline` (roadmap 3.21.3), built and run.
//! [`BSPLINES`] calls a cubic `BSpline` inside and outside its knots, with derivatives of every
//! order, an antiderivative and integrals with and without extrapolation; then builds
//! `make_interp_spline` of degrees 0 to 5, clamped, natural and on given knots, all compared
//! with `SciPy` 1.18.1 to the last bit. Periodic splines, whose coefficients `SciPy` finds through
//! `OpenBLAS`'s matrix products, are compared to 12 decimals, as are the four-degree periodic
//! spline on three points, which takes the full-matrix path. The expected lines were printed by
//! this script:
//!
//! ```text
//! import numpy as np
//! from scipy.interpolate import BSpline, make_interp_spline
//! r = lambda v: repr(float(v)); f = lambda v: f"{float(v):.12f}"
//! b = BSpline(np.array([0.0, 0, 0, 0, 1, 2, 3, 3, 3, 3]), np.arange(6.0), 3)
//! print(*map(r, [b(0.5), b(0.5, 1), b(2.7, 2), b(3.5), b(3.5, 0, False), b(0.5, 4), b(3.0)]))
//! print(r(b.integrate(-1, 5)), r(b.integrate(5, -1, extrapolate=False)), r(b.integrate(0.2, 2.9)))
//! d = b.derivative(); a = b.antiderivative(2)
//! print(r(d(1.3)), r(a(1.3)), r(a(4.0)), d.k, len(a.t), r(b.derivative(-1)(2.0)), r(a.derivative(2)(1.3)))
//! x = np.array([0.0, 0.7, 1.5, 2.25, 3.0, 4.2, 5.0, 6.1])
//! y = np.array([1.0, -0.4, 2.2, 0.9, -1.3, 1.0, 0.3, 1.0])
//! for k in range(6):
//!     s = make_interp_spline(x, y, k)
//!     print(k, r(s(0.3)), r(s(2.0)), r(s(4.9, 1)), r(s(7.0)), r(s.integrate(0.1, 5.9)))
//! for bc in ["clamped", "natural"]:
//!     s = make_interp_spline(x, y, bc_type=bc)
//!     print(bc, r(s(0.3)), r(s(2.0)), r(s(4.9, 1)), r(s(7.0)), r(s.integrate(-1.0, 9.0)))
//! kn = np.array([0.0, 0, 0, 0, 1, 2, 3.5, 4.6, 6.1, 6.1, 6.1, 6.1])
//! s = make_interp_spline(x, y, 3, kn)
//! print("t", r(s(0.3)), r(s(2.0)), r(s(4.9, 1)), r(s(7.0)), len(s.c))
//! for k in range(2, 6):
//!     p = make_interp_spline(x, y, k, bc_type="periodic")
//!     print(f"p{k}", *map(f, [p(0.3), p(2.0), p(4.9, 1), p(7.0), p(7.0, 0, True),
//!           p.integrate(-1.0, 15.0), p.derivative()(-2.0), p.antiderivative()(7.0)]))
//! few = make_interp_spline(np.array([0.0, 1.0, 2.5]), np.array([2.0, -1.0, 2.0]), 4, bc_type="periodic")
//! print("few", f(few(0.4)), f(few(3.1)), len(few.c))
//! ```

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const BSPLINES: &str = "\
from interpolate import BSpline, make_interp_spline


def main():
    t = Array([0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0])
    b = BSpline(t, Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), 3)
    print(f\"{b(0.5)} {b(0.5, 1)} {b(2.7, 2)} {b(3.5)} {b(3.5, 0, False)} {b(0.5, 4)} {b(3.0)}\")
    print(f\"{b.integrate(-1.0, 5.0)} {b.integrate(5.0, -1.0, extrapolate=False)} {b.integrate(0.2, 2.9)}\")
    d = b.derivative()
    a = b.antiderivative(2)
    print(f\"{d(1.3)} {a(1.3)} {a(4.0)} {d.k} {len(a.t)} {b.derivative(-1)(2.0)} {a.derivative(2)(1.3)}\")
    x = Array([0.0, 0.7, 1.5, 2.25, 3.0, 4.2, 5.0, 6.1])
    y = Array([1.0, -0.4, 2.2, 0.9, -1.3, 1.0, 0.3, 1.0])
    for k in range(6):
        s = make_interp_spline(x, y, k)
        print(f\"{k} {s(0.3)} {s(2.0)} {s(4.9, 1)} {s(7.0)} {s.integrate(0.1, 5.9)}\")
    for bc in [\"clamped\", \"natural\"]:
        s = make_interp_spline(x, y, bc_type=bc)
        print(f\"{bc} {s(0.3)} {s(2.0)} {s(4.9, 1)} {s(7.0)} {s.integrate(-1.0, 9.0)}\")
    knots = Array([0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.5, 4.6, 6.1, 6.1, 6.1, 6.1])
    s = make_interp_spline(x, y, 3, knots)
    print(f\"t {s(0.3)} {s(2.0)} {s(4.9, 1)} {s(7.0)} {len(s.c)}\")
    for k in range(2, 6):
        p = make_interp_spline(x, y, k, bc_type=\"periodic\")
        print(
            f\"p{k} {p(0.3):.12f} {p(2.0):.12f} {p(4.9, 1):.12f} {p(7.0):.12f} {p(7.0, 0, True):.12f} \"
            + f\"{p.integrate(-1.0, 15.0):.12f} {p.derivative()(-2.0):.12f} {p.antiderivative()(7.0):.12f}\"
        )
    few = make_interp_spline(Array([0.0, 1.0, 2.5]), Array([2.0, -1.0, 2.0]), 4, bc_type=\"periodic\")
    print(f\"few {few(0.4):.12f} {few(3.1):.12f} {len(few.c)}\")
";

/// [`BSPLINES`] prints what `SciPy` prints.
#[test]
fn b_splines_give_scipys_bits() {
    let expected = concat!(
        "1.1770833333333333 1.8125 2.2500000000000036 6.927083333333334 nan 0.0 5.0\n",
        "27.06249999999996 -7.5 6.958343749999998\n",
        "1.145 0.8188098333333333 18.695833333333326 2 14 3.6041666666666665 2.273666666666667\n",
        "0 1.0 2.2 0.0 1.0 2.1149999999999998\n",
        "1 0.39999999999999997 1.3333333333333335 -0.8750000000000002 1.5727272727272732 2.7202272727272736\n",
        "2 -0.17630630491142496 1.6370511457007269 -0.9516677771806077 3.771539999173152 2.215588563671787\n",
        "3 -0.5877001106628633 1.7172970502453468 -1.7054300582861204 11.347358162414565 1.7975637091836643\n",
        "4 -0.8962901565176444 1.7137741902679682 -2.4313486580764145 27.848502405615736 1.2767906898482004\n",
        "5 -1.0077393356620001 1.70350714895328 -3.2197837269236755 57.4558122089158 0.6540517896272686\n",
        "clamped 0.43297398009942323 1.7742701236273994 -0.9984826921480027 -1.8968489607795354 -42.94381027709204\n",
        "natural 0.0024173488965144665 1.7506021684058535 -1.1962529120032428 1.795829463268661 2.336203781465645\n",
        "t -1.1980325517989538 1.6074583098497621 -4.050588289397643 28.763448831026324 8\n",
        "p2 0.696426944945 1.651138284195 -0.951370272377 -0.108586118498 3.771128069446 8.175953428154 1.140348375846 nan\n",
        "p3 0.238236357827 1.764730153775 -0.767643024276 0.014068351285 -6.266704649611 8.991409295457 1.309276476645 nan\n",
        "p4 0.480538821730 1.860209223730 -1.111613405594 -0.139062733437 -7.468056179298 8.395933561507 1.188433662972 nan\n",
        "p5 0.187719879104 1.887604166715 -0.443561098306 -0.032850093406 3.173704907226 9.359474579122 0.752523564934 nan\n",
        "few 2.380342857143 1.483200000000 6\n",
    );
    prints("interpolate-bsplines", BSPLINES, expected).unwrap();
}

/// Input that does not fit panics with `SciPy`'s message, where `SciPy` raises: each line is a
/// statement of `main` and the report it stops with. A point past `t[n]`, the end of the
/// spline on given knots, stops here rather than inside `de_boor` (roadmap 1.9.112, Neon's
/// 1.9.958).
const BAD_INPUT: [(&str, &str); 13] = [
    (
        "print(BSpline(Array([0.0, 1.0]), Array([1.0]), -1)(0.5))",
        "panic: assertion failed: k >= 0, \"Spline order cannot be negative.\"\n  \
         --> <std>/interpolate_bspline.byn:56:9\n",
    ),
    (
        "print(BSpline(Array([0.0, 1.0, 2.0]), Array([1.0, 2.0]), 1)(0.5))",
        "panic: assertion failed: (len(t) - 2) // 2 >= k, f\"Need at least {2 * k + 2} knots for degree {k}\"\n  \
         --> <std>/interpolate_bspline.byn:59:9\n",
    ),
    (
        "print(BSpline(Array([0.0, 1.0, 0.5, 2.0]), Array([1.0, 2.0]), 1)(0.5))",
        "panic: assertion failed: not (t[i + 1] - t[i] < 0.0), \"Knots must be in a non-decreasing order.\"\n  \
         --> <std>/interpolate_bspline.byn:62:13\n",
    ),
    (
        "print(BSpline(Array([0.0, 0.0, 1.0, 1.0]), Array([1.0]), 1)(0.5))",
        "panic: assertion failed: len(c) >= n, \"Knots, coefficients and degree are inconsistent.\"\n  \
         --> <std>/interpolate_bspline.byn:66:9\n",
    ),
    (
        "print(BSpline(Array([0.0, 0.0, 1.0, 1.0]), Array([1.0, 2.0]), 1)(0.5, -1))",
        "panic: assertion failed: nu >= 0, f\"Cannot do derivative order nu= {nu}\"\n  \
         --> <std>/interpolate_bspline.byn:82:9\n",
    ),
    (
        "print(BSpline(Array([0.0, 0.0, 1.0, 1.0]), Array([1.0, 2.0]), 1).derivative(2)(0.5))",
        "panic: assertion failed: nu <= k, f\"Order of derivative (n = {nu}) must be <= order of spline (k = {k})\"\n  \
         --> <std>/interpolate_bspline.byn:181:5\n",
    ),
    (
        "print(make_interp_spline(Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, 2.0, 0.0, 1.0]), bc_type=\"cubic\")(0.5))",
        "panic: assertion failed: known, f\"Unknown boundary condition : {name}\"\n  \
         --> <std>/interpolate_make.byn:122:5\n",
    ),
    (
        "print(make_interp_spline(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0]), 5, bc_type=\"clamped\")(0.5))",
        "panic: assertion failed: count - n == 2 * sides, ( \"The number of derivatives at boundaries does not match: \" f\"expected {count - n}, got {sides}+{sides}\" )\n  \
         --> <std>/interpolate_make.byn:128:5\n",
    ),
    (
        "print(make_interp_spline(Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, 2.0, 0.0, 1.5]), bc_type=\"periodic\")(0.5))",
        "panic: assertion failed: fabs(y[0] - last) <= 1e-15 + 1e-5 * fabs(last), ( \"First and last points does not match while periodic case expected\" )\n  \
         --> <std>/interpolate_make.byn:71:9\n",
    ),
    (
        "print(make_interp_spline(Array([0.0, 2.0, 1.0, 3.0]), Array([1.0, 2.0, 0.0, 1.0]))(0.5))",
        "panic: assertion failed: not (x[i + 1] < x[i]), \"Expect x to be a 1D strictly increasing sequence.\"\n  \
         --> <std>/interpolate_make.byn:78:9\n",
    ),
    (
        "print(make_interp_spline(Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, 2.0, 0.0, 1.0]), 0, bc_type=\"natural\")(0.5))",
        "panic: assertion failed: t is None and (known and not derivatives), ( \"Too much info for k=0: t and bc_type can only be None.\" )\n  \
         --> <std>/interpolate_make.byn:80:9\n",
    ),
    (
        "print(make_interp_spline(Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, nan, 0.0, 1.0]))(0.5))",
        "panic: assertion failed: isfinite(values[i]), \"array must not contain infs or NaNs\"\n  \
         --> <std>/interpolate_make.byn:148:9\n",
    ),
    (
        "print(make_interp_spline(Array([0.0, 0.5, 1.0, 2.5]), Array([1.0, 2.0, 3.0, 4.0]), 2, t=Array([0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0]))(0.5))",
        "panic: assertion failed: not (x[0] < knots[k] or x[n - 1] > knots[m - k - 1]), f\"Out of bounds w/ x = {x}.\"\n  \
         --> <std>/interpolate_make.byn:119:5\n",
    ),
];

/// Each line of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn input_that_does_not_fit_panics() {
    for (index, (statement, report)) in BAD_INPUT.iter().enumerate() {
        let program = format!(
            "from math import nan\nfrom interpolate import BSpline, make_interp_spline\n\n\ndef main():\n    \
             {statement}\n"
        );
        let name = format!("bspline-panic-{index}");
        let directory = package(&name, &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{statement}");
        assert_eq!(panic_report(&run), *report, "{statement}");
    }
}

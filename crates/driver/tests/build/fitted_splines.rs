//! `interpolate`'s `make_lsq_spline` and `make_smoothing_spline` (roadmap 3.21.3), built and
//! run. [`FITS`] fits a cubic least-squares spline with and without weights by both of its
//! methods, a linear one, and one through repeated `x`, then smoothing splines with `lam`
//! chosen by generalized cross-validation, with and without weights, and given. Every number
//! is `SciPy` 1.18.1's to the last bit; the expected lines were printed by this script:
//!
//! ```text
//! import numpy as np
//! from scipy.interpolate import make_lsq_spline, make_smoothing_spline
//! r = lambda v: repr(float(v))
//! n = 40
//! i = np.arange(n)
//! x = 0.25 * i + 0.02 * ((i * 7) % 5)
//! y = x * (x - 5.0) * (x - 9.0) / 10.0 + 0.4 * ((i * 13) % 7 - 3) / 3.0
//! w = 1.0 + 0.5 * ((i * 3) % 4) / 3.0
//! t = np.array([x[0]] * 4 + [2.0, 4.5, 6.0, 8.0] + [x[-1]] * 4)
//! for method in ["qr", "norm-eq"]:
//!     s = make_lsq_spline(x, y, t)
//!     sw = make_lsq_spline(x, y, t, 3, w, method=method)
//!     print(method, r(s(1.3)), r(s(9.0)), r(sw(1.3)), r(sw(9.0, 1)), r(sw.integrate(0.0, 9.0)))
//! s1 = make_lsq_spline(x, y, np.array([x[0], x[0], 3.0, 6.5, x[-1], x[-1]]), 1)
//! print("k1", *map(r, s1.c))
//! s2 = make_lsq_spline(np.array([0.0, 1, 1, 2, 3, 3, 4, 5]), np.array([1.0, 2, 2.5, 0, 1, 1.5, 3, 2]),
//!                      np.array([0.0, 0, 2.5, 5, 5]), 1)
//! print("repeated", *map(r, s2.c))
//! gcv = make_smoothing_spline(x, y); gcvw = make_smoothing_spline(x, y, w)
//! fixed = make_smoothing_spline(x, y, lam=0.5); exact = make_smoothing_spline(x, y, w, 0.0)
//! print("smooth", r(gcv(1.3)), r(gcv(9.0)), r(gcvw(1.3)), r(gcvw(9.0, 2)), r(gcv.c[0]), r(gcvw.c[41]))
//! print("lam", r(fixed(1.3)), r(fixed(9.0)), r(exact(x[7])), r(y[7]), len(fixed.t))
//! ```

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const FITS: &str = "\
from interpolate import make_lsq_spline, make_smoothing_spline


def main():
    # Forty points of a noisy cubic, the noise a fixed pattern so the test is deterministic.
    # Only `+`, `-`, `*` and `/`, which round alike everywhere: `sin` and `cos` differ in the
    # last bit between glibc and macOS, and so would the data.
    n = 40
    x: Array[f64, 1] = Array.zeros(n)
    y: Array[f64, 1] = Array.zeros(n)
    w: Array[f64, 1] = Array.zeros(n)
    for i in range(n):
        x[i] = 0.25 * f64(i) + 0.02 * f64((i * 7) % 5)
        y[i] = x[i] * (x[i] - 5.0) * (x[i] - 9.0) / 10.0 + 0.4 * f64((i * 13) % 7 - 3) / 3.0
        w[i] = 1.0 + 0.5 * f64((i * 3) % 4) / 3.0
    t = Array([x[0], x[0], x[0], x[0], 2.0, 4.5, 6.0, 8.0, x[n - 1], x[n - 1], x[n - 1], x[n - 1]])
    for method in [\"qr\", \"norm-eq\"]:
        s = make_lsq_spline(x, y, t)
        sw = make_lsq_spline(x, y, t, 3, w, method=method)
        print(f\"{method} {s(1.3)} {s(9.0)} {sw(1.3)} {sw(9.0, 1)} {sw.integrate(0.0, 9.0)}\")
    line = Array([x[0], x[0], 3.0, 6.5, x[n - 1], x[n - 1]])
    s1 = make_lsq_spline(x, y, line, 1)
    print(f\"k1 {s1.c[0]} {s1.c[1]} {s1.c[2]} {s1.c[3]}\")
    twice = Array([0.0, 1.0, 1.0, 2.0, 3.0, 3.0, 4.0, 5.0])
    values = Array([1.0, 2.0, 2.5, 0.0, 1.0, 1.5, 3.0, 2.0])
    corners = Array([0.0, 0.0, 2.5, 5.0, 5.0])
    s2 = make_lsq_spline(twice, values, corners, 1)
    print(f\"repeated {s2.c[0]} {s2.c[1]} {s2.c[2]}\")
    gcv = make_smoothing_spline(x, y)
    gcvw = make_smoothing_spline(x, y, w)
    fixed = make_smoothing_spline(x, y, lam=0.5)
    exact = make_smoothing_spline(x, y, w, 0.0)
    print(f\"smooth {gcv(1.3)} {gcv(9.0)} {gcvw(1.3)} {gcvw(9.0, 2)} {gcv.c[0]} {gcvw.c[41]}\")
    print(f\"lam {fixed(1.3)} {fixed(9.0)} {exact(x[7])} {y[7]} {len(fixed.t)}\")
";

/// [`FITS`] prints what `SciPy` prints.
#[test]
fn fitted_splines_give_scipys_bits() {
    let expected = concat!(
        "qr 3.7701009033569854 0.027035348192765762 3.7454230884511714 3.674864370828451 6.154563598157791\n",
        "norm-eq 3.7701009033569854 0.027035348192765762 3.7454230884511714 3.6748643708284483 6.154563598157799\n",
        "k1 1.6030439683576851 4.533295647372448 -3.631663222035976 1.7597852725135825\n",
        "repeated 1.7325129533678754 1.0168393782383418 2.590673575129533\n",
        "smooth 3.525427007636395 0.14905171846586215 3.527482158103174 -1.2429332866203993 -0.27726064489102575 3.793953845718566\n",
        "lam 3.5065113572041047 0.22081045399498073 3.7593887 3.7593887 46\n",
    );
    prints("interpolate-fits", FITS, expected).unwrap();
}

/// Input that does not fit panics with `SciPy`'s message, where `SciPy` raises `ValueError`:
/// each line is a statement of `main` and the report it stops with. A point past `t[n]`, the
/// end of the spline, stops here for every `k`, 0 too, where `SciPy`'s solver refuses it after
/// a looser check (roadmap 1.9.112, Neon's 1.9.957 and 1.9.958). Weights of the wrong length
/// give `NumPy`'s broadcasting message, where they read past the end or were left unused
/// (roadmap 1.9.212), and a NaN or an infinity gives `NumPy`'s message (roadmap 1.9.213).
/// More coefficients than points gives `SciPy`'s QR message (roadmap 1.9.211).
const BAD_INPUT: [(&str, &str); 16] = [
    (
        "print(make_lsq_spline(Array([0.0, 1.0, 2.0]), Array([1.0, 2.0, 0.0]), Array([0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0]))(0.5))",
        "panic: assertion failed: m >= k + 1, \"Need more x points.\"\n  \
         --> <std>/interpolate_lsq.byn:67:5\n",
    ),
    (
        "print(make_lsq_spline(Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, 2.0, 0.0, 1.0]), Array([0.0, 0.0, 3.0, 3.0]), 1, method=\"lu\")(0.5))",
        "panic: assertion failed: normal or qr, f\"Unknown method ='{method}'.\"\n  \
         --> <std>/interpolate_lsq.byn:84:5\n",
    ),
    (
        "print(make_lsq_spline(Array([0.0, 2.0, 1.0, 3.0]), Array([1.0, 2.0, 0.0, 1.0]), Array([0.0, 0.0, 3.0, 3.0]), 1)(0.5))",
        "panic: assertion failed: not (x[i + 1] - x[i] < 0.0), \"Expect x to be a 1D non-decreasing sequence.\"\n  \
         --> <std>/interpolate_lsq.byn:83:13\n",
    ),
    (
        "print(make_lsq_spline(Array([0.0, 1.0, 1.0, 3.0]), Array([1.0, 2.0, 0.0, 1.0]), Array([0.0, 0.0, 3.0, 3.0]), 1, method=\"norm-eq\")(0.5))",
        "panic: assertion failed: x[i + 1] - x[i] > 0.0, \"Expect x to be a 1D strictly increasing sequence.\"\n  \
         --> <std>/interpolate_lsq.byn:80:13\n",
    ),
    (
        "print(make_lsq_spline(Array([0.0, 1.0, 2.0, 4.0]), Array([1.0, 2.0, 0.0, 1.0]), Array([0.0, 0.0, 3.0, 3.0]), 1)(0.5))",
        "panic: assertion failed: not (x[i] < t[k] or x[i] > t[len(t) - k - 1]), f\"Out of bounds w/ x = {x}.\"\n  \
         --> <std>/interpolate_lsq.byn:74:9\n",
    ),
    (
        "print(make_lsq_spline(Array([-0.5, 0.5, 1.5, 2.5]), Array([1.0, 2.0, 3.0, 4.0]), Array([0.0, 1.0, 2.0, 3.0, 4.0]), 0)(0.5))",
        "panic: assertion failed: not (x[i] < t[k] or x[i] > t[len(t) - k - 1]), f\"Out of bounds w/ x = {x}.\"\n  \
         --> <std>/interpolate_lsq.byn:74:9\n",
    ),
    (
        "print(make_lsq_spline(Array([0.0, 0.5, 1.0, 1.5, 2.5]), Array([1.0, 2.0, 3.0, 4.0, 5.0]), Array([0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0]), 2)(0.5))",
        "panic: assertion failed: not (x[i] < t[k] or x[i] > t[len(t) - k - 1]), f\"Out of bounds w/ x = {x}.\"\n  \
         --> <std>/interpolate_lsq.byn:74:9\n",
    ),
    (
        "print(make_smoothing_spline(Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, 2.0, 0.0, 1.0]))(0.5))",
        "panic: assertion failed: n > 4, \"``x`` and ``y`` length must be at least 5\"\n  \
         --> <std>/interpolate_smoothing.byn:64:5\n",
    ),
    (
        "print(make_smoothing_spline(Array([0.0, 1.0, 2.0, 3.0, 4.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0]), lam=-1.0)(0.5))",
        "panic: assertion failed: lam >= 0.0, \"Regularization parameter should be non-negative\"\n  \
         --> <std>/interpolate_smoothing.byn:79:9\n",
    ),
    (
        "print(make_smoothing_spline(Array([0.0, 1.0, 2.0, 3.0, 4.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0]), Array([1.0, 1.0, 0.0, 1.0, 1.0]))(0.5))",
        "panic: assertion failed: weights[i] > 0.0, \"Invalid vector of weights\"\n  \
         --> <std>/interpolate_smoothing.byn:63:13\n",
    ),
    (
        "print(make_smoothing_spline(Array([0.0, 1.0, 1.0, 3.0, 4.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0]))(0.5))",
        "panic: assertion failed: x[i + 1] - x[i] > 0.0, \"``x`` should be an ascending array\"\n  \
         --> <std>/interpolate_smoothing.byn:57:9\n",
    ),
    (
        "print(make_smoothing_spline(Array([0.0, 1.0, 2.0, 3.0, 4.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0]), Array([1.0, 1.0]))(0.5))",
        "panic: assertion failed: len(weights) == n, ( f\"operands could not be broadcast together with shapes ({n},) ({len(weights)},) \" )\n  \
         --> <std>/interpolate_smoothing.byn:66:5\n",
    ),
    (
        "print(make_smoothing_spline(Array([0.0, 1.0, 2.0, 3.0, 4.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0]), Array.ones(7))(0.5))",
        "panic: assertion failed: len(weights) == n, ( f\"operands could not be broadcast together with shapes ({n},) ({len(weights)},) \" )\n  \
         --> <std>/interpolate_smoothing.byn:66:5\n",
    ),
    (
        "print(make_smoothing_spline(Array([0.0, 1.0, 2.0, 3.0, 4.0]), Array([1.0, nan, 0.0, 1.0, 3.0]), lam=0.5)(0.5))",
        "panic: assertion failed: finite, \"array must not contain infs or NaNs\"\n  \
         --> <std>/interpolate_smoothing.byn:85:9\n",
    ),
    (
        "print(make_smoothing_spline(Array([0.0, 1.0, 2.0, 3.0, 4.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0]), Array([1.0, 1.0, inf, 1.0, 1.0]))(0.5))",
        "panic: assertion failed: finite, \"array must not contain infs or NaNs\"\n  \
         --> <std>/interpolate_smoothing.byn:85:9\n",
    ),
    (
        "print(make_lsq_spline(Array([0.0, 1.0, 2.0, 3.0, 4.0]), Array([1.0, 2.0, 0.0, 1.0, 2.0]), Array([0.0, 0.0, 0.0, 0.0, 1.5, 2.5, 4.0, 4.0, 4.0, 4.0]), 3, method=\"qr\")(0.5))",
        "panic: assertion failed: count <= m, f\"nc = {count} > m = {m}\"\n  \
         --> <std>/interpolate_lsq.byn:106:5\n",
    ),
];

/// Each line of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn input_that_does_not_fit_panics() {
    for (index, (statement, report)) in BAD_INPUT.iter().enumerate() {
        let program = format!(
            "from math import inf, nan\nfrom interpolate import make_lsq_spline, make_smoothing_spline\n\n\ndef main():\n    \
             {statement}\n"
        );
        let name = format!("fit-panic-{index}");
        let directory = package(&name, &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{statement}");
        assert_eq!(panic_report(&run), *report, "{statement}");
    }
}

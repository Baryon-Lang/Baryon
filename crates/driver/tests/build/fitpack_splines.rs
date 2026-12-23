//! `interpolate`'s `splrep` and `splev` (roadmap 3.21.4), built and run. [`FITS`] fits the
//! interpolating cubic, smoothing splines at three values of `s`, with and without weights, of
//! degrees 1, 2 and 5, and a least-squares spline on given knots, then evaluates them and their
//! derivatives inside, outside with each `ext`, and at NaN. Every number is `SciPy` 1.18.1's to
//! the last bit; the expected lines were printed by this script:
//!
//! ```text
//! import numpy as np
//! from scipy.interpolate import splrep, splev
//! r = lambda v: repr(float(v))
//! n = 30
//! i = np.arange(n)
//! x = 0.3 * i + 0.01 * ((i * 7) % 5)
//! y = x * (x - 4.0) * (x - 8.0) / 10.0 + 0.3 * ((i * 13) % 7 - 3) / 3.0
//! w = 1.0 + 0.5 * ((i * 3) % 4) / 3.0
//! cubic = splrep(x, y)
//! print("interpolating", len(cubic[0]), r(cubic[0][5]), r(cubic[1][7]), r(splev(1.33, cubic)), r(splev(x[11], cubic)), r(y[11]))
//! for s in [0.5, 1.0, 40.0]:
//!     tck = splrep(x, y, s=s)
//!     print("s", s, len(tck[0]), r(tck[0][4]), r(tck[1][0]), r(splev(1.33, tck)), r(splev(5.0, tck, 2)))
//! weighted = splrep(x, y, w)
//! smooth = splrep(x, y, w, s=1.5)
//! print("weighted", len(weighted[0]), r(weighted[1][2]), r(splev(4.4, weighted)), len(smooth[0]), r(splev(4.4, smooth)))
//! for k in [1, 2, 5]:
//!     tck = splrep(x, y, k=k, s=1.0)
//!     print("k", k, len(tck[0]), r(splev(2.2, tck)), r(splev(2.2, tck, k)))
//! lsq = splrep(x, y, w, t=np.array([2.0, 4.5, 6.0]))
//! print("knots", len(lsq[0]), *map(r, lsq[1][:7]))
//! for ext in [0, 1, 3]:
//!     print("ext", ext, *[r(splev(p, weighted, d, ext)) for p in [-0.5, 9.4] for d in [0, 1, 3]])
//! print("nan", r(splev(float("nan"), weighted)), r(splev(float("nan"), weighted, 3)))
//! ```

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const FITS: &str = "\
from math import nan
from interpolate import splev, splrep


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
    cubic = splrep(x, y)
    print(
        f\"interpolating {len(cubic[0])} {cubic[0][5]} {cubic[1][7]} {splev(1.33, cubic)} \"
        + f\"{splev(x[11], cubic)} {y[11]}\"
    )
    for s in [0.5, 1.0, 40.0]:
        tck = splrep(x, y, s=s)
        print(
            f\"s {s} {len(tck[0])} {tck[0][4]} {tck[1][0]} {splev(1.33, tck)} \"
            + f\"{splev(5.0, tck, 2)}\"
        )
    weighted = splrep(x, y, w)
    smooth = splrep(x, y, w, s=1.5)
    print(
        f\"weighted {len(weighted[0])} {weighted[1][2]} {splev(4.4, weighted)} \"
        + f\"{len(smooth[0])} {splev(4.4, smooth)}\"
    )
    for k in [1, 2, 5]:
        tck = splrep(x, y, k=k, s=1.0)
        print(f\"k {k} {len(tck[0])} {splev(2.2, tck)} {splev(2.2, tck, k)}\")
    lsq = splrep(x, y, w, t=Array([2.0, 4.5, 6.0]))
    line = f\"knots {len(lsq[0])}\"
    for i in range(7):
        line += f\" {lsq[1][i]}\"
    print(line)
    for ext in [0, 1, 3]:
        line = f\"ext {ext}\"
        for point in [-0.5, 9.4]:
            for der in [0, 1, 3]:
                line += f\" {splev(point, weighted, der, ext)}\"
        print(line)
    print(f\"nan {splev(nan, weighted)} {splev(nan, weighted, 3)}\")
";

/// [`FITS`] prints what `SciPy` prints.
#[test]
fn splrep_and_splev_give_scipys_bits() {
    let expected = concat!(
        "interpolating 34 0.9099999999999999 1.768587788705562 2.32787637743519 1.0565568000000003 1.0565568000000003\n",
        "s 0.5 17 1.23 -0.26212002714463045 2.2558390312377057 0.17558156785452417\n",
        "s 1.0 15 1.23 -0.1322600533363171 2.378747445883059 0.6219184940190466\n",
        "s 40.0 8 8.729999999999999 0.008626092171156178 2.3819811361364662 0.6009537920148684\n",
        "weighted 8 -11.951948271232508 -0.6640117985746374 15 -0.6455047024286363\n",
        "k 1 12 2.3168200301988557 -0.018209758895044465\n",
        "k 2 13 2.2615925038592657 -0.9523793664776494\n",
        "k 5 15 2.260760007260958 2.530222845460452\n",
        "knots 11 0.03246977684640388 2.322620858461406 3.1892188603551106 -0.4527383816661438 -3.3511303882383516 -1.7882031285544298 3.1538370223745025\n",
        "ext 0 -1.799876319239467 4.427114408206901 0.6011210682847095 7.210451279427131 7.212466443974656 0.6011210682847095\n",
        "ext 1 0.0 0.0 0.0 0.0 0.0 0.0\n",
        "ext 3 0.08942916576228381 4.427114408206901 0.6011210682847095 3.078977017259634 7.212466443974656 0.6011210682847095\n",
        "nan nan 0.6011210682847095\n",
    );
    prints("interpolate-splrep", FITS, expected).unwrap();
}

/// Input that does not fit panics with `SciPy`'s message, where `SciPy` raises `ValueError` or
/// `TypeError`: each line is a statement of `main` and the report it stops with. `task=1` is
/// not built yet.
const BAD_INPUT: [(&str, &str); 14] = [
    (
        "print(splrep(Array([0.0, 2.0, 1.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0]))[2])",
        "panic: assertion failed: ier != 10, \"Error on input data\"\n  \
         --> <std>/interpolate_splrep.byn:91:5\n",
    ),
    (
        "print(splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0]), s=-1.0)[2])",
        "panic: assertion failed: ier != 10, \"Error on input data\"\n  \
         --> <std>/interpolate_splrep.byn:91:5\n",
    ),
    (
        "print(splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0]), xb=0.5)[2])",
        "panic: assertion failed: ier != 10, \"Error on input data\"\n  \
         --> <std>/interpolate_splrep.byn:91:5\n",
    ),
    (
        "print(splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0, 2.0, 1.0]), t=Array([0.5, 0.6]))[2])",
        "panic: assertion failed: ier <= 3, \"An error occurred\"\n  \
         --> <std>/interpolate_splrep.byn:92:5\n",
    ),
    (
        "print(splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0]), task=-1)[2])",
        "panic: assertion failed: iopt == -1 or task != -1, \"Knots must be given for task=-1\"\n  \
         --> <std>/interpolate_splrep.byn:87:5\n",
    ),
    (
        "print(splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0]), task=1)[2])",
        "panic: assertion failed: task != 1, \"splrep's task=1 is not built yet\"\n  \
         --> <std>/interpolate_splrep.byn:75:5\n",
    ),
    (
        "print(splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0]), task=1, t=Array([2.0, 3.0]))[2])",
        "panic: assertion failed: task != 1, \"splrep's task=1 is not built yet\"\n  \
         --> <std>/interpolate_splrep.byn:75:5\n",
    ),
    (
        "print(splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0]), k=6)[2])",
        "panic: assertion failed: 1 <= k and k <= 5, f\"Given degree of the spline (k={k}) is not supported. (1<=k<=5)\"\n  \
         --> <std>/interpolate_splrep.byn:66:5\n",
    ),
    (
        "print(splrep(Array([0.0, 1.0, 2.0]), Array([1.0, 2.0, 0.0]))[2])",
        "panic: assertion failed: m > k, \"m > k must hold\"\n  \
         --> <std>/interpolate_splrep.byn:67:5\n",
    ),
    (
        "print(splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0]))[2])",
        "panic: assertion failed: m == len(y), \"Lengths of the first three arguments (x,y,w) must be equal\"\n  \
         --> <std>/interpolate_splrep.byn:65:5\n",
    ),
    (
        "print(splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0]), Array([1.0, 1.0, 1.0, 1.0, 1.0]))[2])",
        "panic: assertion failed: len(weights) == m, f\"len(w)={len(weights)} is not equal to m={m}\"\n  \
         --> <std>/interpolate_splrep.byn:64:5\n",
    ),
    (
        "print(splev(1.0, splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0])), 4))",
        "panic: assertion failed: 0 <= der and der <= k, f\"0<=der={der}<=k={k} must hold\"\n  \
         --> <std>/interpolate_splrep.byn:127:5\n",
    ),
    (
        "print(splev(1.0, splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0])), 0, 4))",
        "panic: assertion failed: 0 <= ext and ext <= 3, f\"ext = {ext} not in (0, 1, 2, 3) \"\n  \
         --> <std>/interpolate_splrep.byn:128:5\n",
    ),
    (
        "print(splev(7.0, splrep(Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0])), 0, 2))",
        "panic: assertion failed: ext != 2, \"Found x value not in the domain\"\n  \
         --> <std>/interpolate_splrep.byn:137:9\n",
    ),
];

/// Each line of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn input_that_does_not_fit_panics() {
    for (index, (statement, report)) in BAD_INPUT.iter().enumerate() {
        let program =
            format!("from interpolate import splev, splrep\n\n\ndef main():\n    {statement}\n");
        let name = format!("splrep-panic-{index}");
        let directory = package(&name, &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{statement}");
        assert_eq!(panic_report(&run), *report, "{statement}");
    }
}

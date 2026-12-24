//! `interpolate`'s interpolators called on an array of points (roadmap 3.21.9), built and run.
//! [`ARRAYS`] calls each on 3,000 points, in no order and then in order, inside the data, outside
//! it and at NaN: enough for three runs shared among the cores. The first lines are `SciPy`
//! 1.18.1's to the last bit, printed by this script; the last counts the values that are not those
//! of one call a point, over every interpolator, derivative and rule for the outside.
//!
//! ```text
//! import numpy as np, scipy.interpolate as si
//! n=40
//! i=np.arange(n)
//! x=0.25*i+0.0625*(i*7%5); y=((i*i*5)%17)/8.0-1.0; y[-1]=y[0]
//! j=np.arange(3000)
//! q=np.where(j<1500, -1.0+(j*7919%10007)/800.0, -1.0+j/256.0)
//! q[3]=np.nan
//! z=y[:,None]*0.5+x[None,:]*x[None,:]
//! at=[0,3,17,900,1024,1501,2100,2999]
//! f=lambda v:print(" ".join("nan" if a!=a else repr(float(a)) for a in v))
//! f(si.CubicSpline(x,y)(q)[at]); f(si.CubicSpline(x,y,bc_type="periodic")(q,1)[at])
//! f(si.PchipInterpolator(x,y)(q)[at]); f(si.Akima1DInterpolator(x,y)(q)[at])
//! f(si.make_interp_spline(x,y,k=1)(q)[at])
//! t=si.splrep(x,y,s=2.0); f(si.splev(q,t)[at]); f(si.splev(q,t,1,1)[at])
//! f(si.UnivariateSpline(x,y,s=2.0)(q,2)[at])
//! f(si.interp1d(x,y,bounds_error=False,fill_value=(7.,8.))(q)[at])
//! f(si.interp1d(x,y,"previous",fill_value="extrapolate")(q)[at])
//! p=np.stack([q,q[::-1]],1)
//! f(si.RegularGridInterpolator((x,x),z,bounds_error=False,fill_value=None)(p)[at])
//! f(si.RectBivariateSpline(x,x,z)(np.array([0.5,2.0,11.0]),np.array([1.0,1.5,3.0]),1,0).ravel())
//! ```

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const ARRAYS: &str = r#"from interpolate import (
    Akima1DInterpolator,
    BSpline,
    CubicSpline,
    InterpolatedUnivariateSpline,
    LSQUnivariateSpline,
    PchipInterpolator,
    RectBivariateSpline,
    RegularGridInterpolator,
    UnivariateSpline,
    interp1d,
    interpn,
    make_interp_spline,
    splev,
    splrep,
)
from math import isnan, nan


def chosen(values: Array[f64, 1]):
    """Prints the values the script prints."""
    line = ""
    for i in [0, 3, 17, 900, 1024, 1501, 2100, 2999]:
        line += f"{values[i]} "
    print(line.strip())


def differing(many: Array[f64, 1], single: list[f64]) -> int:
    """How many values of a call on an array are not those of one call a point."""
    count = abs(len(many) - len(single))
    for i in range(min(len(many), len(single))):
        if many[i] != single[i] and not (isnan(many[i]) and isnan(single[i])):
            count += 1
    return count


def main():
    n = 40
    x: Array[f64, 1] = Array.zeros(n)
    y: Array[f64, 1] = Array.zeros(n)
    for i in range(n):
        x[i] = 0.25 * f64(i) + 0.0625 * f64(i * 7 % 5)
        y[i] = f64(i * i * 5 % 17) / 8.0 - 1.0
    y[n - 1] = y[0]
    q: Array[f64, 1] = Array.zeros(3000)
    for j in range(3000):
        q[j] = -1.0 + (f64(j * 7919 % 10007) / 800.0 if j < 1500 else f64(j) / 256.0)
    q[3] = nan
    z: Array[f64, 2] = Array.zeros((n, n))
    for i in range(n):
        for j in range(n):
            z[i, j] = y[i] * 0.5 + x[j] * x[j]

    natural = CubicSpline(x, y)
    around = CubicSpline(x, y, bc_type="periodic")
    pchip = PchipInterpolator(x, y)
    akima = Akima1DInterpolator(x, y)
    broken = make_interp_spline(x, y, k=1)
    tck = splrep(x, y, s=2.0)
    smooth = UnivariateSpline(x, y, s=2.0)
    linear = interp1d(x, y, bounds_error=False, fill_value=(7.0, 8.0))
    previous = interp1d(x, y, "previous", fill_value="extrapolate")
    chosen(natural(q))
    chosen(around(q, 1))
    chosen(pchip(q))
    chosen(akima(q))
    chosen(broken(q))
    chosen(splev(q, tck))
    chosen(splev(q, tck, 1, 1))
    chosen(smooth(q, 2))
    chosen(linear(q))
    chosen(previous(q))
    points: Array[f64, 2] = Array.zeros((3000, 2))
    for i in range(3000):
        points[i, 0] = q[i]
        points[i, 1] = q[2999 - i]
    grid = RegularGridInterpolator((x.copy(), x.copy()), z, bounds_error=False, fill_value=None)
    chosen(grid(points))
    surface = RectBivariateSpline(x, x, z)
    rows = surface(Array([0.5, 2.0, 11.0]), Array([1.0, 1.5, 3.0]), 1, 0)
    print(" ".join([f"{rows[i // 3, i % 3]}" for i in range(9)]))

    wrong = 0
    for nu in range(4):
        spline: BSpline = make_interp_spline(x, y, bc_type="periodic")
        wrong += differing(natural(q, nu), [natural(v, nu) for v in q])
        wrong += differing(around(q, nu), [around(v, nu) for v in q])
        wrong += differing(natural(q, nu, False), [natural(v, nu, False) for v in q])
        wrong += differing(natural.derivative()(q, nu), [natural.derivative()(v, nu) for v in q])
        wrong += differing(spline(q, nu), [spline(v, nu) for v in q])
        wrong += differing(pchip(q, nu), [pchip(v, nu) for v in q])
        wrong += differing(akima(q, nu), [akima(v, nu) for v in q])
        for ext in [0, 1, 3]:
            wrong += differing(splev(q, tck, nu, ext), [splev(v, tck, nu, ext) for v in q])
            wrong += differing(smooth(q, nu, ext), [smooth(v, nu, ext) for v in q])
        through = InterpolatedUnivariateSpline(x, y)
        fitted = LSQUnivariateSpline(x, y, Array([3.0, 6.0]))
        wrong += differing(through(q, nu), [through(v, nu) for v in q])
        wrong += differing(fitted(q, nu), [fitted(v, nu) for v in q])
    for kind in ["linear", "nearest", "nearest-up", "previous", "next", "zero", "cubic"]:
        inside = interp1d(x, y, kind, bounds_error=False, fill_value=(7.0, 8.0))
        beyond = interp1d(x, y, kind, fill_value="extrapolate")
        wrong += differing(inside(q), [inside(v) for v in q])
        wrong += differing(beyond(q), [beyond(v) for v in q])
    for method in ["linear", "nearest"]:
        single = [grid((points[i, 0], points[i, 1]), method) for i in range(3000)]
        wrong += differing(grid(points, method), single)
        axes = (x.copy(), x.copy())
        wrong += differing(interpn(axes, z, points, method, False, None), single)
    empty: Array[f64, 1] = Array.zeros(0)
    wrong += len(natural(empty)) + len(splev(empty, tck)) + surface(empty, x).size
    print(wrong)
"#;

/// What [`ARRAYS`] prints: the script's lines, then no value that differs.
const ARRAYS_EXPECTED: &str = "\
-145.793210109847 nan -0.2642662249216114 0.230728707438021 -0.4038031191123146 -1.1386353170085322 -0.00348898076256704 -22.56143931178533
-2.9182178378058516 nan -4.033268884901529 -1.6538099604836258 7.7244078962039495 1.4866231773102 -5.448388134151379 16.499779251579596
-2.0555555555555562 nan -0.42082281481481487 0.24691377777777776 -0.24683496296296303 -0.5994980423538773 0.091796875 -22.053156292627726
nan nan -0.24117150437108736 0.2499770532212885 -0.25954918954248374 -0.8239426215062324 0.14653275749674058 nan
-2.6666666666666665 nan -0.44333333333333336 0.22999999999999995 -0.22666666666666657 -0.5755208333333333 0.0625 -4.109375
-68.506344300238 nan -0.681471294833124 0.14191485052801667 -0.07135060636948748 -0.5730734003225871 -0.10422626853578856 -70.49327539563518
0.0 nan -0.3900033723297645 -1.208775982162393 3.284090587373603 2.53713364557201 -1.1550795837001735 0.0
-221.18409249166746 nan -1.1807893521962427 -15.231896249991976 47.392002182802145 30.705890872403273 4.0700411770013964 -324.76582875701826
7.0 nan -0.44333333333333336 0.22999999999999998 -0.22666666666666657 -0.5755208333333333 0.0625 8.0
nan -1.0 -0.375 0.25 0.25 -0.375 0.25 -1.0
112.57877604166674 nan 112.3955208333333 51.976328125 45.00141276041667 19.606458333333336 18.168124999999996 -2.4296875000000004
-2.8437349732798394 -2.843734973279851 -2.8437349732798176 5.918051127477459 5.918051127477463 5.91805112747745 -5.036324538619738 -5.036324538619737 -5.036324538619779
0
";

/// An array of points gives `SciPy`'s values, which are those of one call a point.
#[test]
fn an_array_of_points_gives_the_values_of_one_call_a_point() {
    prints("interpolate-arrays", ARRAYS, ARRAYS_EXPECTED).unwrap();
}

/// One panic for each value of its argument.
const PANICS: &str = r#"from sys import argv
from interpolate import CubicSpline, RectBivariateSpline, RegularGridInterpolator, interp1d
from interpolate import splev, splrep


def main():
    case = argv[1].copy()
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    z: Array[f64, 2] = Array.zeros((5, 5))
    out = Array([1.0, 2.0, 5.0, -1.0])
    if case == "order":
        print(CubicSpline(x, x)(out, -1))
    elif case == "above":
        print(interp1d(x, x)(out[:3]))
    elif case == "below":
        print(interp1d(x, x)(out))
    elif case == "domain":
        print(splev(out, splrep(x, x), 0, 2))
    elif case == "columns":
        print(RegularGridInterpolator((x.copy(), x.copy()), z)(z))
    elif case == "bounds":
        points: Array[f64, 2] = Array.zeros((2, 2))
        points[1, 1] = 4.5
        print(RegularGridInterpolator((x.copy(), x.copy()), z)(points))
    elif case == "sorted":
        print(RectBivariateSpline(x, x, z)(out, x))
    elif case == "pairs":
        print(RectBivariateSpline(x, x, z)(x, x, 0, 0, False))
"#;

/// What does not fit panics with `SciPy`'s message, and names the first point at fault.
#[test]
fn points_that_do_not_fit_panic_with_scipys_message() {
    let cases = [
        ("order", "Order of derivative cannot be negative"),
        (
            "above",
            "A value (5.0) in x_new is above the interpolation range's maximum value (4.0).",
        ),
        (
            "below",
            "A value (-1.0) in x_new is below the interpolation range's minimum value (0.0).",
        ),
        ("domain", "Found x value not in the domain"),
        (
            "columns",
            "The requested sample points xi have dimension 5 but this RegularGridInterpolator has \
             dimension 2",
        ),
        (
            "bounds",
            "One of the requested xi is out of bounds in dimension 1",
        ),
        (
            "sorted",
            "x must be strictly increasing when `grid` is True",
        ),
        ("pairs", "`grid=False` on arrays is `ev(x, y, dx, dy)`"),
    ];
    let dir = package("interpolate-array-panics", &[("main.byn", PANICS)]).unwrap();
    let (built, executable) = baryon_build(&dir).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    for (case, needle) in cases {
        let run = Command::new(&executable).arg(case).output().unwrap();
        let report = panic_report(&run);
        assert_eq!(run.status.code(), Some(101), "{case}: {report}");
        assert!(
            report.contains(needle),
            "{case}: expected `{needle}` in `{report}`"
        );
    }
}

//! `solve_ivp` with `method="Radau"` for a hundred equations and more, where a Jacobian that lasts
//! is reduced (roadmap 3.10.50), built and run against `SciPy` 1.18.1: the same steps, as in
//! [`super::solve_ivp_stiff`], whose way of comparing this uses.
//!
//! The expected lines were printed by the functions of [`PROGRAM`] in Python, with `SciPy`'s
//! `solve_ivp`.

use super::solve_ivp_stiff::agree;
use super::{baryon_build, package, stderr};
use std::process::Command;

/// `SciPy`'s line for each run: status, times, calls of `fun`, Jacobians and LU factorizations,
/// then the last time and four elements of the state there.
const SCIPY: &str = "\
0 36 301 11 66 10.0 0.9567795139331262 0.9567795165773182 3.0254052447331192 \
    3.0254052350379914\n\
0 173 1305 21 122 10.0 0.9567768387499809 0.9567768413789881 3.0254113021684597 \
    3.025411292502278\n\
0 102 805 19 124 -10.0 0.9567768395291877 0.9567768421586439 3.025411269426377 \
    3.025411259758445\n\
0 102 805 19 124 10.0 0.9567768395150781 0.9567768421445338 3.0254112695544246 \
    3.025411259886481\n\
0 39 325 19 70 100.0 0.6172348413166172 0.4814639398954608 0.5141409597884635 \
    0.5584182854429416\n\
0 64 500 20 118 100.0 0.6172348478468629 0.4814639372490138 0.5141409621790127 \
    0.5584182882439107";

/// A reaction that spreads, at two tolerances, backward in time, and measured against the solution
/// alone. Then forty copies of Robertson's reaction, whose elements differ by five powers of ten,
/// with an `atol` that lets the Jacobian be reduced and with one that is so small beside elements
/// of 0 that it must not be.
const PROGRAM: &str = "\
from integrate import OdeResult, solve_ivp


def spread(t: f64, y: Array[f64, 1]) -> Array[f64, 1]:
    d = Array.zeros(len(y))
    m = len(y) // 2
    for i in range(m):
        u, v = y[i], y[m + i]
        ul = y[i - 1] if i > 0 else 1.0
        ur = y[i + 1] if i < m - 1 else 1.0
        vl = y[m + i - 1] if i > 0 else 3.0
        vr = y[m + i + 1] if i < m - 1 else 3.0
        d[i] = 1.0 + u * u * v - 4.0 * u + 70.0 * (ul - 2.0 * u + ur)
        d[m + i] = 3.0 * u - u * u * v + 70.0 * (vl - 2.0 * v + vr)
    return d


def backward(t: f64, y: Array[f64, 1]) -> Array[f64, 1]:
    return -spread(-t, y)


def reactions(t: f64, y: Array[f64, 1]) -> Array[f64, 1]:
    d = Array.zeros(len(y))
    for k in range(0, len(y), 3):
        a = 0.04 * (1.0 + 0.01 * f64(k)) * y[k]
        b = 1e4 * y[k + 1] * y[k + 2]
        c = 3e7 * y[k + 1] * y[k + 1]
        d[k] = b - a
        d[k + 1] = a - b - c
        d[k + 2] = c
    return d


def show(r: OdeResult):
    y = r.y[:, -1].copy()
    print(r.status, len(r.t), r.nfev, r.njev, r.nlu, r.t[-1], y[0], y[59], y[60], y[119])


def main():
    y = Array.fill(120, 3.0)
    for i in range(60):
        y[i] = 1.0 + 0.1 * f64(i % 7)
    show(solve_ivp(spread, (0.0, 10.0), y, method=\"Radau\"))
    show(solve_ivp(spread, (0.0, 10.0), y, method=\"Radau\", rtol=1e-6, atol=1e-9))
    show(solve_ivp(backward, (0.0, -10.0), y, method=\"Radau\", rtol=1e-5, atol=1e-8))
    show(solve_ivp(spread, (0.0, 10.0), y, method=\"Radau\", rtol=1e-5, atol=1e-30))
    z = Array.zeros(120)
    z[::3] = 1.0
    for atol in [1e-9, 1e-25]:
        show(solve_ivp(reactions, (0.0, 100.0), z, method=\"Radau\", rtol=1e-4, atol=atol))
";

/// Every count is `SciPy`'s, and the numbers agree to 1e-8.
#[test]
fn radau_takes_scipys_steps_for_many_equations() {
    let directory = package("solve-ivp-many", &[("main.byn", PROGRAM)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    let expected: Vec<&str> = SCIPY.lines().collect();
    agree(&expected, &String::from_utf8_lossy(&ran.stdout), 1e-8);
}

//! `optimize.least_squares` with `method="lm"` (roadmap 3.20.2), built and run: the
//! Rosenbrock residuals from four starts, and two models fitted to data of two sizes from three
//! starts, one with `diff_step` and a tighter `xtol`, give `SciPy` 1.18.1's parameters, cost,
//! call count, status and Jacobian to the last bit. The residuals use `+ - * /` alone, which
//! round alike on every platform. `optimality` is compared in four digits: `SciPy` sums the
//! gradient with its BLAS, in another order. The expected lines were printed by this script:
//!
//! ```text
//! import numpy as np
//! from scipy.optimize import least_squares
//! def rosenbrock(x): return np.array([10.0*(x[1]-x[0]*x[0]), 1.0-x[0]])
//! def saturation(p,t,y): return p[0]*t/(p[1]+t)-y
//! def rational(p,t,y): return (p[0]+p[1]*t)/(1.0+p[2]*t)-y
//! def show(name,start,r):
//!     print(name,start,repr(float(r.x[0])),repr(float(r.x[1])),repr(float(r.cost)),r.nfev,
//!     r.status,repr(float(r.jac[0,0])),f"{r.optimality:.3e}")
//! for start in (-1.2,0.5,2.0,30.0):
//!     show("rosenbrock",start,least_squares(rosenbrock,[start,1.0],method="lm"))
//! for m in (6,15):
//!     i=np.arange(m); t=0.3+0.7*i.astype(float)
//!     y=3.0*t/(1.5+t)+0.02*(((i*i*7)%11).astype(float)/5.0-1.0)
//!     for start in (0.5,1.0,4.0):
//!         show("saturation",start,least_squares(saturation,[start,1.0],method="lm",args=(t,y)))
//!         show("rational",start,least_squares(rational,[start,1.0,0.1],method="lm",args=(t,y),
//!     diff_step=1e-6,xtol=1e-12))
//! ```
//!
//! Then the edges: residuals that are not finite at the start raise `ValueError`, running out
//! of calls reports status 0, input `SciPy` rejects panics with its message, and a method
//! other than `"lm"` is a compile error.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const FITS: &str = r#"from optimize import LeastSquaresResult, least_squares


def rosenbrock(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([10.0 * (x[1] - x[0] * x[0]), 1.0 - x[0]])


def saturation(p: Array[f64, 1], t: Array[f64, 1], y: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * t / (p[1] + t) - y


def rational(p: Array[f64, 1], t: Array[f64, 1], y: Array[f64, 1]) -> Array[f64, 1]:
    return (p[0] + p[1] * t) / (1.0 + p[2] * t) - y


def show(name: str, start: f64, r: LeastSquaresResult):
    print(name, start, r.x[0], r.x[1], r.cost, r.nfev, r.status, r.jac[0, 0], f"{r.optimality:.3e}")


def main() -> Raises[None, ValueError]:
    for start in [-1.2, 0.5, 2.0, 30.0]:
        show("rosenbrock", start, least_squares(rosenbrock, Array([start, 1.0]), method="lm"))
    for m in [6, 15]:
        t: Array[f64, 1] = Array.zeros(m)
        y: Array[f64, 1] = Array.zeros(m)
        for i in range(m):
            t[i] = 0.3 + 0.7 * f64(i)
            y[i] = 3.0 * t[i] / (1.5 + t[i]) + 0.02 * (f64((i * i * 7) % 11) / 5.0 - 1.0)
        for start in [0.5, 1.0, 4.0]:
            fit = least_squares(
                saturation, Array([start, 1.0]), method="lm", args=(t.copy(), y.copy())
            )
            show("saturation", start, fit)
            fit = least_squares(
                rational, Array([start, 1.0, 0.1]), method="lm", args=(t.copy(), y.copy()),
                diff_step=1e-6, xtol=1e-12,
            )
            show("rational", start, fit)
"#;

/// [`FITS`] prints what `SciPy` prints.
#[test]
fn fits_give_scipys_bits() {
    let expected = concat!(
        "rosenbrock -1.2 1.0 1.0 0.0 21 1 -20.000000149011612 0.000e+00\n",
        "rosenbrock 0.5 1.0 1.0 0.0 3 1 -20.000000149011612 0.000e+00\n",
        "rosenbrock 2.0 1.0 1.0 0.0 3 1 -20.000000149011612 0.000e+00\n",
        "rosenbrock 30.0 1.0 1.0 0.0 4 1 -20.000000149011612 0.000e+00\n",
        "saturation 0.5 3.0355105500278166 1.5353180416700705 0.00046290193097490946 8 2 0.16345940637357292 3.587e-10\n",
        "rational 0.5 -0.042638216763005575 2.0832156157334687 0.0003119529772306352 8 2 0.8269792889836871 2.106e-10\n",
        "saturation 1.0 3.035510537673848 1.5353180254437793 0.0004629019309749202 7 2 0.1634594100552834 1.116e-09\n",
        "rational 1.0 -0.04263821809254043 2.0832156188681465 0.00031195297723062904 8 2 0.8269792904841353 2.072e-10\n",
        "saturation 4.0 3.035510535359305 1.5353180224465273 0.00046290193097492057 6 2 0.16345940882804658 1.016e-09\n",
        "rational 4.0 -0.042638217141561 2.083215616312125 0.0003119529772306274 8 2 0.8269792893931607 2.452e-10\n",
        "saturation 0.5 3.0056463083731373 1.4999980183063084 0.001153904056847291 10 2 0.1666668501024092 2.120e-10\n",
        "rational 0.5 -0.03965864164127681 2.073069156821384 0.0009322512105221454 8 2 0.8279665731968269 2.807e-09\n",
        "saturation 1.0 3.005646308092507 1.499998017634076 0.0011539040568472798 7 2 0.1666668501024092 3.875e-10\n",
        "rational 1.0 -0.03965864063995441 2.0730691544055473 0.0009322512105221308 8 2 0.8279665758610592 3.259e-09\n",
        "saturation 4.0 3.0056463082789966 1.4999980180792962 0.0011539040568472833 6 2 0.1666668501024092 2.402e-10\n",
        "rational 4.0 -0.039658636269670394 2.073069144279474 0.0009322512105221624 8 2 0.8279665761443183 5.004e-09\n",
    );
    prints("least-squares", FITS, expected).unwrap();
}

/// Residuals that are not finite at the start, and a fit that runs out of calls.
const EDGES: &str = r#"from optimize import least_squares


def line(p: Array[f64, 1]) -> Array[f64, 1]:
    return Array([p[0] - 1.0, p[1] / p[0]])


def main() -> Raises[None, ValueError]:
    try:
        least_squares(line, Array([0.0, 1.0]), method="lm")
    except ValueError as error:
        print(error.message)
    fit = least_squares(line, Array([2.0, 1.0]), method="lm", max_nfev=2)
    print(fit.status, fit.success, fit.nfev, fit.message)
    print(fit.njev is None, fit.active_mask[0], fit.active_mask[1])
"#;

/// [`EDGES`] give what `SciPy` gives.
#[test]
fn edges_follow_scipy() {
    let expected = concat!(
        "Residuals are not finite in the initial point.\n",
        "0 False 2 The maximum number of function evaluations is exceeded.\n",
        "True 0 0\n",
    );
    prints("least-squares-edges", EDGES, expected).unwrap();
}

/// The functions of [`EDGES`] with a `main` that runs `call`.
fn program(call: &str) -> String {
    let header = EDGES.split("def main").next().unwrap_or(EDGES);
    format!(
        "{header}def main() -> Raises[None, ValueError]:\n    fit = {call}\n    print(fit.cost)\n"
    )
}

/// Calls with input `SciPy` rejects, each with the report it stops with, where `SciPy` raises
/// `ValueError` with the same message (decision 0065 point 3).
const BAD_INPUT: [(&str, &str); 3] = [
    (
        "least_squares(line, Array([1.0, 1.0]), method=\"lm\", ftol=1e-20)",
        "panic: assertion failed: ftol >= EPSILON and xtol >= EPSILON and gtol >= EPSILON, ( \
         \"All tolerances must be higher than machine epsilon (2.22e-16) for method 'lm'.\" )\n  \
         --> <std>/optimize_least_squares.byn:143:5\n",
    ),
    (
        "least_squares(line, Array([1.0, 1.0]), method=\"lm\", max_nfev=0)",
        "panic: assertion failed: max_nfev > 0, \"`max_nfev` must be None or positive integer.\"\n  \
         --> <std>/optimize_least_squares.byn:147:9\n",
    ),
    (
        "least_squares(line, Array([1.0, 1.0, 1.0]), method=\"lm\")",
        "panic: assertion failed: m >= n, ( \"Method 'lm' doesn't work when the number of \
         residuals is less than the number of \" \"variables.\" )\n  \
         --> <std>/optimize_least_squares.byn:154:5\n",
    ),
];

/// Each call of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn input_scipy_rejects_panics() {
    for (index, (call, report)) in BAD_INPUT.iter().enumerate() {
        let directory = package(
            &format!("least-squares-panic-{index}"),
            &[("main.byn", &program(call))],
        )
        .unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{call}");
        assert_eq!(panic_report(&run), *report, "{call}");
    }
}

/// `method="trf"`, `SciPy`'s default, is not built: `least_squares` lists only `"lm"`.
#[test]
fn another_method_is_a_compile_error() {
    let call = "least_squares(line, Array([1.0, 1.0]), method=\"trf\")";
    let directory = package("least-squares-trf", &[("main.byn", &program(call))]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output),
        "error: `\"trf\"` is not a `method` that `least_squares` takes\n \
         --> main.byn:9:57\n  |\n\
         9 |     fit = least_squares(line, Array([1.0, 1.0]), method=\"trf\")\n  |  \
         \x20                                                      ^^^^^ not one of the listed \
         values\n  = note: `method` takes \"lm\"\n\n"
    );
}

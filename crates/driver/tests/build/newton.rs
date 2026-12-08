//! `optimize.newton` (roadmap 3.20.1), built and run: the secant method, Newton's method and
//! Halley's method from four starting points on a cubic with three constants give `SciPy`
//! 1.18.1's root, iteration count and call count to the last bit, two of them running out of
//! iterations. The functions use `+ - * /` alone, which round alike on every platform. The
//! expected lines were printed by this script:
//!
//! ```text
//! import warnings; warnings.simplefilter("ignore")
//! from scipy.optimize import newton
//! def cubic(x,c): return x*x*x-2.0*x-c
//! def cubic1(x,c): return 3.0*x*x-2.0
//! def cubic2(x,c): return 6.0*x
//! for x0 in (2.0,-1.0,0.5,10.0):
//!     for c in (5.0,0.0,-3.0):
//!         a,ra=newton(cubic,x0,args=(c,),full_output=True,disp=False)
//!         b,rb=newton(cubic,x0,args=(c,),fprime=cubic1,full_output=True,disp=False)
//!         h,rh=newton(cubic,x0,args=(c,),fprime=cubic1,fprime2=cubic2,full_output=True,disp=False)
//!         print(x0,c,repr(float(a)),ra.iterations,ra.function_calls,ra.converged,repr(float(b)),
//!     rb.iterations,rb.function_calls,rb.converged,repr(float(h)),rh.iterations,rh.function_calls,
//!     rh.converged,rh.method)
//! print(repr(float(newton(cubic,2.0,args=(5.0,),x1=2.5,tol=1e-12,rtol=1e-10))))
//! ```
//!
//! Then the failures, raised with `SciPy`'s messages, the panics for input `SciPy` rejects,
//! and the compile error for `fprime2` without `fprime`, which no overload takes (decision
//! 0067, amendment of 2026-12-05 for card 86).

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const ROOTS: &str = r"from optimize import newton


def cubic(x: f64, c: f64) -> f64:
    return x * x * x - 2.0 * x - c


def cubic1(x: f64, c: f64) -> f64:
    return 3.0 * x * x - 2.0


def cubic2(x: f64, c: f64) -> f64:
    return 6.0 * x


def main() -> Raises[None, RuntimeError]:
    for x0 in [2.0, -1.0, 0.5, 10.0]:
        for c in [5.0, 0.0, -3.0]:
            a, ra = newton(cubic, x0, args=(c,), full_output=True, disp=False)
            b, rb = newton(cubic, x0, args=(c,), fprime=cubic1, full_output=True, disp=False)
            h, rh = newton(cubic, x0, args=(c,), fprime=cubic1, fprime2=cubic2, full_output=True, disp=False)
            print(x0, c, a, ra.iterations, ra.function_calls, ra.converged, b, rb.iterations, rb.function_calls, rb.converged, h, rh.iterations, rh.function_calls, rh.converged, rh.method)
    print(newton(cubic, 2.0, args=(5.0,), x1=2.5, tol=1e-12, rtol=1e-10))
";

/// [`ROOTS`] prints what `SciPy` prints.
#[test]
fn newton_gives_scipys_bits() {
    let expected = concat!(
        "2.0 5.0 2.094551481542326 5 6 True 2.0945514815423265 4 8 True 2.0945514815423265 3 9 True halley\n",
        "2.0 0.0 1.4142135623731782 7 8 True 1.4142135623730951 6 12 True 1.414213562373095 4 12 True halley\n",
        "2.0 -3.0 -1.8932891963045955 12 13 True -1.8932891963044978 30 60 True -1.8932891963044978 12 36 True halley\n",
        "-1.0 5.0 2.0945514815423265 12 13 True 2.0945514815423265 7 14 True 2.0945514815423265 5 15 True halley\n",
        "-1.0 0.0 -1.4142135623730951 9 10 True -1.4142135623730951 7 14 True -1.414213562373095 5 15 True halley\n",
        "-1.0 -3.0 -1.8932891963044975 12 13 True -1.8932891963044978 9 18 True -1.8932891963044978 6 18 True halley\n",
        "0.5 5.0 2.094551481542323 12 13 True 2.0945514815423265 14 28 True 2.0945514815423265 13 39 True halley\n",
        "0.5 0.0 1.972152168021289e-30 6 7 True 0.0 5 10 True 0.0 4 12 True halley\n",
        "0.5 -3.0 -1.8932891963044978 11 12 True -2.2110836941215655 50 100 False -1.8932891963044978 8 24 True halley\n",
        "10.0 5.0 2.094551481542327 12 13 True 2.0945514815423265 9 18 True 2.0945514815423265 6 18 True halley\n",
        "10.0 0.0 1.4142135623730951 14 15 True 1.4142135623730951 10 20 True 1.414213562373095 7 21 True halley\n",
        "10.0 -3.0 -1.8932891963044978 28 29 True 6.952047449686749 50 100 False -1.8932891963045109 50 150 False halley\n",
        "2.094551481542327\n",
    );
    prints("newton", ROOTS, expected).unwrap();
}

/// A zero derivative, iterations running out and a secant that stops moving, each raising
/// `RuntimeError` with `SciPy`'s message, and the last estimate given with `disp=False`.
const FAILURES: &str = r"from optimize import newton


def flat(x: f64) -> f64:
    return x * x + 1.0


def slope(x: f64) -> f64:
    return 2.0 * x


def step(x: f64) -> f64:
    return 1.0 if x > 0.5 else 2.0


def main() -> Raises[None, RuntimeError]:
    try:
        newton(flat, 0.0, fprime=slope)
    except RuntimeError as error:
        print(error.message)
    try:
        newton(flat, 1.0, maxiter=3)
    except RuntimeError as error:
        print(error.message)
    try:
        newton(step, 2.0)
    except RuntimeError as error:
        print(error.message)
    try:
        newton(flat, 3.0, fprime=slope, fprime2=slope, maxiter=2)
    except RuntimeError as error:
        print(error.message)
    print(newton(step, 2.0, disp=False))
";

/// [`FAILURES`] raise `SciPy`'s errors with `SciPy`'s messages.
#[test]
fn failures_raise_scipys_errors() {
    let expected = concat!(
        "Derivative was zero. Failed to converge after 1 iterations, value is 0.0.\n",
        "Failed to converge after 3 iterations, value is 1.0006001200357866.\n",
        "Tolerance of 0.000300000000000189 reached. Failed to converge after 1 iterations, \
         value is 2.0003.\n",
        "Failed to converge after 2 iterations, value is -3.4285714285714306.\n",
        "2.00015\n",
    );
    prints("newton-failures", FAILURES, expected).unwrap();
}

/// Calls with input `SciPy` rejects, each with the report it stops with, where `SciPy` raises
/// `ValueError` with the same message (decision 0065 point 3).
const BAD_INPUT: [(&str, &str); 3] = [
    (
        "newton(flat, 1.0, tol=0.0)",
        "panic: assertion failed: tol > 0.0, f\"tol too small ({tol:g} <= 0)\"\n  \
         --> <std>/optimize_newton.byn:25:5\n",
    ),
    (
        "newton(flat, 1.0, fprime=slope, maxiter=0)",
        "panic: assertion failed: maxiter >= 1, \"maxiter must be greater than 0\"\n  \
         --> <std>/optimize_newton.byn:26:5\n",
    ),
    (
        "newton(flat, 1.0, x1=1.0)",
        "panic: assertion failed: x1 != x0, \"x1 and x0 must be different\"\n  \
         --> <std>/optimize_newton.byn:80:9\n",
    ),
];

/// The functions of [`FAILURES`], with `main` left for each test to write.
fn header() -> &'static str {
    FAILURES.split("def main").next().unwrap_or(FAILURES)
}

/// Each call of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn input_scipy_rejects_panics() {
    for (index, (call, report)) in BAD_INPUT.iter().enumerate() {
        let program = format!(
            "{}def main() -> Raises[None, RuntimeError]:\n    print({call})\n",
            header()
        );
        let directory =
            package(&format!("newton-panic-{index}"), &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{call}");
        assert_eq!(panic_report(&run), *report, "{call}");
    }
}

/// `fprime2` without `fprime` fits no overload, since Halley's requires both.
#[test]
fn fprime2_alone_is_a_compile_error() {
    let program = format!(
        "{}def main() -> Raises[None, RuntimeError]:\n    print(newton(flat, 1.0, fprime2=slope))\n",
        header()
    );
    let directory = package("newton-fprime2", &[("main.byn", &program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    let expected = concat!(
        "error: no overload of `newton` takes these arguments\n  --> main.byn:17:11\n   ",
        "|\n17 |     print(newton(flat, 1.0, fprime2=slope))\n   |           ",
        "^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits\n   = note: the overloads ",
        "are `def newton[*Ts](func: Callable[[f64, *Ts], f64], x0: f64, args: ",
        "tuple[*Ts] = (), tol: f64 = 1.48e-8, maxiter: int = 50, x1: f64 | None = None, ",
        "rtol: f64 = 0.0, full_output: Literal[False] = False, disp: bool = True) -> ",
        "Raises[f64, RuntimeError]`, `def newton[*Ts](func: Callable[[f64, *Ts], f64], ",
        "x0: f64, args: tuple[*Ts] = (), tol: f64 = 1.48e-8, maxiter: int = 50, x1: f64 ",
        "| None = None, rtol: f64 = 0.0, *, full_output: Literal[True], disp: bool = ",
        "True) -> Raises[tuple[f64, RootResults], RuntimeError]`, `def ",
        "newton[*Ts](func: Callable[[f64, *Ts], f64], x0: f64, args: tuple[*Ts] = (), ",
        "tol: f64 = 1.48e-8, maxiter: int = 50, rtol: f64 = 0.0, full_output: ",
        "Literal[False] = False, disp: bool = True, *, fprime: Callable[[f64, *Ts], ",
        "f64]) -> Raises[f64, RuntimeError]`, `def newton[*Ts](func: Callable[[f64, ",
        "*Ts], f64], x0: f64, args: tuple[*Ts] = (), tol: f64 = 1.48e-8, maxiter: int = ",
        "50, rtol: f64 = 0.0, *, fprime: Callable[[f64, *Ts], f64], full_output: ",
        "Literal[True], disp: bool = True) -> Raises[tuple[f64, RootResults], ",
        "RuntimeError]`, `def newton[*Ts](func: Callable[[f64, *Ts], f64], x0: f64, ",
        "args: tuple[*Ts] = (), tol: f64 = 1.48e-8, maxiter: int = 50, rtol: f64 = 0.0, ",
        "full_output: Literal[False] = False, disp: bool = True, *, fprime: ",
        "Callable[[f64, *Ts], f64], fprime2: Callable[[f64, *Ts], f64]) -> Raises[f64, ",
        "RuntimeError]`, `def newton[*Ts](func: Callable[[f64, *Ts], f64], x0: f64, ",
        "args: tuple[*Ts] = (), tol: f64 = 1.48e-8, maxiter: int = 50, rtol: f64 = 0.0, ",
        "*, fprime: Callable[[f64, *Ts], f64], fprime2: Callable[[f64, *Ts], f64], ",
        "full_output: Literal[True], disp: bool = True) -> Raises[tuple[f64, ",
        "RootResults], RuntimeError]`\n\n",
    );
    assert_eq!(stderr(&output), expected);
}

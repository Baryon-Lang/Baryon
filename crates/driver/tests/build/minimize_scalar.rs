//! `optimize.minimize_scalar` (roadmap 3.20.1), built and run: Brent's method, the
//! golden-section search and the bounded method on a quartic with three constants give `SciPy`
//! 1.18.1's `x`, `fun`, `nit`, `nfev`, `success`, `message` and `status` to the last bit, from
//! no bracket, two points and three, with each method's options, and when the search runs out
//! of iterations or finds no bracket. The functions use `+ - * /` alone, which round alike on
//! every platform. A bracket passed by position also checks that a positional argument never
//! fits a keyword-only parameter, so it does not fit the `"bounded"` overload. The expected
//! lines were printed by this script:
//!
//! ```text
//! import warnings; warnings.simplefilter("ignore")
//! from scipy.optimize import minimize_scalar
//! def quartic(x,c): return (x-c)*(x-c)*(x*x+1.0)+x
//! def show(r): print(repr(float(r.x)),repr(float(r.fun)),r.nit,r.nfev,r.success,
//!     r.message.replace("\n","|"),r.get("status"))
//! for c in (0.5,2.0,-3.0):
//!     show(minimize_scalar(quartic,args=(c,)))
//!     show(minimize_scalar(quartic,args=(c,),bracket=(-1.0,0.0)))
//!     show(minimize_scalar(quartic,args=(c,),bracket=(-5.0,c,5.0)))
//!     show(minimize_scalar(quartic,args=(c,),method="golden"))
//!     show(minimize_scalar(quartic,args=(c,),method="golden",bracket=(-5.0,c,5.0),tol=1e-6))
//!     show(minimize_scalar(quartic,args=(c,),bounds=(-4.0,4.0)))
//!     show(minimize_scalar(quartic,args=(c,),bounds=(1.0,4.0),method="bounded",
//!         options={"xatol":1e-9}))
//!     show(minimize_scalar(quartic,args=(c,),options={"xtol":1e-3,"maxiter":3}))
//!     show(minimize_scalar(quartic,args=(c,),bounds=(-4.0,4.0),options={"maxiter":5}))
//! def flat(x): return 1.0
//! show(minimize_scalar(flat))
//! show(minimize_scalar(flat,method="golden",bracket=(2.0,3.0)))
//! ```
//!
//! Then the errors `SciPy` raises when no bracket is found or three points do not bracket a
//! minimum, and the panics for input `SciPy` rejects.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const MINIMA: &str = r#"from optimize import MinimizeScalarResult, minimize_scalar


def quartic(x: f64, c: f64) -> f64:
    return (x - c) * (x - c) * (x * x + 1.0) + x


def flat(x: f64) -> f64:
    return 1.0


def show(r: MinimizeScalarResult):
    print(r.x, r.fun, r.nit, r.nfev, r.success, r.message.replace("\n", "|"), r.status)


def main() -> Raises[None, ValueError | RuntimeError]:
    for c in [0.5, 2.0, -3.0]:
        show(minimize_scalar(quartic, args=(c,)))
        show(minimize_scalar(quartic, [-1.0, 0.0], args=(c,)))
        show(minimize_scalar(quartic, [-5.0, c, 5.0], args=(c,)))
        show(minimize_scalar(quartic, args=(c,), method="golden"))
        show(minimize_scalar(quartic, [-5.0, c, 5.0], args=(c,), method="golden", tol=1e-6))
        show(minimize_scalar(quartic, bounds=(-4.0, 4.0), args=(c,)))
        show(minimize_scalar(quartic, bounds=(1.0, 4.0), args=(c,), method="bounded", xatol=1e-9))
        show(minimize_scalar(quartic, args=(c,), xtol=1e-3, maxiter=3))
        show(minimize_scalar(quartic, bounds=(-4.0, 4.0), args=(c,), maxiter=5))
    show(minimize_scalar(flat))
    show(minimize_scalar(flat, [2.0, 3.0], method="golden"))
"#;

/// [`MINIMA`] prints what `SciPy` prints.
#[test]
fn every_method_gives_scipys_bits() {
    let expected = concat!(
        "-1.4397485885835994e-09 0.24999999999999994 25 28 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.48e-08 ) None\n",
        "1.2267496042625782e-11 0.24999999999999997 11 14 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.48e-08 ) None\n",
        "-5.865845605265163e-11 0.24999999999999994 17 20 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.48e-08 ) None\n",
        "4.162124412531723e-09 0.25 79 84 True |Optimization terminated successfully;|The \
         returned value satisfies the termination criteria|(using xtol = \
         1.4901161193847656e-08 ) None\n",
        "-3.5654521983532002e-09 0.24999999999999994 73 78 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1e-06 ) None\n",
        "-1.4559496591450423e-06 0.25000000000264977 12 12 True Solution found. 0\n",
        "1.0000000218745844 1.5000000765610473 39 39 True Solution found. 0\n",
        "0.0 0.25 3 6 False |Maximum number of iterations exceeded None\n",
        "0.09932731067103773 0.2614497748091994 5 5 False Maximum number of function calls \
         reached. 1\n",
        "1.8846461769894916 1.9452159378146034 12 15 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.48e-08 ) None\n",
        "1.884646165215244 1.945215937814604 12 17 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.48e-08 ) None\n",
        "1.8846461757697972 1.9452159378146034 13 16 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.48e-08 ) None\n",
        "1.8846461823777645 1.9452159378146034 37 42 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.4901161193847656e-08 ) None\n",
        "1.8846457391421532 1.9452159378153122 31 36 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1e-06 ) None\n",
        "1.884647412073309 1.9452159378202396 13 13 True Solution found. 0\n",
        "1.884646176964463 1.9452159378146034 11 11 True Solution found. 0\n",
        "1.9999999844527365 1.9999999844527376 3 6 False |Maximum number of iterations \
         exceeded None\n",
        "1.7830871111406632 1.979732885416578 5 5 False Maximum number of function calls \
         reached. 1\n",
        "-3.047911995373557 -3.0242912238147346 12 17 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.48e-08 ) None\n",
        "-3.0479119990573857 -3.0242912238147346 12 16 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.48e-08 ) None\n",
        "-3.0479119967755195 -3.0242912238147346 13 16 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.48e-08 ) None\n",
        "-3.04791199912484 -3.0242912238147346 37 44 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1.4901161193847656e-08 ) None\n",
        "-3.047911530019567 -3.024291223812339 29 34 True |Optimization terminated \
         successfully;|The returned value satisfies the termination criteria|(using xtol = \
         1e-06 ) None\n",
        "-3.0479121137110585 -3.024291223814592 14 14 True Solution found. 0\n",
        "1.0000000191577185 33.00000093872823 39 39 True Solution found. 0\n",
        "-3.2247967402610582 -2.6487486569598913 3 8 False |Maximum number of iterations \
         exceeded None\n",
        "-2.951251148623019 -2.928176091396708 5 5 False Maximum number of function calls \
         reached. 1\n",
        "0.0 1.0 0 3 False The algorithm terminated without finding a valid bracket. Consider \
         trying different initial points. None\n",
        "2.0 1.0 0 3 False The algorithm terminated without finding a valid bracket. Consider \
         trying different initial points. None\n",
    );
    prints("minimize-scalar", MINIMA, expected).unwrap();
}

/// The function the error tests call, with `main` left for each test to write.
const HEADER: &str = r"import math
from optimize import minimize_scalar


def line(x: f64) -> f64:
    return 2.0 * x


";

/// A program whose `main` calls `call` and prints the error it raises.
fn caught(call: &str) -> String {
    format!(
        "{HEADER}def main():\n    try:\n        found = {call}\n        print(found.x)\n    \
         except ValueError as error:\n        print(error.message)\n    except RuntimeError \
         as error:\n        print(error.message)\n"
    )
}

/// A walk downhill that never turns raises `RuntimeError`, and three points whose middle one
/// is not the lowest raise `ValueError`, each with `SciPy`'s message.
#[test]
fn failures_raise_scipys_errors() {
    let walk = "No valid bracket was found before the iteration limit was reached. Consider \
                trying different initial points or increasing `maxiter`.\n";
    prints(
        "minimize-scalar-walk",
        &caught("minimize_scalar(line)"),
        walk,
    )
    .unwrap();
    let three = "Bracketing values (xa, xb, xc) do not fulfill this requirement: (f(xb) < \
                 f(xa)) and (f(xb) < f(xc))\n";
    let call = "minimize_scalar(line, [0.0, 1.0, 2.0], method=\"golden\")";
    prints("minimize-scalar-three", &caught(call), three).unwrap();
}

/// Calls with input `SciPy` rejects, each with the report it stops with, where `SciPy` raises
/// `ValueError` with the same message (decision 0065 point 3).
const BAD_INPUT: [(&str, &str); 8] = [
    (
        "minimize_scalar(line, xtol=-1.0)",
        "panic: assertion failed: tolerance >= 0.0, f\"tolerance should be >= 0, got \
         {tolerance}\"\n  --> <std>/optimize_minimize_scalar.byn:348:5\n",
    ),
    (
        "minimize_scalar(line, [0.0, 1.0, 2.0, 3.0])",
        "panic: assertion failed: length == 2 or length == 3, \"Bracketing interval must be \
         length 2 or 3 sequence.\"\n  --> <std>/optimize_bracket.byn:106:5\n",
    ),
    (
        "minimize_scalar(line, [0.0, 3.0, 2.0])",
        "panic: assertion failed: xa < xb and xb < xc, ( \"Bracketing values (xa, xb, xc) do \
         not fulfill this requirement: (xa < xb) and (xb < xc)\" )\n  --> \
         <std>/optimize_bracket.byn:114:5\n",
    ),
    (
        "minimize_scalar(line, bounds=(0.0, math.inf))",
        "panic: assertion failed: math.isfinite(x1) and math.isfinite(x2), \"Optimization \
         bounds must be finite scalars.\"\n  --> <std>/optimize_minimize_scalar.byn:246:5\n",
    ),
    (
        "minimize_scalar(line, bounds=(1.0, 0.0))",
        "panic: assertion failed: x1 <= x2, \"The lower bound exceeds the upper bound.\"\n  \
         --> <std>/optimize_minimize_scalar.byn:247:5\n",
    ),
    (
        "minimize_scalar(line, bounds=(-1e308, 1e308))",
        "panic: assertion failed: math.isfinite(x2 - x1), \"The bounds are too far apart: their \
         distance overflows f64.\"\n  --> <std>/optimize_minimize_scalar.byn:248:5\n",
    ),
    (
        "minimize_scalar(line, [0.0, 2.0], method=\"golden\", tol=math.nan)",
        "panic: assertion failed: tolerance >= 0.0, f\"tolerance should be >= 0, got \
         {tolerance}\"\n  --> <std>/optimize_minimize_scalar.byn:372:5\n",
    ),
    (
        "minimize_scalar(line, bounds=(0.0, 1.0), tol=-1.0)",
        "panic: assertion failed: tolerance >= 0.0, f\"tolerance should be >= 0, got \
         {tolerance}\"\n  --> <std>/optimize_minimize_scalar.byn:396:5\n",
    ),
];

/// Each call of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn input_scipy_rejects_panics() {
    for (index, (call, report)) in BAD_INPUT.iter().enumerate() {
        let program = format!(
            "{HEADER}def main() -> Raises[None, ValueError | RuntimeError]:\n    found = \
             {call}\n    print(found.x)\n"
        );
        let directory = package(
            &format!("minimize-scalar-panic-{index}"),
            &[("main.byn", &program)],
        )
        .unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{call}");
        assert_eq!(panic_report(&run), *report, "{call}");
    }
}

/// `bounds` belongs to `"bounded"` alone, so `"golden"` with `bounds` is a compile error, where
/// `SciPy` raises `ValueError`.
#[test]
fn bounds_with_golden_is_a_compile_error() {
    let program = format!(
        "{HEADER}def main() -> Raises[None, ValueError | RuntimeError]:\n    found = \
         minimize_scalar(line, bounds=(0.0, 1.0), method=\"golden\")\n    print(found.x)\n"
    );
    let directory = package("minimize-scalar-golden-bounds", &[("main.byn", &program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    let expected = concat!(
        "error: `minimize_scalar` has no parameter `bounds`\n",
        "  --> main.byn:10:35\n",
        "   |\n",
        "10 |     found = minimize_scalar(line, bounds=(0.0, 1.0), method=\"golden\")\n",
        "   |                                   ^^^^^^ unknown parameter\n\n",
    );
    assert_eq!(stderr(&output), expected);
}

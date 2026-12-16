//! `quad` with `weight=` (roadmap 3.19.5), built and run: each of `SciPy`'s seven weights,
//! chosen when compiling from the literal (decision 0065, amendment of 2026-12-02), runs
//! QUADPACK's QAWO, QAWF, QAWC or QAWS and gives `SciPy` 1.18.1's integral and error estimate,
//! raises `IntegrationError` with `SciPy`'s message where `SciPy` warns, and panics with
//! `SciPy`'s message where it raises `ValueError`. A weight that is not a literal, an unknown
//! weight, `points=` beside one, or no `wvar=` is a compile error.
//!
//! The integrands use additions, multiplications and divisions alone, but the weights call
//! `cos`, `sin`, `pow` and `log`, which glibc rounds as `SciPy` saw them on Linux and other
//! systems' libraries may not. On Linux the output must be `SciPy`'s to the bit; elsewhere each
//! number must be within a relative 1e-9 of it and each message the same. The expected lines
//! were printed by `SciPy` for the same calls, with each `IntegrationWarning` turned into an
//! error and its message printed with `|` for each line break.

use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program: seventeen calls that succeed, then four that raise.
const PROGRAM: &str = r#"from math import inf
from integrate import IntegrationError, quad


def bump(x: f64, k: f64) -> f64:
    return 1.0 / (1.0 + k * x * x)


def tail(x: f64, k: f64) -> f64:
    return 1.0 / (k + x * x * x * x)


def fails(case: int) -> Raises[tuple[f64, f64], IntegrationError]:
    if case == 0:
        return quad(bump, 0.582, inf, (0.44,), weight="cos", wvar=36.079, limlst=10)
    if case == 1:
        return quad(tail, -inf, 0.926, (1.978,), weight="sin", wvar=30.741, limit=3)
    if case == 2:
        return quad(bump, -1.546, 1.754, (2.957,), weight="alg", wvar=(0.154, -0.826), limit=3)
    return quad(bump, 1.465, 5.305, (0.811,), weight="cos", wvar=-10.73, limit=1)


def main() -> Raises[None, IntegrationError]:
    print(quad(tail, 0.0, 10.0, (1.0,), weight="cos", wvar=3.0))
    print(quad(bump, -1.0, 4.0, (0.5,), weight="sin", wvar=7.0))
    print(quad(bump, 4.0, -1.0, (0.5,), weight="sin", wvar=-7.0))
    print(quad(tail, 0.0, inf, (0.5,), weight="cos", wvar=2.0))
    print(quad(bump, 1.0, inf, (2.0,), weight="sin", wvar=1.5))
    print(quad(bump, -inf, -1.0, (2.0,), weight="sin", wvar=1.5))
    print(quad(bump, -inf, 0.5, (2.0,), weight="cos", wvar=0.75))
    print(quad(bump, 3.0, -2.0, (1.0,), weight="cauchy", wvar=0.5))
    print(quad(bump, 0.0, 1.0, (1.0,), weight="alg", wvar=(-0.5, 0.25)))
    print(quad(bump, 0.0, 2.0, (1.0,), weight="alg-loga", wvar=(0.5, -0.5)))
    print(quad(bump, 0.0, 2.0, (1.0,), weight="alg-logb", wvar=(0.0, 0.0)))
    print(quad(bump, 1.0, 2.0, (3.0,), weight="alg-log", wvar=(1.5, 2.0)))
    print(quad(tail, 2.0, 2.0, (1.0,), weight="cauchy", wvar=1.0))
    print(quad(bump, -inf, -1.0, (2.0,), weight="sin", wvar=0.0))
    print(quad(bump, 2.0, inf, (1.0,), weight="cos", wvar=0.0))
    print(quad(bump, -inf, -1.0, (2.0,), weight="cos", wvar=0.0))
    print(quad(tail, inf, 0.5, (1.5,), weight="cos", wvar=0.0, epsabs=1e-12))
    for case in range(4):
        try:
            print(fails(case))
        except IntegrationError as error:
            print(error.message.replace("\n", "|"))
"#;

/// `SciPy`'s lines for [`PROGRAM`]: QAWO with cos, with sin and with sin backwards, four runs
/// of QAWF, the last two from −∞, QAWC backwards, the four QAWS weights, an empty interval and
/// the sine at ω = 0 from −∞; the cosine at ω = 0 to ∞, from −∞ and backwards, which
/// integrates from the finite limit as QUADPACK's Fortran does, where `SciPy` starts from 0
/// (card 76), so these three lines are `SciPy`'s `quad(f, a, inf, epsrel=0)` and
/// `quad(f, -inf, b, epsrel=0)`, the same QAGI; then QAWF out of cycles, QAWF with a failed
/// cycle, and QAWS and QAWO out of subintervals.
const SCIPY: &str = concat!(
    "(0.04378756833952757, 5.494976101111252e-10)\n",
    "(0.09239350611917548, 2.6967619367390245e-10)\n",
    "(0.09239350611917548, 2.6967619367390245e-10)\n",
    "(0.7396249820924239, 1.4818046275413415e-08)\n",
    "(0.10194756983783437, 7.296547672182767e-09)\n",
    "(-0.10194756983783437, 7.296547672182767e-09)\n",
    "(1.079719659613954, 4.160575382203421e-09)\n",
    "(1.219736668300916, 1.0947235088251414e-08)\n",
    "(1.5590927730778565, 2.7174913318941334e-14)\n",
    "(0.018470763089365683, 1.2763281596640408e-12)\n",
    "(0.08234516931351493, 7.291878437250656e-11)\n",
    "(0.003005490119086428, 1.927568295300085e-17)\n",
    "(0.0, 0.0)\n",
    "(0.0, 0.0)\n",
    "(0.4636476090008061, 4.110950821070726e-10)\n",
    "(0.43520987568355163, 1.1824270485348963e-14)\n",
    "(-0.48885831151308057, 1.3200222708797059e-14)\n",
    "The maximum number of cycles allowed has been achieved., e.e.|  of subintervals ",
    "(a+(k-1)c, a+kc) where c = (2*int(abs(omega)+1))|  *pi/abs(omega), for k = 1, 2, ..., ",
    "lst.  One can allow more cycles by increasing the value of limlst.  Look at ",
    "info['ierlst'] with full_output=1.\n",
    "Bad integrand behavior occurs within one or more of the cycles.|  Location and type of ",
    "the difficulty involved can be determined from |  the vector info['ierlist'] obtained ",
    "with full_output=1.\n",
    "The maximum number of subdivisions (3) has been achieved.|  If increasing the limit ",
    "yields no improvement it is advised to analyze |  the integrand in order to determine the ",
    "difficulties.  If the position of a |  local difficulty can be determined (singularity, ",
    "discontinuity) one will |  probably gain from splitting up the interval and calling the ",
    "integrator |  on the subranges.  Perhaps a special-purpose integrator should be used.\n",
    "The maximum number of subdivisions (1) has been achieved.|  If increasing the limit ",
    "yields no improvement it is advised to analyze |  the integrand in order to determine the ",
    "difficulties.  If the position of a |  local difficulty can be determined (singularity, ",
    "discontinuity) one will |  probably gain from splitting up the interval and calling the ",
    "integrator |  on the subranges.  Perhaps a special-purpose integrator should be used.\n",
);

/// The two numbers of a printed `(integral, error)` line, or `None` for a message.
fn pair(line: &str) -> Option<(f64, f64)> {
    let inside = line.strip_prefix('(')?.strip_suffix(')')?;
    let (integral, error) = inside.split_once(", ")?;
    Some((integral.parse().ok()?, error.parse().ok()?))
}

/// Each weight gives `SciPy`'s integral and error, and each failure its message: to the bit on
/// Linux, and to a relative 1e-9 where the mathematical library may round differently.
#[test]
fn weights_give_scipys_results() {
    let directory = package("quad-weights", &[("main.byn", PROGRAM)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    let printed = String::from_utf8_lossy(&ran.stdout);
    if cfg!(target_os = "linux") {
        assert_eq!(printed, SCIPY);
        return;
    }
    assert_eq!(printed.lines().count(), SCIPY.lines().count(), "{printed}");
    for (found, expected) in printed.lines().zip(SCIPY.lines()) {
        match (pair(found), pair(expected)) {
            (Some(found), Some(expected)) => {
                for (got, want) in [(found.0, expected.0), (found.1, expected.1)] {
                    assert!((got - want).abs() <= 1e-9 * want.abs(), "{got} {want}");
                }
            }
            _ => assert_eq!(found, expected),
        }
    }
}

/// Input `SciPy` rejects with `ValueError` panics with its message: each line is a call and
/// the report it stops with.
const BAD_INPUT: [(&str, &str); 12] = [
    (
        "quad(bump, -inf, inf, (1.0,), weight=\"cos\", wvar=2.0)",
        "panic: assertion failed: not (low == -inf and high == inf), ( \
         \"Cannot integrate with this weight from -Inf to +Inf.\" )\n  \
         --> <std>/integrate_quad_weight.byn:112:5\n",
    ),
    (
        "quad(bump, 0.0, inf, (1.0,), weight=\"cauchy\", wvar=2.0)",
        "panic: assertion failed: not (low == -inf or high == inf), ( \
         \"Cannot integrate with this weight over an infinite interval.\" )\n  \
         --> <std>/integrate_quad_weight.byn:228:5\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"cauchy\", wvar=2.0)",
        "panic: assertion failed: wvar != low and wvar != high, ( \
         \"Parameter 'wvar' must not equal integration limits 'a' or 'b'.\" )\n  \
         --> <std>/integrate_quad_weight.byn:236:9\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"alg\", wvar=(-1.5, 0.0))",
        "panic: assertion failed: not (min(alpha, beta) < -1.0), ( \
         \"wvar parameters (alpha, beta) must both be >= -1.\" )\n  \
         --> <std>/integrate_quad_weight.byn:359:9\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"alg\", wvar=(-1.0, 0.0))",
        "panic: assertion failed: False, \"The input is invalid.\"\n  \
         --> <std>/integrate_quad_weight.byn:362:9\n",
    ),
    (
        "quad(bump, 0.0, inf, (1.0,), weight=\"sin\", wvar=2.0, epsabs=0.0)",
        "panic: assertion failed: not cycles, ( \
         \"Sine or cosine weighted integrals with infinite domain must have 'epsabs'>0.\" )\n  \
         --> <std>/integrate_quad_weight.byn:164:9\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"cos\", wvar=2.0, epsabs=0.0, epsrel=1e-30)",
        "panic: assertion failed: not tight, ( \
         \"If 'epsabs'<=0, 'epsrel' must be greater than both 5e-29 and 50*(machine \
         epsilon).\" )\n  \
         --> <std>/integrate_quad_weight.byn:161:9\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"cos\", wvar=2.0, maxp1=0)",
        "panic: assertion failed: maxp1 >= 1, \"Chebyshev moment limit maxp1 must be >=1.\"\n  \
         --> <std>/integrate_quad_weight.byn:168:5\n",
    ),
    (
        "quad(bump, 0.0, inf, (1.0,), weight=\"sin\", wvar=2.0, limlst=2)",
        "panic: assertion failed: not cycles, \"Cycle limit limlst must be >=3.\"\n  \
         --> <std>/integrate_quad_weight.byn:169:5\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"alg-log\", wvar=(0.5, 0.5), limit=1)",
        "panic: assertion failed: False, \"The input is invalid.\"\n  \
         --> <std>/integrate_quad_weight.byn:362:9\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"cauchy\", wvar=nan)",
        "panic: assertion failed: not isnan(wvar), \"Parameter 'wvar' must not be NaN.\"\n  \
         --> <std>/integrate_quad_weight.byn:222:5\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"alg\", wvar=(nan, 0.0))",
        "panic: assertion failed: not (isnan(alpha) or isnan(beta)), \"wvar parameters (alpha, \
         beta) must not be NaN.\"\n  --> <std>/integrate_quad_weight.byn:344:5\n",
    ),
];

/// The start of each program of [`BAD_INPUT`] and of [`COMPILE_ERRORS`]: the imports and the
/// integrand, with `main`'s header.
const HEADER: &str = "\
from math import inf, nan
from integrate import IntegrationError, quad


def bump(x: f64, k: f64) -> f64:
    return 1.0 / (1.0 + k * x * x)


def main() -> Raises[None, IntegrationError]:
    kind = \"cos\"
    print(";

/// Each call of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn input_scipy_rejects_panics() {
    for (index, (call, report)) in BAD_INPUT.iter().enumerate() {
        let program = format!("{HEADER}{call})\n");
        let directory = package(
            &format!("quad-weight-panic-{index}"),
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

/// Calls the checker rejects, each with the start of its report: a weight held in a variable,
/// an unknown weight, no `wvar=`, a `wvar` of the wrong type and `points=` beside a weight. A
/// written weight picks its overload (decision 0067, amendment of 2026-12-05), so the last
/// three are reported as calls of that overload, which takes `wvar` and no `points`.
const COMPILE_ERRORS: [(&str, &str); 5] = [
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=kind, wvar=2.0)",
        "error: the `weight` of `quad` must be written as a literal\n  \
         --> main.byn:11:47\n   |\n\
         11 |     print(quad(bump, 0.0, 2.0, (1.0,), weight=kind, wvar=2.0))\n   |  \
         \x20                                            ^^^^ not a literal\n   = note: \
         `weight` takes \"cos\", \"sin\", \"cauchy\", \"alg\", \"alg-loga\", \"alg-logb\", \
         \"alg-log\"\n\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"tan\", wvar=2.0)",
        "error: `\"tan\"` is not a `weight` that `quad` takes\n  \
         --> main.byn:11:47\n   |\n\
         11 |     print(quad(bump, 0.0, 2.0, (1.0,), weight=\"tan\", wvar=2.0))\n   |  \
         \x20                                            ^^^^^ not one of the listed values\n   \
         = note: `weight` takes \"cos\", \"sin\", \"cauchy\", \"alg\", \"alg-loga\", \
         \"alg-logb\", \"alg-log\"\n\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"alg\")",
        "error: `quad` is missing the argument `wvar`\n  \
         --> main.byn:11:11\n   |\n\
         11 |     print(quad(bump, 0.0, 2.0, (1.0,), weight=\"alg\"))\n   |  \
         \x20        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing arguments\n\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"cos\", wvar=(1.0, 2.0))",
        "error: `wvar` has type `f64` here, found `tuple[f64, f64]`\n  \
         --> main.byn:11:59\n   |\n\
         11 |     print(quad(bump, 0.0, 2.0, (1.0,), weight=\"cos\", wvar=(1.0, 2.0)))\n   |  \
         \x20                                                        ^^^^^^^^^^ type \
         `tuple[f64, f64]`\n\n",
    ),
    (
        "quad(bump, 0.0, 2.0, (1.0,), weight=\"cos\", wvar=2.0, points=[1.0])",
        "error: `quad` has no parameter `points`\n  \
         --> main.byn:11:64\n   |\n\
         11 |     print(quad(bump, 0.0, 2.0, (1.0,), weight=\"cos\", wvar=2.0, points=[1.0]))\n   \
         |                                                                ^^^^^^ unknown \
         parameter\n\n",
    ),
];

/// Each call of [`COMPILE_ERRORS`] fails to build with its report and nothing else.
#[test]
fn a_weight_the_checker_cannot_route_is_a_compile_error() {
    for (index, (call, report)) in COMPILE_ERRORS.iter().enumerate() {
        let program = format!("{HEADER}{call})\n");
        let directory = package(
            &format!("quad-weight-error-{index}"),
            &[("main.byn", &program)],
        )
        .unwrap();
        let (output, _) = baryon_build(&directory).unwrap();
        assert!(!output.status.success(), "{call}");
        assert_eq!(stderr(&output), *report, "{call}");
    }
}

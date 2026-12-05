//! `optimize`'s bracketing root finders (roadmap 3.20.1), built and run: `brentq`, `brenth`,
//! `ridder` and `bisect` on four functions, two brackets each and five sets of tolerances, the
//! last of which runs out of iterations, give `SciPy` 1.18.1's root, iteration count and call
//! count to the last bit. The functions use `+ - * /` alone, which round alike on every
//! platform. The expected lines were printed by this script:
//!
//! ```text
//! from scipy.optimize import bisect, brenth, brentq, ridder
//! def cubic(x): return x*x*x-2.0*x-5.0
//! def quintic(x,c,k): return x*x*x*x*x-c*x+k
//! def rational(x,c,k): return (x-c)/(1.0+x*x)-k
//! def triple(x,c,k): return (x-c)*(x-c)*(x-c)+k*(x-c)
//! cases=[("cubic",(),2.0,3.0),("cubic",(),-4.0,7.5),
//!   ("quintic",(3.0,1.0),0.0,1.0),("quintic",(3.0,1.0),-2.0,-1.0),
//!   ("rational",(0.25,0.1),-1.0,3.0),("rational",(2.0,-0.2),0.0,40.0),
//!   ("triple",(1.0/3.0,0.0),-1.0,2.0),("triple",(0.7,1e-9),0.1,5.0)]
//! tols=[(2e-12,8.881784197001252e-16,100),(1e-6,1e-10,100),
//!   (1e-15,8.881784197001252e-16,500),(0.1,1e-3,100),(1e-12,8.881784197001252e-16,4)]
//! fs={"cubic":cubic,"quintic":quintic,"rational":rational,"triple":triple}
//! for name,args,a,b in cases:
//!     for xt,rt,mi in tols:
//!         line=[name]
//!         for m in (brentq,brenth,ridder,bisect):
//!             x,r=m(fs[name],a,b,args=args,xtol=xt,rtol=rt,maxiter=mi,
//!                   full_output=True,disp=False)
//!             line+=[repr(x),str(r.iterations),str(r.function_calls),str(r.converged)]
//!         print(" ".join(line))
//! ```
//!
//! Then the failures: ends of the same sign and a NaN raise `ValueError`, running out of
//! iterations raises `RuntimeError`, and a tolerance no search can use panics, each with
//! `SciPy`'s message; `full_output` held in a variable is a compile error.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const ROOTS: &str = r#"from optimize import bisect, brenth, brentq, ridder


def cubic(x: f64) -> f64:
    return x * x * x - 2.0 * x - 5.0


def quintic(x: f64, c: f64, k: f64) -> f64:
    return x * x * x * x * x - c * x + k


def rational(x: f64, c: f64, k: f64) -> f64:
    return (x - c) / (1.0 + x * x) - k


def triple(x: f64, c: f64, k: f64) -> f64:
    return (x - c) * (x - c) * (x - c) + k * (x - c)


def row[*Ts](
    name: str, f: Callable[[f64, *Ts], f64], a: f64, b: f64, args: tuple[*Ts]
) -> Raises[None, ValueError | RuntimeError]:
    # Each tolerance: xtol, rtol and maxiter, the last running out of iterations.
    tolerances = [
        (2e-12, 8.881784197001252e-16, 100),
        (1e-6, 1e-10, 100),
        (1e-15, 8.881784197001252e-16, 500),
        (0.1, 1e-3, 100),
        (1e-12, 8.881784197001252e-16, 4),
    ]
    for xtol, rtol, limit in tolerances:
        x1, r1 = brentq(f, a, b, args, xtol, rtol, limit, full_output=True, disp=False)
        x2, r2 = brenth(f, a, b, args, xtol, rtol, limit, full_output=True, disp=False)
        x3, r3 = ridder(f, a, b, args, xtol, rtol, limit, full_output=True, disp=False)
        x4, r4 = bisect(f, a, b, args, xtol, rtol, limit, full_output=True, disp=False)
        line = f"{name} {x1} {r1.iterations} {r1.function_calls} {r1.converged}"
        line = line + f" {x2} {r2.iterations} {r2.function_calls} {r2.converged}"
        line = line + f" {x3} {r3.iterations} {r3.function_calls} {r3.converged}"
        print(line + f" {x4} {r4.iterations} {r4.function_calls} {r4.converged}")


def main() -> Raises[None, ValueError | RuntimeError]:
    row("cubic", cubic, 2.0, 3.0, ())
    row("cubic", cubic, -4.0, 7.5, ())
    row("quintic", quintic, 0.0, 1.0, (3.0, 1.0))
    row("quintic", quintic, -2.0, -1.0, (3.0, 1.0))
    row("rational", rational, -1.0, 3.0, (0.25, 0.1))
    row("rational", rational, 0.0, 40.0, (2.0, -0.2))
    row("triple", triple, -1.0, 2.0, (1.0 / 3.0, 0.0))
    row("triple", triple, 0.1, 5.0, (0.7, 1e-9))
"#;

/// [`ROOTS`] prints what `SciPy` prints.
#[test]
fn roots_give_scipys_bits() {
    let expected = concat!(
        "cubic 2.094551481542327 7 8 True 2.0945514815423265 7 8 True 2.094551481543327 6 14 True 2.0945514815412025 39 41 True\n",
        "cubic 2.0945514674640098 6 7 True 2.094551478036213 6 7 True 2.0945519674730457 4 10 True 2.0945520401000977 20 22 True\n",
        "cubic 2.094551481542327 7 8 True 2.0945514815423265 7 8 True 2.094551481542328 6 14 True 2.094551481542327 49 51 True\n",
        "cubic 2.1098529411764706 3 4 True 2.1098529411764706 3 4 True 2.14356859888448 2 6 True 2.0625 4 6 True\n",
        "cubic 2.0945514674640098 4 6 False 2.094551478036213 4 6 False 2.0945514815374606 4 10 False 2.0625 4 6 False\n",
        "cubic 2.094551481542013 14 15 True 2.0945514815423083 14 15 True 2.0945514815433244 9 20 True 2.0945514815429647 43 45 True\n",
        "cubic 2.0945514459393717 13 14 True 2.094551473809797 13 14 True 2.0945519656705778 7 16 True 2.09455206990242 24 26 True\n",
        "cubic 2.0945514815423265 15 16 True 2.0945514815423265 15 16 True 2.094551481542328 10 22 True 2.0945514815423287 52 54 True\n",
        "cubic 2.0905157208495604 11 12 True 2.09131814621472 11 12 True 2.1350562018389803 4 10 True 2.01953125 7 9 True\n",
        "cubic 3.0857153137595463 4 6 False 3.066080635127528 4 6 False 2.0941148894589494 4 10 False 1.75 4 6 False\n",
        "quintic 0.33473414194335666 8 9 True 0.33473414194335416 8 9 True 0.3347341419443515 6 14 True 0.33473414194486395 39 41 True\n",
        "quintic 0.3347341404249708 7 8 True 0.334734141186995 7 8 True 0.3347344567971141 4 10 True 0.3347349166870117 20 22 True\n",
        "quintic 0.3347341419433527 8 9 True 0.33473414194335266 9 10 True 0.3347341419433527 6 14 True 0.33473414194335316 50 52 True\n",
        "quintic 0.33717774762550884 4 5 True 0.33680375140204755 4 5 True 0.33792695341558254 2 6 True 0.3125 4 6 True\n",
        "quintic 0.3347546954101039 4 6 False 0.3347490065466334 4 6 False 0.3347341419097897 4 10 False 0.3125 4 6 False\n",
        "quintic -1.3887919844072543 11 12 True -1.3887919844072516 10 11 True -1.3887919844080232 5 12 True -1.3887919844073622 39 41 True\n",
        "quintic -1.3887920697854788 9 10 True -1.3887919845403671 9 10 True -1.3887924815159258 4 10 True -1.3887910842895508 20 22 True\n",
        "quintic -1.3887919844072543 11 12 True -1.388791984407254 11 12 True -1.3887919844072543 500 1002 False -1.3887919844072538 49 51 True\n",
        "quintic -1.3642257036008336 6 7 True -1.3956045709010643 5 6 True -1.4318111702378677 2 6 True -1.4375 4 6 True\n",
        "quintic -1.4149331701859267 4 6 False -1.3956045709010643 4 6 False -1.388791984407024 4 10 False -1.4375 4 6 False\n",
        "rational 0.3631907522521482 11 12 True 0.36319075225214814 11 12 True 0.363190752253148 6 14 True 0.3631907522521942 41 43 True\n",
        "rational 0.3631907522321708 10 11 True 0.3631907522471527 10 11 True 0.3631912522368794 5 12 True 0.3631906509399414 22 24 True\n",
        "rational 0.3631907522521482 11 12 True 0.36319075225214814 11 12 True 0.3631907522521485 6 14 True 0.3631907522521489 52 54 True\n",
        "rational 0.35363080872783 6 7 True 0.3556386543911485 6 7 True 0.35649646676086455 2 6 True 0.3125 6 8 True\n",
        "rational 0.4212281419168906 4 6 False 0.4212281419168906 4 6 False 0.3631907522187199 4 10 False 0.25 4 6 False\n",
        "rational 1.4051248379532713 14 15 True 1.405124837953327 14 15 True 1.4051248379543277 8 18 True 1.4051248379530534 45 47 True\n",
        "rational 1.4051250635933887 13 14 True 1.4051248539784 13 14 True 1.405124338272114 7 16 True 1.4051252603530884 26 28 True\n",
        "rational 1.4051248379533272 15 16 True 1.405124837953327 14 15 True 1.4051248379533283 8 18 True 1.4051248379533265 54 56 True\n",
        "rational 1.4025005095524583 10 11 True 1.4029166217951217 10 11 True 1.3638654838556807 5 12 True 1.328125 9 11 True\n",
        "rational 4.447222222222222 4 6 False 4.447222222222222 4 6 False 1.4191924655397927 4 10 False 0.0 4 6 False\n",
        "triple 0.33333333333201365 100 102 False 0.3333333332666916 100 102 False 0.3333333333328286 34 70 True 0.3333333333343944 41 43 True\n",
        "triple 0.3333331779976201 55 56 True 0.3333332078314772 62 63 True 0.33333332086353984 17 36 True 0.33333325386047363 22 24 True\n",
        "triple 0.3333333333333336 131 132 True 0.33333333333333326 152 153 True 0.33333333333333304 42 86 True 0.33333333333333326 52 54 True\n",
        "triple 0.34023205921566857 10 11 True 0.33665189144928587 10 11 True 0.31043379115645764 4 10 True 0.40625 5 7 True\n",
        "triple 1.0629239992401014 4 6 False 1.0609466022275567 4 6 False 0.35049218854549824 4 10 False 0.3125 4 6 False\n",
        "triple 0.6999999999999998 56 57 True 0.699999999999997 56 57 True 0.7 17 36 True 0.7000000000009775 42 44 True\n",
        "triple 0.6999997806470294 53 54 True 0.6999997759287252 53 54 True 0.699999983596538 15 32 True 0.7000002980232238 23 25 True\n",
        "triple 0.6999999999999998 56 57 True 0.7 56 57 True 0.7 17 36 True 0.6999999999999994 52 54 True\n",
        "triple 0.7138771988675063 14 15 True 0.7049891641376694 14 15 True 0.7264335769535466 4 10 True 0.6359374999999999 6 8 True\n",
        "triple 0.3234473357321497 4 6 False 0.31786295569489054 4 6 False 0.6789568665800927 4 10 False 0.40625 4 6 False\n",
    );
    prints("optimize-roots", ROOTS, expected).unwrap();
}

/// The program [`FAILURES`] calls are made in: a function with a root at 1, which is NaN below
/// 0.3.
const HEADER: &str = "\
from math import nan
from optimize import bisect, brenth, brentq, ridder


def line(x: f64) -> f64:
    if x < 0.3:
        return nan
    return x - 1.0


def main() -> Raises[None, ValueError | RuntimeError]:
";

/// Calls that raise, each printing the error's message, with what `SciPy` raises for them.
const FAILURES: &str = "    try:
        brentq(line, 2.0, 3.0)
    except ValueError as error:
        print(error.message)
    try:
        ridder(line, 0.0, 2.0)
    except ValueError as error:
        print(error.message)
    try:
        brenth(line, 0.5, 2.0, maxiter=1)
    except RuntimeError as error:
        print(error.message)
    try:
        bisect(line, 0.5, 2.0, xtol=1e-3, maxiter=3)
    except RuntimeError as error:
        print(error.message)
";

/// [`FAILURES`] raise `SciPy`'s errors with `SciPy`'s messages.
#[test]
fn failures_raise_scipys_errors() {
    let program = format!("{HEADER}{FAILURES}");
    let expected = concat!(
        "f(a) and f(b) must have different signs\n",
        "The function value at x=0.0 is NaN; solver cannot continue.\n",
        "Failed to converge after 1 iterations.\n",
        "Failed to converge after 3 iterations.\n",
    );
    prints("optimize-failures", &program, expected).unwrap();
}

/// Calls with a tolerance or limit no search can use, each with the report it stops with,
/// where `SciPy` raises `ValueError` with the same message (decision 0065 point 3).
const BAD_INPUT: [(&str, &str); 4] = [
    (
        "brentq(line, 0.5, 2.0, xtol=0.0)",
        "panic: assertion failed: xtol > 0.0, f\"xtol too small ({xtol:g} <= 0)\"\n  \
         --> <std>/optimize_zeros.byn:49:5\n",
    ),
    (
        "brenth(line, 0.5, 2.0, xtol=-1e-3)",
        "panic: assertion failed: xtol > 0.0, f\"xtol too small ({xtol:g} <= 0)\"\n  \
         --> <std>/optimize_zeros.byn:49:5\n",
    ),
    (
        "ridder(line, 0.5, 2.0, rtol=1e-16)",
        "panic: assertion failed: rtol >= 8.881784197001252e-16, f\"rtol too small ({rtol:g} < \
         8.88178e-16)\"\n  --> <std>/optimize_zeros.byn:50:5\n",
    ),
    (
        "bisect(line, 0.5, 2.0, maxiter=-1)",
        "panic: assertion failed: maxiter >= 0, \"maxiter must be >= 0\"\n  \
         --> <std>/optimize_zeros.byn:51:5\n",
    ),
];

/// Each call of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn input_scipy_rejects_panics() {
    for (index, (call, report)) in BAD_INPUT.iter().enumerate() {
        let program = format!("{HEADER}    print({call})\n");
        let directory = package(
            &format!("optimize-panic-{index}"),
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

/// `full_output` held in a variable fits no overload, since each lists its value as a literal
/// (decision 0067, amendment of 2026-12-05).
#[test]
fn full_output_in_a_variable_is_a_compile_error() {
    let program =
        format!("{HEADER}    full = True\n    print(brentq(line, 0.5, 2.0, full_output=full))\n");
    let directory = package("optimize-full-output", &[("main.byn", &program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output),
        "error: the `full_output` of `brentq` must be written as a literal\n  \
         --> main.byn:13:46\n   |\n\
         13 |     print(brentq(line, 0.5, 2.0, full_output=full))\n   |  \
         \x20                                           ^^^^ not a literal\n   = note: \
         `full_output` takes False, True\n\n"
    );
}

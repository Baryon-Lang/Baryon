//! `optimize.root_scalar` (roadmap 3.20.1), built and run: every method on a cubic with three
//! constants gives `SciPy` 1.18.1's root, iteration count, call count, flag and method name to
//! the last bit, including searches that run out of iterations. The functions use `+ - * /`
//! alone, which round alike on every platform. The expected lines were printed by this script:
//!
//! ```text
//! import warnings; warnings.simplefilter("ignore")
//! from scipy.optimize import root_scalar
//! def cubic(x,c): return x*x*x-2.0*x-c
//! def cubic1(x,c): return 3.0*x*x-2.0
//! def cubic2(x,c): return 6.0*x
//! def show(r): print(repr(float(r.root)),r.iterations,r.function_calls,r.converged,r.flag,
//!     r.method)
//! for c,lo,hi in ((5.0,0.0,3.0),(0.0,1.0,3.0),(-3.0,-3.0,0.0)):
//!     for m in ("bisect","brentq","brenth","ridder"):
//!         show(root_scalar(cubic,args=(c,),method=m,bracket=(lo,hi)))
//!     show(root_scalar(cubic,args=(c,),method="brentq",bracket=(lo,hi),xtol=1e-3,maxiter=4))
//! for x0 in (2.0,-1.0,0.5,10.0):
//!     for c in (5.0,0.0,-3.0):
//!         show(root_scalar(cubic,args=(c,),method="secant",x0=x0))
//!         show(root_scalar(cubic,args=(c,),method="newton",x0=x0,fprime=cubic1))
//!         show(root_scalar(cubic,args=(c,),method="newton",x0=x0))
//!         show(root_scalar(cubic,args=(c,),method="halley",x0=x0,fprime=cubic1,fprime2=cubic2))
//! show(root_scalar(cubic,args=(5.0,),method="secant",x0=2.0,x1=2.5,xtol=1e-12,rtol=1e-10))
//! show(root_scalar(cubic,args=(5.0,),method="newton",x0=-3.0,maxiter=5))
//! ```
//!
//! Then a bracket whose ends have the same sign, which raises `SciPy`'s `ValueError`, and the
//! compile errors for a method that is not built and for Halley's method without `fprime2`.

use super::baryon_build;
use super::examples::prints;

/// The program the expected lines come from, the script's steps in Baryon.
const ROOTS: &str = r#"from optimize import RootResults, root_scalar


def cubic(x: f64, c: f64) -> f64:
    return x * x * x - 2.0 * x - c


def cubic1(x: f64, c: f64) -> f64:
    return 3.0 * x * x - 2.0


def cubic2(x: f64, c: f64) -> f64:
    return 6.0 * x


def show(r: RootResults):
    print(r.root, r.iterations, r.function_calls, r.converged, r.flag, r.method)


def main() -> Raises[None, ValueError]:
    for c, lo, hi in [(5.0, 0.0, 3.0), (0.0, 1.0, 3.0), (-3.0, -3.0, 0.0)]:
        show(root_scalar(cubic, args=(c,), method="bisect", bracket=(lo, hi)))
        show(root_scalar(cubic, args=(c,), method="brentq", bracket=(lo, hi)))
        show(root_scalar(cubic, args=(c,), method="brenth", bracket=(lo, hi)))
        show(root_scalar(cubic, args=(c,), method="ridder", bracket=(lo, hi)))
        show(root_scalar(cubic, args=(c,), method="brentq", bracket=(lo, hi), xtol=1e-3, maxiter=4))
    for x0 in [2.0, -1.0, 0.5, 10.0]:
        for c in [5.0, 0.0, -3.0]:
            show(root_scalar(cubic, args=(c,), method="secant", x0=x0))
            show(root_scalar(cubic, args=(c,), method="newton", x0=x0, fprime=cubic1))
            show(root_scalar(cubic, args=(c,), method="newton", x0=x0))
            show(root_scalar(cubic, args=(c,), method="halley", x0=x0, fprime=cubic1, fprime2=cubic2))
    show(root_scalar(cubic, args=(5.0,), method="secant", x0=2.0, x1=2.5, xtol=1e-12, rtol=1e-10))
    show(root_scalar(cubic, args=(5.0,), method="newton", x0=-3.0, maxiter=5))
"#;

/// [`ROOTS`] prints what `SciPy` prints.
#[test]
fn every_method_gives_scipys_bits() {
    let expected = concat!(
        "2.0945514815425668 41 43 True converged bisect\n",
        "2.094551481542328 10 11 True converged brentq\n",
        "2.0945514815423265 10 11 True converged brenth\n",
        "2.094551481541502 6 14 True converged ridder\n",
        "2.054353021372605 4 6 False convergence error brentq\n",
        "1.4142135623715149 40 42 True converged bisect\n",
        "1.414213562373095 11 12 True converged brentq\n",
        "1.4142135623730951 10 11 True converged brenth\n",
        "1.4142135623740906 7 16 True converged ridder\n",
        "1.444033606343197 4 6 False convergence error brentq\n",
        "-1.8932891963054317 41 43 True converged bisect\n",
        "-1.893289196304512 10 11 True converged brentq\n",
        "-1.8932891963044978 9 10 True converged brenth\n",
        "-1.893289196303508 6 14 True converged ridder\n",
        "-1.8469244157874638 4 6 False convergence error brentq\n",
        "2.094551481542326 5 6 True converged secant\n",
        "2.0945514815423265 4 8 True converged newton\n",
        "2.0945514815423265 4 8 True converged newton\n",
        "2.0945514815423265 3 9 True converged halley\n",
        "1.4142135623731782 7 8 True converged secant\n",
        "1.4142135623730951 6 12 True converged newton\n",
        "1.4142135623730951 6 12 True converged newton\n",
        "1.414213562373095 4 12 True converged halley\n",
        "-1.8932891963045955 12 13 True converged secant\n",
        "-1.8932891963044978 30 60 True converged newton\n",
        "-1.8932891963044978 30 60 True converged newton\n",
        "-1.8932891963044978 12 36 True converged halley\n",
        "2.0945514815423265 12 13 True converged secant\n",
        "2.0945514815423265 7 14 True converged newton\n",
        "2.0945514815423265 7 14 True converged newton\n",
        "2.0945514815423265 5 15 True converged halley\n",
        "-1.4142135623730951 9 10 True converged secant\n",
        "-1.4142135623730951 7 14 True converged newton\n",
        "-1.4142135623730951 7 14 True converged newton\n",
        "-1.414213562373095 5 15 True converged halley\n",
        "-1.8932891963044975 12 13 True converged secant\n",
        "-1.8932891963044978 9 18 True converged newton\n",
        "-1.8932891963044978 9 18 True converged newton\n",
        "-1.8932891963044978 6 18 True converged halley\n",
        "2.094551481542323 12 13 True converged secant\n",
        "2.0945514815423265 14 28 True converged newton\n",
        "2.0945514815423265 14 28 True converged newton\n",
        "2.0945514815423265 13 39 True converged halley\n",
        "1.972152168021289e-30 6 7 True converged secant\n",
        "0.0 5 10 True converged newton\n",
        "-4.81482486096809e-35 5 10 True converged newton\n",
        "0.0 4 12 True converged halley\n",
        "-1.8932891963044978 11 12 True converged secant\n",
        "-2.2110836941215655 50 100 False convergence error newton\n",
        "1.5096997860184118 50 100 False convergence error newton\n",
        "-1.8932891963044978 8 24 True converged halley\n",
        "2.094551481542327 12 13 True converged secant\n",
        "2.0945514815423265 9 18 True converged newton\n",
        "2.0945514815423265 9 18 True converged newton\n",
        "2.0945514815423265 6 18 True converged halley\n",
        "1.4142135623730951 14 15 True converged secant\n",
        "1.4142135623730951 10 20 True converged newton\n",
        "1.4142135623730951 10 20 True converged newton\n",
        "1.414213562373095 7 21 True converged halley\n",
        "-1.8932891963044978 28 29 True converged secant\n",
        "6.952047449686749 50 100 False convergence error newton\n",
        "-5.264961216587265 50 100 False convergence error newton\n",
        "-1.8932891963045109 50 150 False convergence error halley\n",
        "2.094551481542327 6 7 True converged secant\n",
        "2.0946146323820023 5 10 False convergence error newton\n",
    );
    prints("root-scalar", ROOTS, expected).unwrap();
}

/// The functions the error tests call, with `main` left for each test to write.
const HEADER: &str = r"from optimize import root_scalar


def cubic(x: f64) -> f64:
    return x * x * x - 2.0 * x - 5.0


def cubic1(x: f64) -> f64:
    return 3.0 * x * x - 2.0


";

/// A bracket whose ends give values of the same sign raises `SciPy`'s `ValueError`.
#[test]
fn a_bracket_of_one_sign_raises() {
    let program = format!(
        "{HEADER}def main():\n    try:\n        found = root_scalar(cubic, method=\"bisect\", \
         bracket=(3.0, 4.0))\n        print(found.root)\n    except ValueError as error:\n        \
         print(error.message)\n"
    );
    prints(
        "root-scalar-signs",
        &program,
        "f(a) and f(b) must have different signs\n",
    )
    .unwrap();
}

/// Builds `main` calling `call` and gives the compiler's full error text, or the error that
/// kept it from building at all.
fn compile_error(name: &str, call: &str) -> std::io::Result<String> {
    let program = format!("{HEADER}def main() -> Raises[None, ValueError]:\n    print({call})\n");
    let directory = super::package(name, &[("main.byn", &program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success(), "{call}");
    Ok(super::stderr(&output))
}

/// A method that is not built, such as `"toms748"`, is not one of the listed literals.
#[test]
fn a_method_not_built_is_a_compile_error() {
    let call = "root_scalar(cubic, method=\"toms748\", bracket=(0.0, 3.0)).root";
    let expected = concat!(
        "error: `\"toms748\"` is not a `method` that `root_scalar` takes\n",
        "  --> main.byn:13:37\n",
        "   |\n",
        "13 |     print(root_scalar(cubic, method=\"toms748\", bracket=(0.0, 3.0)).root)\n",
        "   |                                     ^^^^^^^^^ not one of the listed values\n",
        "   = note: `method` takes \"bisect\", \"brentq\", \"brenth\", \"ridder\", \"secant\", ",
        "\"newton\", \"halley\"\n\n",
    );
    assert_eq!(
        compile_error("root-scalar-toms748", call).unwrap(),
        expected
    );
}

/// Halley's method needs both derivatives, so `fprime2` is a missing argument.
#[test]
fn halley_without_fprime2_is_a_compile_error() {
    let call = "root_scalar(cubic, method=\"halley\", x0=2.0, fprime=cubic1).root";
    let expected = concat!(
        "error: `root_scalar` is missing the argument `fprime2`\n",
        "  --> main.byn:13:11\n",
        "   |\n",
        "13 |     print(root_scalar(cubic, method=\"halley\", x0=2.0, fprime=cubic1).root)\n",
        "   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ ",
        "missing arguments\n\n",
    );
    assert_eq!(compile_error("root-scalar-halley", call).unwrap(), expected);
}

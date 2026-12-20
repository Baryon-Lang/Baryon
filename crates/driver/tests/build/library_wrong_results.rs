//! Library calls Neon found giving a wrong result, now giving `SciPy`'s and matplotlib's (Neon's
//! issues #1298, #1303, #1304 and #1403).
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The incomplete beta function and its inverse take shapes past 1e154, whose products
/// overflowed (roadmap 1.9.942, Neon's issue #1298): `betaincinv(1e300, 1e300, 0.5)` ran a
/// million steps of a continued fraction on NaN 53 times and gave 0.9999999999999998, and
/// `betainc` there NaN. The modified Mathieu function of the second kind whose leading term
/// overflows is NaN, as in `SciPy`, not 0 (roadmap 1.9.947, Neon's issue #1303). A spline's
/// derivatives at NaN are `SciPy`'s (Neon's issue #1304), which the reference now says.
#[test]
fn special_functions_at_the_edge_give_scipys_values() {
    let program = "\
from math import nan
from interpolate import UnivariateSpline
from special import betainc, betaincinv, mathieu_modcem1, mathieu_modcem2


def main() -> None:
    print(betaincinv(1.0e300, 1.0e300, 0.5), betainc(1.0e300, 1.0e300, 0.9999999999999998))
    print(betaincinv(1.0e200, 3.0e200, 0.25))
    print(mathieu_modcem2(20.0, 1.0e-100, 0.0), mathieu_modcem1(0.0, 1.0, 710.0))
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
    y = Array([1.0, 2.0, 0.0, 1.0, 2.0, 3.0])
    print(UnivariateSpline(x, y).derivatives(nan))
";
    let directory = package("library-wrong-special", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "0.5000000000000001 1.0\n0.24999999999999994\n(nan, nan) (0.0, nan)\n\
         [       nan        nan        nan 0.33333333]\n"
    );
}

/// A patch with an `alpha` outside 0 to 1 panics with matplotlib's message, as `fill_between`
/// does (roadmap 1.9.1022, Neon's issue #1403): NaN was written to a PDF as `/ca nan`.
#[test]
fn a_patch_with_alpha_nan_panics() {
    let program = "\
from math import nan
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.add_patch(plt.Circle((0.5, 0.5), 0.2, alpha=nan))
    ax.savefig(\"circle.pdf\")
";
    let directory = package("library-wrong-alpha", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran).lines().next(),
        Some(
            "panic: assertion failed: 0.0 <= alpha and alpha <= 1.0, \
             f\"alpha ({alpha}) is outside 0-1 range\""
        )
    );
}

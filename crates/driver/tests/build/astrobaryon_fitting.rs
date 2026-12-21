//! `AstroBaryon`'s fitters, `astrobaryon.modeling.fitting` (roadmap 4.2.7.1), against the 120
//! fits `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_fitting/`, a program's own model
//! fitted through the traits, and the reference page's example.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds `fits.byn` checks the fits with, one a line: `LevMarLSQFitter`'s with a model's
/// derivatives, `TRFLSQFitter`'s with a model's derivatives, `TRFLSQFitter`'s with derivatives
/// by differences, whether `LevMarLSQFitter`'s counts of calls are compared, and
/// `LevMarLSQFitter`'s with derivatives by differences.
///
/// `LevMarLSQFitter` runs MINPACK step for step as `SciPy` does, so on Linux, where the C library
/// is glibc as `AstroPy`'s was, each fit is `AstroPy`'s to the last bit and its counts are
/// `AstroPy`'s. Elsewhere the models' last bits can differ (1e-14, the bound the chief designer
/// approved for the platform's maths functions, 2026-12-13), and a fit's iterations carry such a
/// difference on: on macOS the parameters differed by up to 1.2e-9 with a model's derivatives
/// and 6.3e-8 by differences, which magnify it, so the bounds are 1e-8 and 5e-6 and only success
/// is compared (the chief designer, 2026-12-20, card 215). `TRFLSQFitter` runs on
/// `least_squares` (roadmap 3.20.6), whose singular value decompositions are Jacobi's, not
/// LAPACK's: with a model's derivatives its fits agree with `AstroPy`'s to 1e-12, checked at
/// 1e-11 on Linux, with its counts, and at 1e-10 elsewhere. With derivatives by differences, each
/// difference magnifies those last-bit differences by 1/√ε, the two fits take slightly different
/// steps and stop at points that differ by up to the stopping tolerance `acc`, 1e-7: on Linux the
/// parameters agree to 1.1e-7 and `param_cov` to 4.4e-7 of its scale, checked at 5e-7, and on
/// macOS `param_cov` to 8.5e-7, checked at 5e-6; the counts can differ.
fn tolerances() -> &'static str {
    if cfg!(target_os = "linux") {
        "0\n1e-11\n5e-7\n1\n0\n"
    } else {
        "1e-8\n1e-10\n5e-6\n0\n5e-6\n"
    }
}

/// Each recorded fit, by either fitter, of each model, on lines and grids, with weights, fixed
/// parameters, bounds, few calls, estimated derivatives, points left out and data that are not
/// finite, gives `AstroPy`'s parameters, `param_cov`, counts and errors to [`tolerances`].
#[test]
fn fits_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_fitting/fits.byn");
    let directory = package("astrobaryon-fits", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_fitting");
    fs::copy(fixtures.join("fits.txt"), directory.join("fits.txt"))?;
    fs::write(directory.join("tolerances.txt"), tolerances())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A program's own model, a struct that names `Fittable1DModel` and has its four methods, is
/// fitted by both fitters as the library's models are; a fixed parameter keeps its value, and
/// the fitter's `fit_info` says how the fit ended.
#[test]
fn a_program_s_own_model_fits() -> io::Result<()> {
    prints(
        "astrobaryon-own-model",
        "\
from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError, TRFLSQFitter
from astrobaryon.modeling.models import Fittable1DModel, Parameter


class Line(Struct, Fittable1DModel):
    slope: Parameter
    intercept: Parameter

    def __init__(self, slope: f64 = 1.0, intercept: f64 = 0.0):
        self.slope = Parameter(\"slope\", slope)
        self.intercept = Parameter(\"intercept\", intercept)

    def fit_parameters(self) -> list[Parameter]:
        return [
            Parameter(\"slope\", self.slope.value, self.slope.fixed),
            Parameter(\"intercept\", self.intercept.value, self.intercept.fixed),
        ]

    def with_parameters(self, values: Array[f64, 1]) -> Line:
        line = Line(values[0], values[1])
        line.slope.fixed = self.slope.fixed
        line.intercept.fixed = self.intercept.fixed
        return line

    def fit_evaluate(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 1]:
        return values[0] * x + values[1]

    def fit_derivatives(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 2] | None:
        out: Array[f64, 2] = Array.zeros((2, len(x)))
        for k in range(len(x)):
            out[0, k] = x[k]
            out[1, k] = 1.0
        return out


def main() -> Raises[None, NonFiniteValueError | ValueError]:
    x = Array([0.0, 1.0, 2.0, 3.0])
    y = Array([1.0, 3.0, 5.0, 7.0])
    levmar = LevMarLSQFitter()
    line = levmar(Line(), x, y)
    print(round(line.slope.value, 9), round(line.intercept.value, 9))
    held = Line(1.0, 0.5)
    held.intercept.fixed = True
    trf = TRFLSQFitter()
    line = trf(held, x, y)
    print(round(line.slope.value, 9), line.intercept.value)
    info = trf.fit_info
    if info is not None:
        print(info.success, info.x.shape[0])
",
        "2.0 1.0\n2.214285714 0.5\nTrue 1\n",
    )
}

/// The fitting page's example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_fitting_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-fitting.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-fitting-page", program, shown)
}

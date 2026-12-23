//! Tied parameters in `AstroBaryon`'s fitters (roadmap 4.2.7.2, card 218): the 48 fits with
//! ties `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_tied/`, the errors where the
//! flags and the function disagree, and the fitting page's example. The tie function reaches
//! the residuals through the minimizers' extra arguments (decision 0095).

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds `ties.byn` checks the fits with, one a line: `LevMarLSQFitter`'s with the models'
/// derivatives, `TRFLSQFitter`'s with them, `TRFLSQFitter`'s with derivatives by differences,
/// whether `LevMarLSQFitter`'s counts are compared, and `LevMarLSQFitter`'s with differences.
///
/// The bounds are those of the fits without ties (`astrobaryon_fitting.rs`): on Linux
/// `LevMarLSQFitter` is `AstroPy`'s to the last bit with its counts, `TRFLSQFitter` agrees to
/// 1e-11 with derivatives and 5e-7 with differences. Elsewhere the platform's last bits
/// (1e-14) are carried on by the iterations: 1e-8 with derivatives and 5e-6 with differences,
/// as the chief designer approved for macOS (card 215).
fn tolerances() -> &'static str {
    if cfg!(target_os = "linux") {
        "0\n1e-11\n5e-7\n1\n0\n"
    } else {
        "1e-8\n1e-10\n5e-6\n0\n5e-6\n"
    }
}

/// Each recorded fit, by either fitter, of two lines with a shared width, a fixed ratio or a
/// fixed separation and a spot with a fixed axis ratio, with weights, a fixed parameter, a
/// bound and estimated derivatives, gives `AstroPy`'s parameters, `param_cov` and counts to
/// [`tolerances`].
#[test]
fn tied_fits_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_tied/ties.byn");
    let directory = package("astrobaryon-ties", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_tied");
    fs::copy(fixtures.join("ties.txt"), directory.join("ties.txt"))?;
    fs::write(directory.join("tolerances.txt"), tolerances())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A tied flag with no function, a function with no flag, and a tie given to
/// `LinearLSQFitter`, which cannot hold one, each raise `ValueError`; a compound's `value` and
/// `set_value` read and set by name.
#[test]
fn flags_and_functions_must_agree() -> io::Result<()> {
    prints(
        "astrobaryon-tie-errors",
        "\
from astrobaryon.modeling.fitting import (
    LevMarLSQFitter, LinearLSQFitter, NonFiniteValueError, TRFLSQFitter,
)
from astrobaryon.modeling.models import Gaussian1D, Polynomial1D
from linalg import LinAlgError


def same(model: InOut[Gaussian1D]):
    model.stddev.value = model.mean.value


def main() -> Raises[None, NonFiniteValueError]:
    x = Array([-2.0, -1.0, 0.0, 1.0, 2.0])
    y = Array([0.1, 1.0, 2.0, 1.0, 0.1])
    tied = Gaussian1D(amplitude=2.0, mean=0.1, stddev=0.9)
    tied.stddev.tied = True
    plain = Gaussian1D(amplitude=2.0, mean=0.1, stddev=0.9)
    levmar = LevMarLSQFitter()
    trf = TRFLSQFitter()
    try:
        levmar(tied, x, y)
    except ValueError as error:
        print(error.message)
    try:
        trf(plain, x, y, tied=same)
    except ValueError as error:
        print(error.message)
    line = Polynomial1D(1)
    line.coefficients[1].tied = True
    try:
        LinearLSQFitter()(line, x, y)
    except ValueError as error:
        print(error.message)
    except LinAlgError:
        print(\"LinAlgError\")
    pair = Gaussian1D() + Gaussian1D(mean=2.0)
    pair.set_value(\"mean_1\", pair.value(\"mean_0\") + 3.0)
    print(pair.value(\"mean_1\"))
",
        "The parameter 'stddev' is tied, but no tie function was given; pass one as tied=.\n\
         A tie function was given as tied=, but no parameter is tied.\n\
         Optimizer cannot handle tied parameter constraints.\n\
         3.0\n",
    )
}

/// The fitting page's example of tied parameters, read from the page itself, prints what the
/// page shows: `AstroPy`'s numbers for the same fit.
#[test]
fn the_reference_s_tied_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-fitting.md");
    let section = page.split("## Tied parameters").nth(1).unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-tied-page", program, shown)
}

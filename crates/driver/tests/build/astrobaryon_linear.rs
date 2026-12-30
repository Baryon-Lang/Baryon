//! `AstroBaryon`'s `LinearLSQFitter` (roadmap 4.2.7.3) against the fits `AstroPy` 8.0.3
//! recorded in `tests/fixtures/astrobaryon_linear/`: every linear model, with weights and a
//! fixed coefficient, the series given the range of the points as their domain.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far a fitted coefficient may stray from `AstroPy`'s, relative to the fit's largest
/// coefficient, on every platform: `AstroPy` solves through LAPACK's `gelsd` and Baryon through
/// its own singular value decomposition, so the solutions agree to the accuracy of the problem,
/// not to the bit. The recorded fits differ by up to 5.3e-13; the bound is 1e-11. The fitted
/// domains must be `AstroPy`'s exactly.
const TOLERANCE: &str = "1e-11";

/// Every recorded fit gives `AstroPy`'s coefficients to within [`TOLERANCE`] and its domains to
/// the bit.
#[test]
fn linear_fits_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_linear/fits.byn");
    let directory = package("astrobaryon-linear", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_linear");
    fs::copy(fixtures.join("fits.txt"), directory.join("fits.txt"))?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A fit by `LinearLSQFitter` of a polynomial with a bounded coefficient, which it cannot hold,
/// and the domain and window settings of the polynomials.
const SETTINGS: &str = r#"from astrobaryon.modeling.fitting import LinearLSQFitter
from astrobaryon.modeling.models import Chebyshev1D, Chebyshev2D, Polynomial1D, Polynomial2D
from linalg import LinAlgError


def main() -> Raises[None, LinAlgError | ValueError]:
    print(Polynomial1D(1).domain, Polynomial1D(1).window, Chebyshev1D(1).domain)
    print(" ".join(Polynomial2D(2).param_names), Polynomial2D(2).x_domain)
    print(" ".join(Chebyshev2D(1, 2).param_names), Chebyshev2D(1, 2).y_domain)
    line = Polynomial1D(1)
    line.coefficients[1].max = 2.0
    fitter = LinearLSQFitter()
    try:
        fitted = fitter(line, Array([0.0, 1.0, 2.0]), Array([1.0, 3.0, 5.0]))
        print(fitted.parameters)
    except ValueError as error:
        print(error.message)
    free = fitter(Polynomial1D(1), Array([0.0, 1.0, 2.0]), Array([1.0, 3.0, 5.0]))
    info = fitter.fit_info
    if info is not None:
        print(round(free.coefficients[1].value, 12), info.rank)
"#;

/// [`SETTINGS`] prints `AstroPy`'s domains, windows and names, and `AstroPy`'s message for a
/// bound `LinearLSQFitter` cannot hold.
#[test]
fn linear_fitter_settings_are_astropys() -> io::Result<()> {
    super::examples::prints(
        "astrobaryon-linear-settings",
        SETTINGS,
        "(-1.0, 1.0) (-1.0, 1.0) None\n\
         c0_0 c1_0 c2_0 c0_1 c0_2 c1_1 (-1.0, 1.0)\n\
         c0_0 c1_0 c0_1 c1_1 c0_2 c1_2 None\n\
         Optimizer cannot handle bound parameter constraints.\n\
         2.0 2\n",
    )
}

/// Each one-dimensional polynomial names its coefficients as `AstroPy` does, `c0` up to its
/// degree (issue #2312).
#[test]
fn one_dimensional_polynomials_name_their_coefficients() -> io::Result<()> {
    super::examples::prints(
        "astrobaryon-polynomial-names",
        r"from astrobaryon.modeling.models import Chebyshev1D, Legendre1D, Polynomial1D


def main():
    print(Polynomial1D(2).param_names, Polynomial1D(0).param_names)
    print(Chebyshev1D(1).param_names)
    print(Legendre1D(3).param_names)
",
        "['c0', 'c1', 'c2'] ['c0']\n\
         ['c0', 'c1']\n\
         ['c0', 'c1', 'c2', 'c3']\n",
    )
}

/// A surface fitted to 3,000 points, enough for the system to be made small before it is
/// decomposed, beside the coefficients worked out with 80 digits; and a plane whose two inputs
/// are the same, which leaves its slopes unsettled, beside `AstroPy`'s.
const MANY: &str = r"import warnings

from astrobaryon.modeling.fitting import LinearLSQFitter
from astrobaryon.modeling.models import Polynomial2D
from linalg import LinAlgError


def strays(got: Array[f64, 1], want: Array[f64, 1], bound: f64) -> bool:
    return max([abs(got[k] - want[k]) for k in range(len(want))]) > bound


def main() -> Raises[None, LinAlgError | ValueError]:
    x, y, z = Array.zeros(3000), Array.zeros(3000), Array.zeros(3000)
    for i in range(3000):
        x[i] = float((i * 7919) % 8209) / 4096.0 - 1.0
        y[i] = float((i * 104729) % 7919) / 4096.0 - 1.0
        z[i] = 3.0 + x[i] / 4.0 - y[i] * y[i] / 2.0 + float((i * 31) % 17) / 128.0
    fitter = LinearLSQFitter()
    exact = Array([
        3.0633491965578474, 0.24896514884677656, -0.0024099047424998125, -0.00014858659219308868,
        -0.500104411550918, 7.623997579654844e-05,
    ])
    print(strays(fitter(Polynomial2D(2), x, y, z).parameters, exact, 5e-15))
    info = fitter.fit_info
    if info is not None:
        print(info.rank, round(info.residuals[0], 8), round(info.singular_values[5], 14))
    astropy = Array([2.9061227553618907, 0.12435849037111517, 0.12435849037111518])
    other = LinearLSQFitter()
    with warnings.catch_warnings():
        warnings.simplefilter('ignore')
        print(strays(other(Polynomial2D(1), x, x, z).parameters, astropy, 1e-13))
    last = other.fit_info
    if last is not None:
        print(last.rank, len(last.residuals))
";

/// A fit to many points is as close to the exact coefficients as `f64` allows, and one whose
/// points do not settle every coefficient gives `AstroPy`'s smallest answer (roadmap 4.2.14.16).
#[test]
fn a_fit_to_many_points_is_exact_to_rounding() -> io::Result<()> {
    super::examples::prints(
        "astrobaryon-linear-many",
        MANY,
        "False\n6 4.39495792 0.00935566974494\nFalse\n2 0\n",
    )
}

/// Fits to 999 points and more, solved a piece of the points at a time from 1,000 on, print what
/// `AstroPy` prints: coefficients, residuals, singular values and covariances (roadmap 4.2.14.22).
#[test]
fn fits_to_many_points_print_what_astropy_prints() -> io::Result<()> {
    super::examples::prints(
        "astrobaryon-linear-many-points",
        include_str!("../fixtures/astrobaryon_linear/many_points.byn"),
        include_str!("../fixtures/astrobaryon_linear/many_points.txt"),
    )
}

/// A fit with every parameter held gives the model back, with rank 0, the sum of the squared
/// residuals and an empty covariance, to few points and to many, as `AstroPy` does (issue #3511).
#[test]
fn a_fit_with_every_parameter_fixed_gives_the_model_back() -> io::Result<()> {
    super::examples::prints(
        "astrobaryon-linear-all-fixed",
        include_str!("../fixtures/astrobaryon_linear/all_fixed.byn"),
        "\
[2. 1.]
[5.] 0 0 0
False
[2. 1.]
[5.] 0 0 0
True
[2. 1.]
[750.] 0 0 0
False
[2. 1.]
[750.] 0 0 0
True
",
    )
}

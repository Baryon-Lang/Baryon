//! `AstroBaryon`'s models, `astrobaryon.modeling.models` (roadmap 4.2.7.1), against the values and
//! derivatives `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_modeling/`, and the models'
//! parameters and properties. The models go through `exp`, `sin`, `cos` and `pow`, which Baryon
//! rounds correctly, so their values are `AstroPy`'s to the last bit, recorded with the same
//! functions. Also the coefficients of polynomials by name and the constraints given when a model
//! is made (roadmap 4.2.7.11).

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far a model's value may stray from `AstroPy`'s, relative to the larger of the value and the
/// model's amplitude, the scale of values far out in a model's tail: 0, every bit, on every
/// platform, since Baryon's maths functions are correctly rounded (roadmap 3.31.3).
const TOLERANCE: &str = "0";

/// Every model, called on a line of points, one point at a time and on a grid, and its `evaluate`
/// and `fit_deriv`, gives `AstroPy`'s values in 100 recorded cases to [`TOLERANCE`].
#[test]
fn models_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_modeling/models.byn");
    let directory = package("astrobaryon-models", &[("main.byn", program)])?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_modeling");
    fs::copy(fixtures.join("models.txt"), directory.join("models.txt"))?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// The models' defaults, parameter names, widths and parameter constraints are `AstroPy`'s:
/// each standard deviation starts with the lower bound `AstroPy` gives it, and `fixed` can be
/// set on one parameter alone.
#[test]
fn model_parameters_are_astropys() -> io::Result<()> {
    prints(
        "astrobaryon-model-parameters",
        "\
from astrobaryon.modeling.models import Const2D, Gaussian1D, Gaussian2D, Moffat2D


def main():
    g = Gaussian1D(2.0, 0.5, 0.1)
    print(g.fwhm)
    g.mean.fixed = True
    low = g.stddev.bounds
    print(g.mean.fixed, g.amplitude.fixed, low[0], low[1], g.amplitude.min, g.amplitude.max)
    h = Gaussian2D(x_stddev=1.5, y_stddev=0.5)
    print(h.x_fwhm, h.y_fwhm, h.x_stddev.min, h.theta.value)
    p = Gaussian1D().parameters
    print(\" \".join(Gaussian1D().param_names), p[0], p[1], p[2])
    print(\" \".join(Gaussian2D().param_names))
    print(\" \".join(Moffat2D().param_names), Moffat2D().parameters.shape[0])
    print(\" \".join(Const2D().param_names), Const2D()(3.0, 4.0))
    zero: Array[f64, 1] = Array.zeros(2)
    grid: Array[f64, 2] = Array.zeros((1, 2))
    print(Const2D(-0.0)(zero, zero), Const2D(-0.0)(grid, grid))
",
        "0.23548200450309495\n\
         True False 1.1754943508222875e-38 None None None\n\
         3.5322300675464238 1.1774100225154747 1.1754943508222875e-38 0.0\n\
         amplitude mean stddev 1.0 0.0 1.0\n\
         amplitude x_mean y_mean x_stddev y_stddev theta\n\
         amplitude x_0 y_0 gamma alpha 5\n\
         amplitude 1.0\n\
         [-0. -0.] [[-0. -0.]]\n",
    )
}

/// The models page's example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_models_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-modeling.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-models-page", program, shown)
}

/// Every one of 45 models takes `fixed=` and `bounds=` when it is made, and its parameters print
/// what `AstroPy` 8.0.3 prints for them, but that its whole bound of
/// `SmoothlyBrokenPowerLaw1D.amplitude`, `0`, is a float here (roadmap 4.2.7.11).
#[test]
fn models_take_constraints_when_made() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_modeling/constraints.byn");
    let expected = include_str!("../fixtures/astrobaryon_modeling/constraints.txt");
    prints("astrobaryon-model-constraints", program, expected)
}

/// Polynomials given their coefficients by name, read by name, and fitted with constraints given
/// when they were made print what `AstroPy` 8.0.3 prints, fits to six decimals (roadmap 4.2.7.11).
#[test]
fn polynomials_name_their_coefficients() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_modeling/keywords.byn");
    let expected = include_str!("../fixtures/astrobaryon_modeling/keywords.txt");
    prints("astrobaryon-model-keywords", program, expected)
}

/// A coefficient past the degree, or a constraint on a parameter the model does not have, stops
/// the program with `AstroPy`'s words; so do a list and a name together (roadmap 4.2.7.11).
#[test]
fn a_model_refuses_names_it_does_not_have() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_modeling/refused.byn");
    let directory = package("astrobaryon-model-names", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let messages = [
        "Polynomial1D.__init__() got an unrecognized parameter 'c5'",
        "Polynomial2D.__init__() got an unrecognized parameter 'c3_3'",
        "a polynomial of this degree has no attribute 'c7'",
        "'Legendre1D' object has no attribute 'c4'",
        "'Gaussian1D' object has no attribute 'sigma'",
        "give the coefficients as a list or by their names, not both",
        "the coefficients must number as the parameter names",
    ];
    for (number, message) in messages.iter().enumerate() {
        let ran = Command::new(&executable).arg(number.to_string()).output()?;
        assert!(!ran.status.success());
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}

//! `AstroBaryon`'s models, `astrobaryon.modeling.models` (roadmap 4.2.7.1), against the values
//! and derivatives `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_modeling/`, and the
//! models' parameters and properties. The models go through the C library's `exp`, `sin`, `cos`
//! and `pow`, so their values are `AstroPy`'s to the last bit where it is glibc's.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far a model's value may stray from `AstroPy`'s where the C library is not glibc, as
/// `AstroPy`'s was when it recorded them: 1e-14 of the larger of the value and the model's
/// amplitude, the bound the chief designer approved for the platform's last-bit differences in
/// its maths functions (2026-12-13), with the amplitude as the floor for values far out in a
/// model's tail, such as 1e-22, whose exponent's rounding moves their last bits. On Linux it is
/// 0, every bit.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0"
    } else {
        "1e-14"
    }
}

/// Every model, called on a line of points, one point at a time and on a grid, and its
/// `evaluate` and `fit_deriv`, gives `AstroPy`'s values in 100 recorded cases: on Linux to the
/// last bit and elsewhere to [`tolerance`].
#[test]
fn models_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_modeling/models.byn");
    let directory = package("astrobaryon-models", &[("main.byn", program)])?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_modeling");
    fs::copy(fixtures.join("models.txt"), directory.join("models.txt"))?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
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

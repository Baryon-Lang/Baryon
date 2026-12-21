//! `AstroBaryon`'s functional models, `astrobaryon.modeling.models` (roadmap 4.2.7.3), against
//! the values and derivatives `AstroPy` 8.0.3 recorded in
//! `tests/fixtures/astrobaryon_functional/`, and the models fitted. The models go through the C
//! library's `pow`, `exp` and `log`, so their values are `AstroPy`'s to the last bit where it is
//! glibc's.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far a model's value may stray from `AstroPy`'s where the C library is not glibc, as
/// `AstroPy`'s was when it recorded them: 1e-14 of the larger of the value and the case's
/// largest value, the bound the chief designer approved for the platform's last-bit
/// differences in its maths functions (2026-12-13), with the case's largest value as the floor
/// for values far out in a model's tail. On Linux it is 0, every bit.
///
/// The second line bounds `AiryDisk2D` and the Sersic profiles, and the third `Voigt1D`, on
/// every platform: they go through Baryon's `j1`, `gammaincinv` and `wofz` where `AstroPy` goes
/// through `SciPy`'s, both within a few units in the last place of the truth but not the same.
/// A Sersic profile multiplies the error of `b_n` by `b_n (r / r_eff)**(1 / n)`, and
/// `Voigt1D`'s derivative in `fwhm_G` loses digits to cancellation on both sides. The recorded
/// Airy and Sersic values differ by up to 1.3e-14 of their scale, bounded at 1e-13, and
/// `Voigt1D`'s values and derivatives by up to 3e-13, bounded at 1e-12 (card 214).
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0\n1e-13\n1e-12\n"
    } else {
        "1e-14\n1e-13\n1e-12\n"
    }
}

/// Every functional model, called on a line of points, a grid and one point, and its
/// `evaluate` and `fit_deriv`, gives `AstroPy`'s values in the recorded cases: on Linux to the
/// last bit and elsewhere to [`tolerance`].
#[test]
fn functional_models_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_functional/models.byn");
    let directory = package("astrobaryon-functional", &[("main.byn", program)])?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_functional");
    fs::copy(fixtures.join("models.txt"), directory.join("models.txt"))?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Fits by `LevMarLSQFitter` of a Lorentzian, a Moffat profile and a power law, the steps of the
/// script in [`functional_models_fit_as_astropy`].
const FITS: &str = r"from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError
from astrobaryon.modeling.models import Box1D, Lorentz1D, Moffat1D, PowerLaw1D
from math import sin


def main() -> Raises[None, NonFiniteValueError | ValueError]:
    x = Array.zeros(60)
    y = Array.zeros(60)
    for i in range(60):
        x[i] = 0.1 + 0.2 * i
        y[i] = 3.0 * 0.25 / ((x[i] - 5.0) * (x[i] - 5.0) + 0.25) + 0.02 * sin(7.0 * i)
    fitter = LevMarLSQFitter()
    line = fitter(Lorentz1D(2.0, 4.8, 0.8), x, y)
    print(line.amplitude.value, line.x_0.value, line.fwhm.value)
    wing = fitter(Moffat1D(2.0, 4.8, 0.8, 1.5), x, y)
    print(wing.amplitude.value, wing.x_0.value, wing.gamma.value, wing.alpha.value)
    for i in range(60):
        y[i] = 2.0 * (x[i] / 1.5) ** -1.7 * (1.0 + 0.01 * sin(3.0 * i))
    power = fitter(PowerLaw1D(1.0, 1.5, 1.0), x, y)
    print(power.amplitude.value, power.x_0.value, power.alpha.value)
";

/// `LevMarLSQFitter` fits a Lorentzian, a Moffat profile and a power law to data and gives
/// `AstroPy` 8.0.3's parameters to the last bit on Linux, as this script printed them, run with
/// `NumPy`'s AVX-512 code off:
///
/// ```text
/// import numpy as np, math
/// from astropy.modeling.models import Lorentz1D, Moffat1D, PowerLaw1D
/// from astropy.modeling.fitting import LevMarLSQFitter
/// x = np.array([0.1 + 0.2 * i for i in range(60)])
/// y = np.array([3.0 * 0.25 / ((x[i] - 5.0) * (x[i] - 5.0) + 0.25) + 0.02 * math.sin(7.0 * i)
///               for i in range(60)])
/// f = LevMarLSQFitter()
/// print(*f(Lorentz1D(2.0, 4.8, 0.8), x, y).parameters)
/// print(*f(Moffat1D(2.0, 4.8, 0.8, 1.5), x, y).parameters)
/// y = np.array([2.0 * (x[i] / 1.5) ** -1.7 * (1.0 + 0.01 * math.sin(3.0 * i))
///               for i in range(60)])
/// print(*f(PowerLaw1D(1.0, 1.5, 1.0), x, y).parameters)
/// ```
///
/// Elsewhere the C library's last bits differ and a fit carries them on, as
/// `astrobaryon_fitting`'s test allows, so the test runs on Linux alone.
#[test]
fn functional_models_fit_as_astropy() -> io::Result<()> {
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    prints(
        "astrobaryon-functional-fits",
        FITS,
        "2.977031614887478 5.001118506785122 1.0112464178318494\n\
         2.973306694198054 5.001118777463443 0.5112687778146593 1.0112493451333306\n\
         1.2256104188776922 2.002380628584775 1.6995441321223332\n",
    )
}

/// The functional models' defaults, parameter names and properties, as `AstroPy`'s; the boxes
/// include their edges and have no derivatives.
const DEFAULTS: &str = r#"from astrobaryon.modeling.models import (
    AiryDisk2D, Box1D, Box2D, BrokenPowerLaw1D, Const1D, ExponentialCutoffPowerLaw1D, Linear1D,
    LogParabola1D, Lorentz1D, Moffat1D, Planar2D, PowerLaw1D, Sersic1D, Sersic2D, Trapezoid1D,
)


def main():
    print(" ".join(Lorentz1D().param_names), Lorentz1D().parameters[2])
    print(" ".join(Moffat1D().param_names), Moffat1D(gamma=-1.5, alpha=2.5).fwhm)
    print(" ".join(Const1D().param_names), " ".join(Linear1D().param_names))
    print(" ".join(Box1D().param_names), " ".join(Trapezoid1D().param_names))
    print(" ".join(PowerLaw1D().param_names), PowerLaw1D().x_0.value)
    print(" ".join(BrokenPowerLaw1D().param_names))
    print(" ".join(ExponentialCutoffPowerLaw1D().param_names))
    print(" ".join(LogParabola1D().param_names), LogParabola1D().beta.value)
    box = Box1D(2.0, 1.0, 0.5)
    print(box(0.75), box(1.26), box.fit_derivatives(Array([0.0]), box.parameters) is None)
    print(" ".join(Box2D().param_names), Box2D()(0.5, -0.5), Box2D()(0.5, 0.51))
    print(" ".join(Planar2D().param_names), Planar2D()(2.0, 3.0))
    print(" ".join(AiryDisk2D().param_names), AiryDisk2D()(0.0, 0.0))
    print(" ".join(Sersic1D().param_names), Sersic1D()(1.0), Sersic1D().n.value)
    print(" ".join(Sersic2D().param_names), Sersic2D()(0.6, 0.8))
"#;

/// [`DEFAULTS`] prints `AstroPy`'s names and defaults.
#[test]
fn functional_model_defaults_are_astropys() -> io::Result<()> {
    prints(
        "astrobaryon-functional-defaults",
        DEFAULTS,
        "amplitude x_0 fwhm 1.0\n\
         amplitude x_0 gamma alpha 1.6957509242091091\n\
         amplitude slope intercept\n\
         amplitude x_0 width amplitude x_0 width slope\n\
         amplitude x_0 alpha 1.0\n\
         amplitude x_break alpha_1 alpha_2\n\
         amplitude x_0 alpha x_cutoff\n\
         amplitude x_0 alpha beta 0.0\n\
         2.0 0.0 True\n\
         amplitude x_0 y_0 x_width y_width 1.0 0.0\n\
         slope_x slope_y intercept 5.0\n\
         amplitude x_0 y_0 radius 1.0\n\
         amplitude r_eff n 1.0 4.0\n\
         amplitude r_eff n x_0 y_0 ellip theta 1.0\n",
    )
}

//! `AstroBaryon`'s black body, `BlackBody` of `astrobaryon.modeling.models` (roadmap 4.2.7.4),
//! against the values `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_blackbody/`, its
//! errors and defaults, and black bodies fitted. The Planck function goes through the C
//! library's `pow` and `expm1`, so its values are `AstroPy`'s to the last bit where it is
//! glibc's.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far a value may stray from `AstroPy`'s, relative to the larger of the value and the
/// case's largest value. The first line bounds the cases Baryon converts as `AstroPy` does: 0,
/// every bit, on Linux, and elsewhere 1e-14, the bound the chief designer approved for the
/// platform's last-bit differences in its maths functions (2026-12-13). The second bounds, on
/// every platform, the cases whose unit Baryon converts to Å or Hz before the spectral
/// equivalency where `AstroPy` applies the equivalency to the unit given: they differ by up to
/// 1e-15 of the case's largest value, bounded at 1e-14.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0\n1e-14\n"
    } else {
        "1e-14\n1e-14\n"
    }
}

/// Black bodies per unit frequency and per unit wavelength, called on points in every unit
/// they take, and their properties, give `AstroPy`'s values in the recorded cases: on Linux to
/// the last bit and elsewhere to [`tolerance`].
#[test]
fn black_bodies_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_blackbody/blackbody.byn");
    let directory = package("astrobaryon-blackbody", &[("main.byn", program)])?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_blackbody");
    fs::copy(
        fixtures.join("blackbody.txt"),
        directory.join("blackbody.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A black body's defaults and names, and `BlackBody`'s error for a temperature below zero.
const DEFAULTS: &str = r"from astrobaryon import units as u
from astrobaryon.modeling.models import BlackBody, BlackBodyLambda, BlackBodyNu


def main():
    body = BlackBodyNu()
    print(' '.join(body.param_names), body.temperature.value, body.scale.value)
    none = body.fit_derivatives(Array([1e14]), body.parameters) is None
    print(body.temperature.min, body.scale.min, none)
    print(BlackBodyLambda()(5000.0))
    for temperature in [-5.0, -1.5, -1e-05, -12345.678]:
        try:
            print(BlackBody(temperature * u.K)(1e14))
        except ValueError as error:
            print(error.message)
";

/// [`DEFAULTS`] prints `AstroPy`'s names, defaults and messages.
#[test]
fn black_body_defaults_and_errors_are_astropys() -> io::Result<()> {
    prints(
        "astrobaryon-blackbody-defaults",
        DEFAULTS,
        "temperature scale 5000.0 1.0\n\
         0.0 0.0 True\n\
         1210719.0590398123 erg / (Angstrom s sr cm2)\n\
         Temperature should be positive: [-5.] K\n\
         Temperature should be positive: [-1.5] K\n\
         Temperature should be positive: [-1.e-05] K\n\
         Temperature should be positive: [-12345.678] K\n",
    )
}

/// Black bodies at temperatures a table may hold, NaN, infinity and zero, called on one
/// wavelength and on several.
const NOT_FINITE: &str = r"from astrobaryon import units as u
from astrobaryon.modeling.models import BlackBody
from math import inf, nan


def main() -> Raises[None, ValueError]:
    slam = u.erg / (u.cm ** 2 * u.AA * u.s * u.sr)
    waves = Array([nan, 5500.0])
    for temperature in [nan, inf, 0.0]:
        body = BlackBody(temperature * u.K)
        star = BlackBody(temperature * u.K, 1.0 * slam)
        print(body(5500.0 * u.AA).value, star(5500.0 * u.AA).value)
        print(body(waves * u.AA).value, star(waves * u.AA).value)
        print(body.bolometric_flux.value, star.lambda_max.value, body.nu_max.value)
";

/// [`NOT_FINITE`] prints `AstroPy`'s numbers, and warns of its NaN wavelength. A NaN temperature stopped the program with the
/// error for one below zero (roadmap 1.9.1426).
#[test]
fn a_nan_temperature_gives_nan_as_astropy_does() -> io::Result<()> {
    prints_and_warns(
        "astrobaryon-blackbody-nan",
        NOT_FINITE,
        "nan nan\n[nan nan] [nan nan]\nnan nan nan\n\
         inf inf\n[nan inf] [nan inf]\ninf 0.0 inf\n\
         0.0 0.0\n[nan  0.] [nan  0.]\n0.0 inf 0.0\n",
        "AstropyUserWarning: Input contains invalid wavelength/frequency value(s)\n",
    )
}

/// Fits by `LevMarLSQFitter` of a black body per unit frequency and one per unit wavelength,
/// the steps of the script in [`black_bodies_fit_as_astropy`].
const FITS: &str = r"from astrobaryon import units as u
from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError
from astrobaryon.modeling.models import BlackBody
from math import sin


def main() -> Raises[None, NonFiniteValueError | ValueError]:
    x = Array.zeros(40)
    for i in range(40):
        x[i] = 1e14 + 2.5e13 * i
    y = BlackBody(6000.0 * u.K, 2.0)(x).value
    for i in range(40):
        y[i] = y[i] * (1.0 + 0.01 * sin(3.0 * i))
    fitter = LevMarLSQFitter()
    hot = fitter(BlackBody(5000.0 * u.K), x, y)
    print(hot.temperature.value, hot.scale.value)
    slam = u.erg / (u.cm ** 2 * u.AA * u.s * u.sr)
    w = Array.zeros(40)
    for i in range(40):
        w[i] = 3000.0 + 250.0 * i
    z = BlackBody(7000.0 * u.K, 3.0 * slam)(w).value
    for i in range(40):
        z[i] = z[i] * (1.0 + 0.01 * sin(5.0 * i))
    star = fitter(BlackBody(5000.0 * u.K, 1.0 * slam), w, z)
    print(star.temperature.value, star.scale.value)
";

/// `LevMarLSQFitter` fits black bodies to data, estimating their derivatives by differences as
/// `AstroPy` does for a model without `fit_deriv`, and gives `AstroPy` 8.0.3's parameters to
/// the last bit on Linux, as this script printed them, run with `NumPy`'s AVX-512 code off:
///
/// ```text
/// import numpy as np, math, astropy.units as u
/// from astropy.modeling.models import BlackBody
/// from astropy.modeling.fitting import LevMarLSQFitter
/// x = np.array([1e14 + 2.5e13 * i for i in range(40)])
/// y = BlackBody(temperature=6000.0 * u.K, scale=2.0)(x).value
/// y = np.array([y[i] * (1.0 + 0.01 * math.sin(3.0 * i)) for i in range(40)])
/// f = LevMarLSQFitter()
/// print(*f(BlackBody(temperature=5000.0 * u.K), x, y).parameters)
/// SLAM = u.erg / (u.cm**2 * u.s * u.AA * u.sr)
/// w = np.array([3000.0 + 250.0 * i for i in range(40)])
/// z = BlackBody(temperature=7000.0 * u.K, scale=3.0 * SLAM)(w).value
/// z = np.array([z[i] * (1.0 + 0.01 * math.sin(5.0 * i)) for i in range(40)])
/// print(*f(BlackBody(temperature=5000.0 * u.K, scale=1.0 * SLAM), w, z).parameters)
/// ```
///
/// Elsewhere the C library's last bits differ and a fit carries them on, as
/// `astrobaryon_fitting`'s test allows, so the test runs on Linux alone.
#[test]
fn black_bodies_fit_as_astropy() -> io::Result<()> {
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    prints(
        "astrobaryon-blackbody-fits",
        FITS,
        "5999.959822980931 2.000047998278538\n\
         6996.216491650316 3.0062475895085985\n",
    )
}

/// The models page's black body example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_black_body_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-modeling.md");
    let section = page.split("## Black bodies\n").nth(1).unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-blackbody-page", program, shown)
}

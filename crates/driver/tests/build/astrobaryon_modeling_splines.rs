//! Splines as models, the `NFW` halo, `SLSQPLSQFitter` and the helpers of
//! `astrobaryon.modeling.utils` (roadmap 4.2.7.9), against what `AstroPy` 8.0.3 recorded in
//! `tests/fixtures/astrobaryon_modeling_splines/`.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The program whose rows are compared, and `AstroPy`'s rows for the same calls.
const PROGRAM: &str = include_str!("../fixtures/astrobaryon_modeling_splines/models.byn");
/// `AstroPy`'s rows, as `record.py` wrote them.
const RECORDED: &str = include_str!("../fixtures/astrobaryon_modeling_splines/models.txt");

/// How far a number of the row `name` may stray from `AstroPy`'s, relative to it: 0, every bit,
/// for splines and helpers; what the reference page states for halos, whose units `AstroPy`
/// turns by rounded roots, and for the fits, which end where a step gains little.
fn tolerance(name: &str) -> f64 {
    let halo = ["default_", "mean_", "short_", "virial_"];
    if name.starts_with("slsqp") {
        1e-8
    } else if halo.iter().any(|start| name.starts_with(start)) {
        if name.ends_with("_speed") {
            1e-12
        } else {
            2e-14
        }
    } else {
        0.0
    }
}

/// Every row has `AstroPy`'s numbers within [`tolerance`], and its words exactly.
#[test]
fn splines_halos_and_slsqp_match_astropy() -> io::Result<()> {
    let directory = package("astrobaryon-modeling-splines", &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert_eq!(printed.lines().count(), RECORDED.lines().count());
    for (ours, recorded) in printed.lines().zip(RECORDED.lines()) {
        let ours: Vec<&str> = ours.split_whitespace().collect();
        let recorded: Vec<&str> = recorded.split_whitespace().collect();
        assert_eq!(ours.len(), recorded.len(), "{recorded:?}");
        let allowed = tolerance(recorded[0]);
        for (our, their) in ours.iter().zip(&recorded) {
            match (our.parse::<f64>(), their.parse::<f64>()) {
                (Ok(our), Ok(their)) => assert!(
                    (our - their).abs() <= allowed * their.abs(),
                    "{}: {our} for {their}",
                    recorded[0]
                ),
                _ => assert_eq!(our, their),
            }
        }
    }
    Ok(())
}

/// What a wrong call raises, with `AstroPy`'s messages; a spline before its fit; and a halo's
/// mass and concentration fitted to its densities.
const FORMS: &str = r#"import warnings

from astrobaryon import units as u
from astrobaryon.modeling.fitting import (
    LevMarLSQFitter, NonFiniteValueError, SLSQPLSQFitter, SplineExactKnotsFitter,
    SplineInterpolateFitter,
)
from astrobaryon.modeling.models import NFW, Gaussian1D, Spline1D


def main() -> Raises[None, NonFiniteValueError | ValueError | RuntimeError]:
    warnings.simplefilter("ignore")
    x = Array.linspace(0.0, 5.0, 12)
    print(Spline1D()(2.0), Spline1D().t, Spline1D(degree=5).degree)
    try:
        SplineExactKnotsFitter()(Spline1D(), x, x)
    except RuntimeError as error:
        print(error)
    line = SplineInterpolateFitter()(Spline1D(knots=[2.0], bounds=(0.0, 5.0)), x, 2.0 * x)
    print(f"{line(2.5):.6f} {line(2.5, nu=1):.6f} {line(6.0):.6f}")
    try:
        line.derivative(4)
    except ValueError as error:
        print(error)
    try:
        line.antiderivative(3)
    except ValueError as error:
        print(error)
    for text in ["200x", "manyc"]:
        try:
            NFW(massfactor=text)
        except ValueError as error:
            print(error)
    try:
        NFW(massfactor=("dark", 200.0))
    except ValueError as error:
        print(error)
    r = Array([2.0, 5.0, 10.0, 20.0, 50.0, 100.0])
    seen = NFW(mass=2.0e12 * u.M_sun, concentration=8.0)(r).value
    start = NFW(mass=1.0e12 * u.M_sun, concentration=6.0)
    start.redshift.fixed = True
    found = LevMarLSQFitter()(start, r, seen, weights=1.0 / seen)
    print(f"{found.mass.value:.4e} {found.concentration.value:.4f} {found.r_virial:.2f}")
    still = Gaussian1D()
    still.amplitude.fixed = True
    still.mean.fixed = True
    still.stddev.fixed = True
    try:
        SLSQPLSQFitter()(still, x, x)
    except ValueError as error:
        print(error)
"#;

/// [`FORMS`] prints `AstroPy`'s messages and numbers.
#[test]
fn splines_and_halos_have_astropys_forms() -> io::Result<()> {
    prints(
        "astrobaryon-spline-forms",
        FORMS,
        "\
         0.0 [0. 0. 0. 0. 1. 1. 1. 1.] 5\n\
         No knots have been provided\n\
         5.000000 2.000000 12.000000\n\
         Must have nu <= 3\n\
         Supported splines can have max degree 5, antiderivative degree will be 6\n\
         Massfactor 200x string not of the form '#m', '#c', or 'virial'\n\
         could not convert string to float: 'many'\n\
         Massfactor 'dark' not one of 'critical', 'mean', or 'virial'\n\
         2.0000e+12 8.0000 265.85 kpc\n\
         every parameter is fixed, so there is nothing to fit\n",
    )
}

/// The page's examples of splines and halos, read from the page itself, print what it shows.
#[test]
fn the_page_s_splines_and_halos_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-modeling.md");
    for (name, title) in [
        ("splines", "## Splines\n"),
        ("halos", "## Halos of dark matter\n"),
    ] {
        let section = page.split(title).nth(1).unwrap_or_default();
        let program = section.split("```python\n").nth(1).unwrap_or_default();
        let shown = section.split("```text\n").nth(1).unwrap_or_default();
        prints(
            &format!("astrobaryon-page-{name}"),
            program.split("```").next().unwrap_or_default(),
            shown.split("```").next().unwrap_or_default(),
        )?;
    }
    Ok(())
}

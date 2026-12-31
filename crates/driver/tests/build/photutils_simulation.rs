//! `photutils.simulation` (roadmap 4.7.81): random sources, noise and simulated images, against
//! what Photutils 3.2.0 recorded in `tests/fixtures/simulation/`.

use super::examples::prints;
use super::photutils_psf::{example_of, prints_beside};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The farthest a number may be from Photutils', as a share of itself: the truncated normal and the
/// Sersic profile go through special functions that differ from `SciPy`'s in the last
/// digits.
const CLOSE: f64 = 1e-14;

/// Whether two words are the same text, or numbers within `CLOSE` of each other.
fn agree(got: &str, want: &str) -> bool {
    got == want
        || matches!(
            (got.parse::<f64>(), want.parse::<f64>()),
            (Ok(got), Ok(want)) if (got - want).abs() <= CLOSE * want.abs()
        )
}

/// The values of each distribution for a seed, how each prints, Gaussian and Poisson noise, the
/// brightness of galaxies and the sky under four coordinate systems are Photutils'.
#[test]
fn draws_match_photutils() -> io::Result<()> {
    let directory = package(
        "photutils-simulation-draws",
        &[("main.byn", include_str!("../fixtures/simulation/draws.byn"))],
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/simulation/draws.txt");
    assert_eq!(printed.lines().count(), expected.lines().count());
    for (got, want) in printed.lines().zip(expected.lines()) {
        let same = got.split(' ').count() == want.split(' ').count()
            && got
                .split(' ')
                .zip(want.split(' '))
                .all(|(a, b)| agree(a, b));
        assert!(same, "got  {got}\nwant {want}");
    }
    Ok(())
}

/// Tables of random sources are Photutils' to the last digit, and images of stars and of galaxies,
/// blurred or not, within 1e-13 of the brightest pixel.
#[test]
fn images_match_photutils() -> io::Result<()> {
    prints_beside(
        "photutils-simulation-images",
        include_str!("../fixtures/simulation/images.byn"),
        "simulation",
        "60 of 60\n\
         <CircularGaussianPRF(flux=10., x_0=5., y_0=4., fwhm=2.5)>\n\
         <CircularGaussianPRF(flux=20., x_0=9., y_0=2., fwhm=2.5)>\n",
    )
}

/// Calls that make no sense raise Photutils' messages.
#[test]
fn bad_simulations_raise_their_errors() -> io::Result<()> {
    prints_beside(
        "photutils-simulation-errors",
        include_str!("../fixtures/simulation/errors.byn"),
        "simulation",
        include_str!("../fixtures/simulation/errors.txt"),
    )
}

/// A `psf_model` that is not averaged over the pixels, or is a program's own, is refused with a
/// message that says which models serve.
#[test]
fn other_blurs_are_refused() -> io::Result<()> {
    prints(
        "photutils-simulation-blurs",
        "\
from photutils.psf import GaussianPSF
from photutils.simulation import SersicSource, make_image


def main():
    try:
        sources = {\"x\": Array([5.0]), \"y\": Array([5.0])}
        print(make_image((10, 20), SersicSource(), sources, psf_model=GaussianPSF()).sum())
    except ValueError as error:
        print(error)
",
        "psf_model must be a model of photutils.psf that is averaged over the pixels: one whose \
         name ends in PRF, an ImagePSF or a GriddedPSFModel. Your own model is not supported as \
         psf_model yet.\n",
    )
}

/// The functions with one form in 1.0.0 are still values by their bare names, as decision 0105
/// promises: a second form would stop such a program from building.
#[test]
fn functions_of_one_form_are_still_values() -> io::Result<()> {
    prints(
        "photutils-simulation-values",
        "\
from photutils.simulation import apply_poisson_noise, make_galaxy_sources


def main() -> Raises[None, ValueError]:
    noisy = apply_poisson_noise
    galaxies = make_galaxy_sources
    print(noisy(Array.zeros((2, 3))).sum())
    print(len(galaxies(4)[\"flux\"]))
",
        "0.0\n4\n",
    )
}

/// The reference page's two examples run and print what the page shows.
#[test]
fn the_simulation_page_s_examples_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-simulation.md");
    let (program, shown) = example_of(page);
    prints("photutils-simulation-page", program, shown)?;
    let random_numbers = page.find("### Random numbers").expect("the page's section");
    let (program, shown) = example_of(&page[random_numbers..]);
    prints("photutils-simulation-shared", program, shown)
}

//! The four programs of `docs/reference/astropy-tutorials.md`, which follow the steps of the
//! `Learn AstroPy` tutorials: each Baryon version builds, runs without a warning and prints the text
//! the page gives, which `AstroPy` 8.0.3 printed (roadmap 4.2.19.21).
//! `tests/fixtures/astropy_tutorials/run_astropy.py` runs the page's `AstroPy` programs again and
//! compares.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;

/// The page.
const PAGE: &str = include_str!("../../../../docs/reference/astropy-tutorials.md");

/// The text between `start` and the line that ends a block, in `section`.
fn block<'a>(section: &'a str, start: &str) -> &'a str {
    let after = section.split(start).nth(1).unwrap_or_default();
    after.split("```\n").next().unwrap_or_default()
}

/// Builds and runs the Baryon program under the heading `title`, and compares what it prints.
fn runs(title: &str, name: &str) -> io::Result<()> {
    let section = PAGE.split(&format!("\n## {title}\n")).nth(1);
    let section = section.unwrap_or_default();
    let program = block(section, "With Baryon:\n\n```python\n");
    let printed = block(section, "Both print:\n\n```text\n");
    assert!(!program.is_empty() && !printed.is_empty(), "{title}");
    prints(name, program, printed)
}

/// A header read, changed and saved, twice.
#[test]
fn the_header_prints_what_astropy_does() -> io::Result<()> {
    runs("Reading and changing a header", "astropy-tutorial-header")
}

/// Lines, a compound model and a program's own model fitted.
#[test]
fn the_fits_print_what_astropy_does() -> io::Result<()> {
    runs("Fitting models to data", "astropy-tutorial-models")
}

/// A spectrum traced, extracted, calibrated and measured.
#[test]
fn the_spectrum_prints_what_astropy_does() -> io::Result<()> {
    let title = "From a picture of a spectrum to a speed";
    runs(title, "astropy-tutorial-spectrum")
}

/// Distances and ages in two cosmologies.
#[test]
fn the_distances_print_what_astropy_does() -> io::Result<()> {
    runs("Distance against redshift", "astropy-tutorial-redshift")
}

/// `Linear1D`'s inverse, whose parameters are `AstroPy`'s, and the `memmap` and `origin` that
/// `AstroPy`'s programs give.
#[test]
fn the_small_names_the_tutorials_use_work() -> io::Result<()> {
    prints(
        "astropy-tutorial-names",
        "\
from astrobaryon.modeling.models import Linear1D
from astrobaryon.visualization.wcsaxes import WCSAxes
from astrobaryon.wcs import WCS
import fits


def main() -> Raises[None, OSError | ValueError | KeyError]:
    back = Linear1D(0.3, 7.0).inverse
    print(back.parameters, back(7.6))
    print(Linear1D(-2.5, 1.5).inverse.parameters, Linear1D(0.0, 1.0).inverse.parameters)
    image: Array[f64, 2] = Array.arange(12.0).reshape(3, 4).copy()
    fits.writeto(\"small.fits\", image, overwrite=True)
    with fits.open(\"small.fits\", memmap=True) as hdul:
        print(hdul[0].data.shape)
    with fits.open(\"small.fits\", \"update\", memmap=False) as hdul:
        print(hdul[0].data.shape)
    w = WCS(naxis=2)
    w.wcs.ctype = [\"RA---TAN\", \"DEC--TAN\"]
    ax = WCSAxes(w)
    ax.imshow(image, origin=\"lower\", cmap=\"gray\")
    print(len(ax.images))
",
        "\
[  3.33333333 -23.33333333] 1.9999999999999964
[-0.4  0.6] [ inf -inf]
(3, 4)
(3, 4)
1
",
    )
}

/// An image with row 0 at the top is refused on a sky plot, with `AstroPy`'s message.
#[test]
fn a_sky_image_from_the_top_is_refused() -> io::Result<()> {
    let program = "\
from astrobaryon.visualization.wcsaxes import WCSAxes
from astrobaryon.wcs import WCS


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = [\"RA---TAN\", \"DEC--TAN\"]
    ax = WCSAxes(w)
    ax.imshow(Array.zeros((2, 2)), origin=\"upper\")
";
    let directory = package("astropy-tutorial-origin", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = super::program_command(&executable).output()?;
    assert!(!ran.status.success());
    let text = stderr(&ran);
    assert!(
        text.contains("Cannot use images with origin='upper' in WCSAxes."),
        "{text}"
    );
    Ok(())
}

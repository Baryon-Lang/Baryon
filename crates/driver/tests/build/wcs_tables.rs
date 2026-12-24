//! The lookup-table distortions of `astrobaryon.wcs`, those of Hubble's images (roadmap
//! 4.2.18.57), against what `AstroPy` 8.0.3 prints for the headers and tables of
//! `tests/fixtures/wcs/tables.fits`, and what is said of a table that cannot be read.

use super::examples::prints;
use super::wcs::fixture_output;
use std::io;

/// Nine headers with tables along both axes, along the second only, transposed, offset, of the
/// older `AXISCORR` form and none map pixels on, between and past the tables' values, and back, as
/// in `AstroPy`, with `minerr` too.
#[test]
fn lookup_tables_match_astropy() -> io::Result<()> {
    let ran = fixture_output(
        "astrobaryon-wcs-tables",
        include_str!("../fixtures/wcs/tables.byn"),
        &["tables.fits"],
    )?;
    let expected = include_str!("../fixtures/wcs/tables.txt");
    for (line, (ours, theirs)) in ran.lines().zip(expected.lines()).enumerate() {
        assert_eq!(ours, theirs, "line {}", line + 1);
    }
    assert_eq!(ran.lines().count(), expected.lines().count());
    Ok(())
}

/// The reference page's example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_lookup_table_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page.split("### Lookup tables\n").nth(1).unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    assert_eq!(
        fixture_output("astrobaryon-wcs-tables-page", program, &["tables.fits"])?,
        shown
    );
    Ok(())
}

/// Headers whose table is not given, not in the file or no table, more axes than two, and a header
/// with a detector's tables alone, which is read without them as in `AstroPy`.
const ERRORS: &str = "\
import fits
from astrobaryon.wcs import WCS


def main() -> Raises[None, KeyError]:
    for name in [\"CPDIS1\", \"CPDIS2\", \"CQDIS1\", \"D2IMDIS1\"]:
        header = plain()
        header[name] = \"Lookup\"
        try:
            print(name, WCS(header).has_distortion)
        except ValueError as error:
            print(error)
    header = plain()
    header[\"CPDIS1\"] = \"Lookup\"
    header[\"CPERR1\"] = 0.125
    try:
        print(WCS(header).naxis)
    except ValueError as error:
        print(error)
    told(header, 0.0)
    told(header, 0.2)
    header.append((\"DP1\", \"EXTVER: 3\"))
    header.append((\"DP1\", \"AXIS.1: 1\"))
    told(header, 0.0)
    header[\"CPDIS1\"] = \"Polynomial\"
    told(header, 0.0)


def plain() -> Raises[fits.Header, KeyError]:
    header = fits.Header()
    header[\"CTYPE1\"] = \"RA---TAN\"
    header[\"CTYPE2\"] = \"DEC--TAN\"
    return header


def told(header: fits.Header, minerr: f64) -> None:
    try:
        w = WCS(header, fits.HDUList([fits.PrimaryHDU()]), minerr=minerr)
        print(w.has_distortion)
    except KeyError as error:
        print(error)
    except ValueError as error:
        print(error)
    except OSError as error:
        print(error)
";

/// A header whose distortion is a table in the file is refused when it is read alone, not mapped
/// without it (issue #2940), and every table that cannot be read is an error that names it.
#[test]
fn a_table_that_is_not_there_is_named() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-tables-errors",
        ERRORS,
        "the lookup table CPDIS1 names is in the file: give WCS the file's HDUs too, \
         WCS(header, hdul), or delete the CPDIS cards to leave out their shifts\n\
         the lookup table CPDIS2 names is in the file: give WCS the file's HDUs too, \
         WCS(header, hdul), or delete the CPDIS cards to leave out their shifts\n\
         the distortion CQDIS1 names, of world coordinates, is not built\n\
         D2IMDIS1 False\n\
         the lookup table CPDIS1 names is in the file: give WCS the file's HDUs too, \
         WCS(header, hdul), or delete the CPDIS cards to leave out shifts of up to 0.125 pixels\n\
         \"Keyword 'DP1.AXIS.1' not found.\"\n\
         False\n\
         \"Extension ('WCSDVARR', 3) not found.\"\n\
         CPDIS1: the distortion 'Polynomial' is not built, only 'Lookup'\n",
    )
}

/// A cutout and the image it came from, whose tables both have, and what `sub` and points of
/// other axes say.
const CUTOUT: &str = "\
import fits
from astrobaryon.nddata import Cutout2D, NoOverlapError, PartialOverlapError
from astrobaryon.wcs import WCS


def main() -> Raises[
    None, OSError | KeyError | ValueError | NoOverlapError | PartialOverlapError,
]:
    hdul = fits.open(\"tables.fits\")
    w = WCS(hdul[\"SCI\", 1].header, hdul)
    cut = Cutout2D(Array.zeros((128, 128)), (70.0, 40.0), (21, 31), wcs=w)
    places = [(0.0, 0.0), (7.5, 11.25), (30.0, 20.0)]
    columns = [cut.to_original_position(place) for place in places]
    small = cut.wcs
    if small is not None:
        for k in range(3):
            x, y = places[k]
            column, row = columns[k]
            first, second = small.pixel_to_world_values(x, y)
            across, up = w.pixel_to_world_values(column, row)
            print(abs(first - across) < 1.0e-12, abs(second - up) < 1.0e-12)
        print(small.has_distortion)
    print(w.celestial.has_distortion)
    try:
        print(w.sub([2, 1]).naxis)
    except ValueError as error:
        print(error)
";

/// A cutout's tables move with its corner, so a pixel keeps its place on the sky, where
/// `AstroPy`'s do not, and the two axes of a table cannot be taken apart.
#[test]
fn a_cutout_keeps_the_places_of_its_pixels() -> io::Result<()> {
    let ran = fixture_output("astrobaryon-wcs-tables-cutout", CUTOUT, &["tables.fits"])?;
    assert_eq!(
        ran,
        "True True\nTrue True\nTrue True\nTrue\nTrue\n\
         a distortion is of the axes 1 and 2, in that order\n"
    );
    Ok(())
}

//! `validate`, what is wrong with a file's coordinates (roadmap 3.32.5): the faults `AstroPy` 8.0.3
//! finds, in Baryon's words, on a file on disk, and the reference page's example.

use super::examples::prints;
use std::io;

/// Twenty HDUs, with one fault, several or none, are reported with the faults, the dates and the
/// units `AstroPy` reports, in its order and layout, and the first HDU, which has no data, is left
/// out.
#[test]
fn each_fault_of_a_header_is_told() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-validate",
        include_str!("../fixtures/wcs/validate.byn"),
        include_str!("../fixtures/wcs/validate.txt"),
    )
}

/// `validate` takes a file's name, tells what `WCS` can't use in the words of its error, and
/// raises `OSError` for a file that isn't there.
#[test]
fn a_file_is_checked_by_its_name() -> io::Result<()> {
    let program = r#"import fits
from astrobaryon.wcs import validate


def main() -> Raises[None, KeyError | OSError]:
    header = fits.Header(["CTYPE1  = 'RA---TAN'", "CTYPE2  = 'DEC--TAN'", "CUNIT1  = 'blah'"])
    fits.writeto("checked.fits", Array.zeros((2, 2)), header)
    print(validate("checked.fits"))
    header["CUNIT1"] = "deg"
    header["CRVAL1"] = "ten"
    fits.writeto("checked.fits", Array.zeros((2, 2)), header, overwrite=True)
    print(validate("checked.fits")[0][0][0])
    try:
        print(len(validate("missing.fits")))
    except OSError:
        print("no file")
"#;
    let shown = "HDU 0 (PRIMARY):\n  WCS key ' ':\n    \
                 - CUNIT1: a celestial axis needs an angle, not 'blah'\n\
                 Keyword 'CRVAL1' does not hold a number.\nno file\n";
    prints("astrobaryon-wcs-validate-file", program, shown)
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_example_of_validate_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page.split("\n## Checking a file's coordinates\n").nth(1);
    let section = section.unwrap_or_default();
    let program = section.split("```python\n").nth(1).unwrap_or_default();
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    prints(
        "astrobaryon-wcs-validate-page",
        &program[..program.find("```").unwrap_or_default()],
        &shown[..shown.find("```").unwrap_or_default()],
    )
}

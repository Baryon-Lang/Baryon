//! Random groups, `fits.GroupsHDU`, `GroupData` and `Group` (roadmap 4.2.5.14), against what
//! `AstroPy` 8.0.3 reads from and writes to the files of `tests/fixtures/fits_groups/`, which its
//! `generate.py` made. The programs run under Valgrind on Linux.

use super::time_columns::{fixture, run};
use std::fs;
use std::io;

/// Parameters, images and headers read from a file are `AstroPy`'s, and the groups a program makes,
/// and a list of HDUs it opened and writes again, are `AstroPy`'s files byte for byte. The copy
/// lost most of the groups before (issue #3465).
#[test]
fn groups_are_read_and_written_as_astropy_does() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_groups/main.byn");
    let files = [
        "fits_groups/groups.fits",
        "fits_groups/followed.fits",
        "fits_groups/scaled.fits",
    ];
    let (shown, written) = run(
        "fits-groups",
        program,
        &files,
        &["made.fits", "copied.fits"],
    )?;
    let expected = concat!(
        include_str!("../fixtures/fits_groups/main.txt"),
        include_str!("../fixtures/fits_groups/made.txt")
    );
    assert_eq!(shown, expected);
    assert_eq!(written[0], fs::read(fixture(files[0]))?);
    assert_eq!(written[1], fs::read(fixture(files[1]))?);
    Ok(())
}

/// A damaged file whose `BITPIX` is none of the six that FITS has raises `OSError` when its groups
/// are read; it gave numbers of the wrong size, or stopped the program.
#[test]
fn a_bitpix_that_fits_does_not_have_is_an_error() -> io::Result<()> {
    let program = r#"import fits
from pathlib import Path


def main() -> Raises[None, OSError]:
    data = Path("groups.fits").read_bytes()
    for wrong in ["-33", " 24"]:  # in place of the -32 of the second card
        data[107:110] = wrong.encode()
        Path("damaged.fits").write_bytes(data)
        try:
            with fits.open("damaged.fits") as hdul:
                groups: fits.GroupData = hdul[0].data
                print(len(groups))
        except OSError as error:
            print(error)
"#;
    let (shown, _) = run(
        "fits-groups-damaged",
        program,
        &["fits_groups/groups.fits"],
        &[],
    )?;
    let expected = "damaged.fits: the FITS header has BITPIX = -33\n\
                    damaged.fits: the FITS header has BITPIX = 24\n";
    assert_eq!(shown, expected);
    Ok(())
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/fits-groups.md");
    let block = |fence: &str| {
        let text = page.split(fence).nth(1).unwrap_or_default();
        &text[..text.find("```").unwrap_or_default()]
    };
    let (shown, _) = run("fits-groups-page", block("```python\n"), &[], &[])?;
    assert_eq!(shown, block("```text\n"));
    Ok(())
}

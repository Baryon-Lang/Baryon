//! `AstroBaryon`'s cutouts, `astrobaryon.nddata` (roadmap 4.2.15.1), against the results
//! `AstroPy` 8.0.3 recorded in `tests/fixtures/nddata/`, and `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// `Cutout2D` gives `AstroPy`'s cutouts, positions, centres, bounding boxes, origins and
/// moved world coordinate systems in 240 recorded cases, or its error, to the bit; a sky
/// position's pixel within 1e-8 pixels.
#[test]
fn cutouts_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/nddata/cutouts.byn");
    let directory = package("astrobaryon-cutouts", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/nddata");
    fs::copy(fixtures.join("cutouts.txt"), directory.join("cutouts.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A sky position or an angle without a world coordinate system, an unknown mode, a position
/// that is not finite, no overlap and a partial one in `"strict"` mode raise `AstroPy`'s
/// messages.
#[test]
fn bad_cutouts_raise_astropy_s_errors() -> io::Result<()> {
    prints(
        "astrobaryon-cutout-errors",
        include_str!("../fixtures/nddata/errors.byn"),
        "wcs must be input if position is a SkyCoord\n\
         wcs must be input if any element of size has angular units\n\
         Valid modes are 'partial', 'trim', and 'strict'.\n\
         Input position contains invalid values (NaNs or infs).\n\
         Arrays do not overlap.\n\
         Arrays overlap only partially.\n\
         Mode can be only \"partial\", \"trim\", or \"strict\".\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_nddata_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-nddata.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-nddata-page", program, shown)
}

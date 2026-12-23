//! `AstroBaryon`'s multiband Lomb-Scargle periodogram, `LombScargleMultiband` of
//! `astrobaryon.timeseries` (roadmap 4.2.9.7), against the results `AstroPy` 8.0.3 recorded in
//! `tests/fixtures/lombscargle_multiband/`, and its errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Both methods' periodograms, the frequency grids, models, parameters and means agree with
/// `AstroPy`'s in 274 recorded cases, within the bounds `multiband.byn` gives.
#[test]
fn multiband_periodograms_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/lombscargle_multiband/multiband.byn");
    let directory = package(
        "astrobaryon-lombscargle-multiband",
        &[("main.byn", program)],
    )?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lombscargle_multiband");
    fs::copy(
        fixtures.join("multiband.txt"),
        directory.join("multiband.txt"),
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Mistakes raise `AstroPy`'s messages where it has one, and observations sorted by band give
/// each band's model its own mean, as `AstroPy` gives it for observations in its order.
#[test]
fn multiband_errors_and_means_are_right() -> io::Result<()> {
    prints(
        "astrobaryon-lombscargle-multiband-errors",
        include_str!("../fixtures/lombscargle_multiband/errors.byn"),
        "Inputs (t, y, bands, dy) must have the same length\n\
         nterms_base and nterms_band must be 0 or more\n\
         At least one of nterms_base and nterms_band must be greater than 0.\n\
         Invalid Method: magic\n\
         invalid method: magic\n\
         normalization='bad' not recognized\n\
         bands_fit does not match training data: no observations in i\n\
         Singular matrix\n\
         zero-size array to reduction operation maximum which has no identity\n\
         [[1.06626976 1.74596219]\n \
         [8.06901419 9.65226614]]\n\
         [[8.06901419 9.65226614]\n \
         [1.06626976 1.74596219]]\n\
         [1.25 1.25 1.25 1.25 8.75 8.75 8.75 8.75]\n",
    )
}

/// The reference page's example of several filters runs and prints the output the page shows.
#[test]
fn the_multiband_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-lombscargle.md");
    let section = page
        .split("## Several filters\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-lombscargle-multiband-page", program, shown)
}

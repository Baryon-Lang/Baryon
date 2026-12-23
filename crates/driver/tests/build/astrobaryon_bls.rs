//! `AstroBaryon`'s box least-squares periodogram, `astrobaryon.timeseries` (roadmap
//! 4.2.9.2), against the results `AstroPy` 8.0.3 recorded in `tests/fixtures/bls/`, and
//! `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Both methods' periodograms, the period grids, models, masks and transit statistics are
/// `AstroPy`'s bits in 160 recorded cases, but the comparison sinusoid: its amplitude within
/// 1e-14 and its log likelihood within 1e-12.
#[test]
fn box_periodograms_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/bls/bls.byn");
    let directory = package("astrobaryon-bls", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bls");
    fs::copy(fixtures.join("bls.txt"), directory.join("bls.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Bad periods, durations and settings raise `AstroPy`'s messages, and `NumPy`'s for a
/// transit with no observation in it.
#[test]
fn bad_box_searches_raise_astropy_s_errors() -> io::Result<()> {
    prints(
        "astrobaryon-bls-errors",
        include_str!("../fixtures/bls/errors.byn"),
        "The maximum transit duration must be shorter than the minimum period\n\
         oversample must be greater than or equal to 1\n\
         Unrecognized method 'magic'\n\
         allowed methods are: ['snr', 'likelihood']\n\
         Unrecognized method 'magic'\n\
         allowed methods are: ['fast', 'slow']\n\
         minimum_n_transit must be greater than 1\n\
         minimum_period must be positive\n\
         Invalid inputs for period and/or duration\n\
         zero-size array to reduction operation minimum which has no identity\n\
         duration must be 1-dimensional\n\
         period must be 1-dimensional\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_bls_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-bls.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-bls-page", program, shown)
}

/// Degenerate searches raise or answer instead of panicking or reading out of bounds: a time
/// that folds to the end of its period lands in the last bin, a grid too fine to count raises
/// `NumPy`'s message, empty times raise the reduction messages, and NaN and infinite times, on
/// which `AstroPy` crashes, raise a message (issue #1963).
#[test]
fn degenerate_box_searches_raise_instead_of_panicking() -> io::Result<()> {
    prints(
        "astrobaryon-bls-degenerate",
        include_str!("../fixtures/bls/degenerate.byn"),
        "1\n\
         Maximum allowed size exceeded\n\
         1\n\
         zero-size array to reduction operation minimum which has no identity\n\
         zero-size array to reduction operation maximum which has no identity\n\
         the box search needs finite times; t has nan\n\
         the box search needs finite times; t has nan\n\
         the box search needs finite times; t has inf\n\
         the box search needs finite times; t has inf\n",
    )
}

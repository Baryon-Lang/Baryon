//! `AstroBaryon`'s Lomb-Scargle periodogram, `astrobaryon.timeseries` (roadmap 4.2.9.2),
//! against the results `AstroPy` 8.0.3 recorded in `tests/fixtures/lombscargle/`, and
//! `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Every method's periodogram, the models, fits, distributions and false-alarm statistics
/// agree with `AstroPy`'s in 374 recorded cases, within the bounds `lombscargle.byn` gives.
#[test]
fn periodograms_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/lombscargle/lombscargle.byn");
    let directory = package("astrobaryon-lombscargle", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lombscargle");
    fs::copy(
        fixtures.join("lombscargle.txt"),
        directory.join("lombscargle.txt"),
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Methods the data does not suit, unknown names and singular fits raise `AstroPy`'s
/// messages.
#[test]
fn bad_periodograms_raise_astropy_s_errors() -> io::Result<()> {
    prints(
        "astrobaryon-lombscargle-errors",
        include_str!("../fixtures/lombscargle/errors.byn"),
        "invalid method: magic\n\
         scipy method does not support fit_mean=True\n\
         scipy method only supports uniform uncertainties dy\n\
         frequency must be a regular grid\n\
         nterms != 1 only supported with 'chi2' or 'fastchi2' methods\n\
         normalization='bad' not recognized\n\
         Cannot have nterms = 0 without fitting bias\n\
         cannot have nterms=0 and no bias\n\
         Frequencies must be positive\n\
         false alarm probability is not implemented for multiterm periodograms.\n\
         false alarm probability is implemented only for periodograms of centered data.\n\
         Unrecognized method: magic\n\
         normalization='bad' is not recognized\n\
         Singular matrix\n",
    )
}

/// Periodograms and bootstraps divided among the cores give the bits of the undivided ones, and
/// a fit that fails in one raises.
#[test]
fn periodograms_on_every_core_keep_their_bits() -> io::Result<()> {
    prints(
        "astrobaryon-lombscargle-shared",
        include_str!("../fixtures/lombscargle/shared.byn"),
        "slow True\n\
         cython True\n\
         scipy True\n\
         chi2 True\n\
         flexible True\n\
         [1.         0.91333333 0.67333333 0.36666667 0.04      ]\n\
         Singular matrix\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_lombscargle_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-lombscargle.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-lombscargle-page", program, shown)
}

/// Degenerate periodograms raise a catchable `ValueError` instead of panicking or reading out of
/// bounds: negative nterms, fast-method settings outside their range, a grid past any array (issue
/// #1961), non-finite times, no bootstraps, no times, and a frequency grid that cannot be counted.
#[test]
fn degenerate_periodograms_raise_instead_of_panicking() -> io::Result<()> {
    prints(
        "astrobaryon-lombscargle-degenerate",
        include_str!("../fixtures/lombscargle/degenerate.byn"),
        "nterms must be 0 or more, not -1\n\
         mfft must be from 1 to 16 for a grid of 16 points, not 100\n\
         mfft must be from 1 to 16 for a grid of 16 points, not 0\n\
         mfft must be from 1 to 16 for a grid of 16 points, not 175\n\
         oversampling must be at least 1, not 0\n\
         Maximum allowed dimension exceeded\n\
         Maximum allowed dimension exceeded\n\
         [0.33333333 0.33333333]\n\
         the fast methods need finite times; t has nan\n\
         n_bootstraps must be at least 1, not 0\n\
         zero-size array to reduction operation maximum which has no identity\n\
         zero-size array to reduction operation minimum which has no identity\n\
         cannot convert float NaN to integer\n\
         cannot convert float NaN to integer\n",
    )
}

/// A long light curve far above zero keeps its digits: the height of its peak is as close to the
/// exact one as `AstroPy`'s, which sums added in order are not.
#[test]
fn a_long_light_curve_keeps_its_digits() -> io::Result<()> {
    prints(
        "astrobaryon-lombscargle-long",
        include_str!("../fixtures/lombscargle/long.byn"),
        "fast True\nslow True\ncython True\nchi2 True\n",
    )
}

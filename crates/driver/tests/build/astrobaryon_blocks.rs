//! `AstroBaryon`'s Bayesian blocks and fitted histograms, `astrobaryon.stats` (roadmap
//! 4.2.9.2), against the results `AstroPy` 8.0.3 recorded in `tests/fixtures/blocks/`, and
//! `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// `bayesian_blocks`, `histogram` and the bin-width rules give `AstroPy`'s edges, counts and
/// widths to the bit, and its error messages, in 410 recorded cases.
#[test]
fn blocks_and_histograms_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/blocks/blocks.byn");
    let directory = package("astrobaryon-blocks", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/blocks");
    fs::copy(fixtures.join("blocks.txt"), directory.join("blocks.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Equal, given, weighed and fitted bins of 300,000 elements, which the cores share, hold what
/// `NumPy` and `AstroPy` count, and `HistEqStretch` of as many gives `AstroPy`'s values (roadmap
/// 4.2.9.11).
#[test]
fn histograms_of_many_elements_match_numpy() -> io::Result<()> {
    prints(
        "astrobaryon-blocks-many",
        include_str!("../fixtures/blocks/many.byn"),
        include_str!("../fixtures/blocks/many.txt"),
    )
}

/// Bad data and settings raise `AstroPy`'s messages, and `NumPy`'s for the histograms' bins.
#[test]
fn bad_blocks_raise_astropy_s_errors() -> io::Result<()> {
    prints(
        "astrobaryon-blocks-errors",
        include_str!("../fixtures/blocks/errors.byn"),
        "If sigma is specified, x must be specified\n\
         x does not match shape of t\n\
         Repeated values in t not supported when x is specified\n\
         sigma does not match the shape of x\n\
         x must be non-negative integer counts for fitness='events'\n\
         Regular events must have only 0 and 1 in x\n\
         x must be specified for point measures\n\
         ``ncp_prior`` cannot be computed as neither ``gamma`` nor ``p0`` is defined.\n\
         fitness parameter not understood\n\
         unrecognized bin code: 'sturges'\n\
         `bins` must be positive, when an integer\n\
         max must be larger than min in range parameter.\n\
         `bins` must increase monotonically, when an array\n\
         data should have more than three entries\n",
    )
}

/// Data whose range overflows, binned by a rule.
const OVERFLOWING: &str = "\
from astrobaryon.stats import histogram


def main() -> None:
    try:
        print(histogram(Array([1e308, -1e308, 1e308, 1.0]), \"knuth\"))
    except ValueError as error:
        print(error.message)
";

/// A rule whose edges do not rise raises `NumPy`'s error, as `AstroPy`'s `histogram` does,
/// where the counts of those edges came back (roadmap 1.9.2006).
#[test]
fn a_rule_with_falling_edges_raises() -> io::Result<()> {
    let printed = "`bins` must increase monotonically, when an array\n";
    prints("astrobaryon-blocks-overflow", OVERFLOWING, printed)
}

/// Data with one NaN among its values.
const ONE_NAN: &str = "\
from math import nan

from astrobaryon.stats import histogram, knuth_bin_width


def main() -> Raises[None, ValueError]:
    data = Array([3.0, nan, 2.0, 2.0, 7.5])
    print(knuth_bin_width(data, True), histogram(data, \"knuth\"))
";

/// Knuth's rule gives data with a NaN a NaN width and NaN edges, as `AstroPy`, where it left the
/// NaN out without saying so.
#[test]
fn knuth_s_rule_keeps_a_nan() -> io::Result<()> {
    let printed = "(nan, [nan nan nan]) ([0 1], [nan nan nan])\n";
    prints("astrobaryon-blocks-nan", ONE_NAN, printed)
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_blocks_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-blocks.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-blocks-page", program, shown)
}

/// Degenerate histograms raise `NumPy`'s message or count nothing instead of panicking: a range
/// too wide for finite bins, a single bin past the largest f64, and empty data. All-NaN data has
/// NaN edges, and the last bin holds every value, as in `AstroPy` 8.0.3 (issue #3051).
#[test]
fn degenerate_histograms_raise_instead_of_panicking() -> io::Result<()> {
    prints(
        "astrobaryon-blocks-degenerate",
        include_str!("../fixtures/blocks/degenerate.byn"),
        "Too many bins for data range. Cannot create 4 finite-sized bins.\n\
         Too many bins for data range. Cannot create 4 finite-sized bins.\n\
         Too many bins for data range. Cannot create 1 finite-sized bins.\n\
         nan\n\
         (nan, [nan nan nan])\n\
         ([0 4], [nan nan nan])\n\
         ([], [])\n",
    )
}

//! `AstroBaryon`'s information criteria, count statistics, `SigmaClippedStats`, biweight
//! covariance, exposure tools and `RipleysKEstimator` (roadmap 4.2.9.6), against the results
//! `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_stats_rest/`, and `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// 240 recorded cases give `AstroPy`'s results to the bit, or within the bound `rest.byn` names.
#[test]
fn the_rest_of_stats_matches_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_stats_rest/rest.byn");
    let directory = package("astrobaryon-stats-rest", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let recorded = fixtures.join("astrobaryon_stats_rest/rest.txt");
    fs::copy(recorded, directory.join("rest.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Settings `AstroPy` refuses raise its messages, and nothing left to measure gives NaN.
#[test]
fn bad_settings_raise_astropy_s_errors() -> io::Result<()> {
    prints(
        "astrobaryon-stats-rest-errors",
        include_str!("../fixtures/astrobaryon_stats_rest/errors.byn"),
        "sizes of x and success must match\n\
         Unrecognized interval: exact\n\
         Intervals must be restricted to [0,1]\n\
         Breaks must be strictly increasing\n\
         Total weights in each subinterval must be nonnegative\n\
         At least one interval must have positive exposure\n\
         3 breaks need 2 totals, not 1\n\
         n must be positive\n\
         x and y must have the same shape.\n\
         M must hold one centre for each of the 2 rows\n\
         input data is all masked\n\
         mean_ is an invalid cenfunc.\n\
         Mask and data not compatible: data size is 2, mask size is 1.\n\
         area is expected to be a positive number. Got 0.0.\n\
         data must be an n by 2 array, where n is the number of observed points.\n\
         mode edge is not implemented.\n\
         mode ohser needs x_max\n\
         inf\n\
         nan nan nan 0.0\n\
         0.0 0.5 1.0 nan\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_models_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-stats-models.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-stats-models-page", program, shown)
}

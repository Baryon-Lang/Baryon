//! `AstroBaryon`'s circular statistics, Kuiper tests, resampling and confidence intervals,
//! `astrobaryon.stats` (roadmap 4.2.9.3), against the results `AstroPy` 8.0.3 recorded in
//! `tests/fixtures/statistics/`, and `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far the circular statistics may stray from `AstroPy`'s where the C library is not glibc,
/// as `AstroPy`'s was when it recorded them: 1e-14 of the value, or of 1 when it is smaller, the
/// bound the chief designer approved for the platform's last-bit differences in its maths
/// functions (2026-12-13). On Linux it is 0, every bit.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0"
    } else {
        "1e-14"
    }
}

/// Every statistic, test and interval gives `AstroPy`'s results in 435 recorded cases, to the
/// bit, to [`tolerance`] for the circular statistics, or within the bound `statistics.byn` names
/// for each other kind.
#[test]
fn statistics_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/statistics/statistics.byn");
    let directory = package("astrobaryon-statistics", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/statistics");
    fs::copy(
        fixtures.join("statistics.txt"),
        directory.join("statistics.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Bad weights, data and settings raise `AstroPy`'s messages, and so do empty data, NaN and
/// negative counts, several of which stopped the program before (roadmap 1.9.1302 to 1.9.1306,
/// Neon's issues #1842 to #1846).
#[test]
fn bad_statistics_raise_astropy_s_errors() -> io::Result<()> {
    prints(
        "astrobaryon-statistics-errors",
        include_str!("../fixtures/statistics/errors.byn"),
        "Weights and data have inconsistent shape.\n\
         alpha and beta must be arrays of the same size\n\
         Must have 0<=D<=2 by definition of the Kuiper test\n\
         kuiper_two only accepts non-nan inputs\n\
         neither 'samples' nor 'bootnum' can be less than 1.\n\
         confidence level must be in (0, 1).\n\
         data must contain at least one measurement.\n\
         confidence_level must be between 0. and 1.\n\
         n must be positive\n\
         k must be in {0, 1, .., n}\n\
         Unrecognized interval: exact\n\
         Only sigma=1 supported for interval root-n\n\
         background not supported for interval pearson\n\
         confidence_level not supported for interval sherpagehrels\n\
         Set confidence_level for method kraft-burrows-nousek. (sigma is ignored.)\n\
         confidence_level must be a number between 0 and 1.\n\
         Background must be >= 0.\n\
         Invalid method for Poisson confidence intervals: exact\n\
         (nan, 0.0) (nan, 0.0)\n\
         arange: cannot compute length\n\
         zero-size array to reduction operation maximum which has no identity\n\
         arange: cannot compute length\n\
         arange: cannot compute length\n\
         arange: cannot compute length\n\
         Maximum allowed size exceeded\n\
         float division by zero\n\
         index -1 is out of bounds for axis 0 with size 0\n\
         index -1 is out of bounds for axis 0 with size 0\n\
         high <= 0\n\
         high <= 0\n\
         math domain error\n\
         math domain error\n",
    )
}

/// The same seed gives the same bootstrap samples, every element drawn from the data, and
/// `bootfunc` sees each sample: the mean of each is the mean of its row.
#[test]
fn bootstrap_samples_repeat_with_a_seed() -> io::Result<()> {
    let program = "\
from astrobaryon.stats import bootstrap


def mean(x: Array[f64, 1]) -> f64:
    return x.mean()


def main() -> Raises[None, ValueError]:
    data = Array([1.0, 2.0, 4.0, 8.0])
    first = bootstrap(data, 50, 6, seed=11)
    second = bootstrap(data, 50, 6, seed=11)
    means = bootstrap(data, 50, 6, bootfunc=mean, seed=11)
    same = True
    drawn = True
    averaged = True
    for i in range(50):
        total = 0.0
        for j in range(6):
            same = same and first[i, j] == second[i, j]
            value = first[i, j]
            drawn = drawn and (value == 1.0 or value == 2.0 or value == 4.0 or value == 8.0)
            total += value
        averaged = averaged and abs(means[i] - total / 6.0) < 1e-12
    print(first.shape, means.shape, same, drawn, averaged)
";
    prints(
        "astrobaryon-bootstrap",
        program,
        "(50, 6) (50,) True True True\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_statistics_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-stats-tests.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-statistics-page", program, shown)
}

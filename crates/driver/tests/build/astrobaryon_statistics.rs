//! `AstroBaryon`'s circular statistics, Kuiper tests, resampling and confidence intervals,
//! `astrobaryon.stats` (roadmap 4.2.9.3), against the results `AstroPy` 8.0.3 recorded in
//! `tests/fixtures/statistics/`, and `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far the circular statistics may stray from `AstroPy`'s, relative to the value, or to 1 when
/// it is smaller: 0, every bit, on every platform, since Baryon's maths functions are correctly
/// rounded (roadmap 3.31.3).
const TOLERANCE: &str = "0";

/// Every statistic, test and interval gives `AstroPy`'s results in 435 recorded cases, to the
/// bit, to [`TOLERANCE`] for the circular statistics, or within the bound `statistics.byn` names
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
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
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

/// Resampling on every core, from 8,192 values on, gives each sample's statistic in its place: those
/// of `astrobaryon.stats` have the bits of the samples it gives without a function, and a
/// jackknife's sum is that of its own samples, which `stats.bootstrap` leaves out too.
#[test]
fn many_resamples_keep_their_statistics() -> io::Result<()> {
    let program = "\
from math import sin

from astrobaryon.stats import bootstrap, jackknife_resampling, jackknife_stats
from stats import bootstrap as interval


def steep(x: Array[f64, 1]) -> f64:
    total = 0.0
    for value in x:
        total = 0.75 * total + value * value
    return total


def gap(x: Array[f64, 1], y: Array[f64, 1]) -> f64:
    return steep(x) - steep(y)


def main() -> Raises[None, ValueError]:
    data = Array([sin(f64(k * k)) for k in range(300)])
    samples = bootstrap(data, 1000, seed=5)
    found = bootstrap(data, 1000, bootfunc=steep, seed=5)
    wrong = 0
    for i in range(1000):
        wrong += 0 if found[i] == steep(samples[i, :].copy()) else 1
    left = jackknife_resampling(data)
    middle = Array([steep(left[i, :].copy()) for i in range(300)]).mean()
    bias = jackknife_stats(data, steep)[1]
    print(wrong, bias == 299.0 * (middle - steep(data)))
    zeros = Array.zeros(300)
    one = interval((data.copy(),), steep, n_resamples=1000, rng=7)
    paired = interval((data.copy(), zeros.copy()), gap, n_resamples=1000, paired=True, rng=7)
    print((one.bootstrap_distribution == paired.bootstrap_distribution).all())
    print(one.confidence_interval.low == paired.confidence_interval.low)
    apart = interval((data.copy(), zeros.copy()), gap, n_resamples=1000, rng=7)
    print((apart.bootstrap_distribution == one.bootstrap_distribution).all())
";
    prints(
        "astrobaryon-many-resamples",
        program,
        "0 True\nTrue\nTrue\nTrue\n",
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

/// The intervals of many counts, which are shared among the cores and worked out once for each
/// different count (roadmap 4.2.9.18), are those of the counts one by one, to the bit: of few
/// counts and many, alike and spread wider than a table holds, negative ones and none too.
///
/// # Errors
///
/// Fails when the program cannot be built or run.
#[test]
fn intervals_of_many_counts_are_those_of_each() -> io::Result<()> {
    prints(
        "astrobaryon-statistics-intervals",
        "\
from astrobaryon.stats import binom_conf_interval, poisson_conf_interval


def wrong(many: Array[f64, 2], i: int, one: Array[f64, 1]) -> int:
    alike = 0
    for j in range(2):
        a = many[j, i]
        b = one[j]
        alike += int(a == b or (a != a and b != b))
    return 2 - alike


def main() -> Raises[None, ValueError]:
    found = 0
    checked = 0
    for size in [0, 1, 7, 127, 128, 700]:
        for spread in [3, 600, 4000000000000]:
            n = Array.zeros(size, int)
            k = Array.zeros(size, int)
            for i in range(size):
                n[i] = i * 48271 % 2147483647 * 104729 % spread
                k[i] = n[i] // (1 + i % 5)
            if size == 7:
                n[2] = -1
            for kind in [
                \"root-n\", \"root-n-0\", \"pearson\", \"sherpagehrels\", \"frequentist-confidence\",
                \"kraft-burrows-nousek\",
            ]:
                level: f64 | None = None
                if kind == \"kraft-burrows-nousek\":
                    level = 0.9
                    if spread > 3 or size == 7:
                        continue
                bounds = poisson_conf_interval(n, kind, confidence_level=level)
                for i in range(size):
                    one = poisson_conf_interval(n[i], kind, confidence_level=level)
                    found += wrong(bounds, i, one)
                checked += size
            if spread > 1000 or size == 7:
                continue
            n = n + 1
            for kind in [\"wilson\", \"wald\", \"jeffreys\", \"flat\"]:
                bounds = binom_conf_interval(k, n, 0.9, kind)
                for i in range(size):
                    found += wrong(bounds, i, binom_conf_interval(k[i], n[i], 0.9, kind))
                checked += size
    far = poisson_conf_interval(Array([-9223372036854775807, 3, 9223372036854775807]), \"pearson\")
    print(checked, found, far.shape)
",
        "23049 0 (2, 3)\n",
    )
}

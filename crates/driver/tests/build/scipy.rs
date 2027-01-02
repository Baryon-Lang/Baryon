//! What `SciPy`'s user guide uses, against `SciPy` 1.18.1. Each `tests/fixtures/scipy/<name>.byn`
//! is a Python program too: `record.py` ran it with `SciPy` and wrote `<name>.txt`, the output it
//! must have here.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The words of a printed line, with the brackets and commas of tuples and arrays dropped.
fn words(line: &str) -> Vec<&str> {
    line.split(|letter: char| letter.is_whitespace() || "[](),".contains(letter))
        .filter(|word| !word.is_empty())
        .collect()
}

/// Builds and runs `program` and compares its lines with `expected`: the same words, and each
/// number within `bound` of `SciPy`'s as a part of it.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
///
/// # Panics
///
/// When a line differs by more than that.
pub(super) fn matches_scipy(
    name: &str,
    program: &str,
    expected: &str,
    bound: f64,
) -> io::Result<()> {
    let directory = package(&format!("scipy-{name}"), &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed.lines().count(), expected.lines().count());
    for (got, want) in printed.lines().zip(expected.lines()) {
        let (mine, theirs) = (words(got), words(want));
        assert_eq!(mine.len(), theirs.len(), "{got}\nSciPy: {want}");
        for (word, wanted) in mine.iter().zip(theirs) {
            let close = match (word.parse::<f64>(), wanted.parse::<f64>()) {
                (Ok(one), Ok(other)) => (one - other).abs() <= bound * other.abs(),
                _ => false,
            };
            assert!(*word == wanted || close, "{got}\nSciPy: {want}");
        }
    }
    Ok(())
}

/// Every method of the twelve distributions of `stats`, called on the class and on fixed
/// parameters, with numbers and arrays, far out in the tails and with parameters out of range.
#[test]
fn distributions_match_scipy() -> io::Result<()> {
    matches_scipy(
        "distributions",
        include_str!("../fixtures/scipy/distributions.byn"),
        include_str!("../fixtures/scipy/distributions.txt"),
        1e-12,
    )
}

/// `ppf` and `isf` of the two discrete distributions end past 2**53, where whole numbers are more
/// than 1 apart, and give NaN for an infinite mean. `SciPy` gives NaN for the first line's first
/// two numbers and the second line's; Baryon finds them.
#[test]
fn discrete_inverses_end_for_huge_parameters() -> io::Result<()> {
    matches_scipy(
        "huge-discrete",
        r"
from math import inf

from stats import binom, poisson


def main():
    print(poisson.ppf(0.5, 1.0e17), poisson.isf(0.5, 1.0e17), poisson.ppf(0.999, 1.0e19))
    print(binom.ppf(0.5, 10 ** 18, 0.5), binom.isf(0.5, 10 ** 18, 0.5))
    print(poisson.ppf(0.5, inf), poisson.isf(0.5, inf), poisson.ppf(0.0, inf))
    print(poisson.ppf(1.0, inf), poisson.isf(0.999, 1.0e12), binom.ppf(0.25, 2 ** 60, 0.5))
",
        "1e+17 1e+17 1.0000000009772171e+19\n\
         5e+17 5e+17\n\
         nan nan -1.0\n\
         inf 999996909769.0 5.764607519413095e+17\n",
        1e-12,
    )
}

/// Tests of one, two and paired samples, correlations, lines, tables of counts and the shape of a
/// sample, with ties and equal values among them.
#[test]
fn tests_of_samples_match_scipy() -> io::Result<()> {
    matches_scipy(
        "samples",
        include_str!("../fixtures/scipy/tests_of_samples.byn"),
        include_str!("../fixtures/scipy/tests_of_samples.txt"),
        1e-12,
    )
}

/// `shapiro`, whose p-value is a fit of about six digits in any program: `SciPy` runs it in single
/// precision, `stats` in double.
#[test]
fn shapiro_matches_scipy() -> io::Result<()> {
    matches_scipy(
        "shapiro",
        include_str!("../fixtures/scipy/shapiro.byn"),
        include_str!("../fixtures/scipy/shapiro.txt"),
        1e-6,
    )
}

/// Tests of several samples, of ranks and of whole distributions, with small, large, tied and
/// equal samples. `SciPy`'s exact Kolmogorov-Smirnov p-values are right to 12 digits.
#[test]
fn tests_of_groups_match_scipy() -> io::Result<()> {
    matches_scipy(
        "groups",
        include_str!("../fixtures/scipy/tests_of_groups.byn"),
        include_str!("../fixtures/scipy/tests_of_groups.txt"),
        1e-11,
    )
}

/// The exact one-sided p-value of two samples of 600 and 800 values, against a count of the paths
/// in whole numbers. `SciPy` gives up on it and returns the limit's 0.32135 with a warning.
#[test]
fn a_one_sided_distance_of_large_samples_is_exact() -> io::Result<()> {
    matches_scipy(
        "exact-distance",
        "from stats import ks_2samp\n\n\ndef main():\n    \
         a = Array([(f64(i) + 0.5) / 600.0 for i in range(600)])\n    \
         b = Array([(f64(i) + 0.5) / 800.0 + 0.0389 for i in range(800)])\n    \
         r = ks_2samp(a, b, alternative=\"greater\", method=\"exact\")\n    \
         print(r.statistic, r.pvalue)\n",
        "0.04 0.3262427282028777\n",
        1e-12,
    )
}

/// Runs each program of a reference page, which prints what the page shows under it.
///
/// # Errors
///
/// When writing a package or starting `baryon` or a program fails.
pub(super) fn page_example_runs(name: &str, page: &str) -> io::Result<()> {
    let blocks = |fence: &str| -> Vec<String> {
        let shown = page.split(fence).skip(1);
        shown
            .map(|start| start.split("```").next().unwrap_or_default().to_owned())
            .collect()
    };
    let programs = blocks("```python\n");
    let outputs = blocks("```text\n");
    assert_eq!(
        programs.len(),
        outputs.len(),
        "a program without its output"
    );
    for (index, (program, output)) in programs.iter().zip(&outputs).enumerate() {
        matches_scipy(&format!("{name}-{index}"), program, output, 0.0)?;
    }
    Ok(())
}

/// Filters designed by `butter`, `cheby1`, `cheby2`, `ellip` and `iirfilter` for every kind of
/// band and form of result, the orders `iirdesign` and the rest choose, and the conversions.
#[test]
fn filter_design_matches_scipy() -> io::Result<()> {
    matches_scipy(
        "filter-design",
        include_str!("../fixtures/scipy/filter_design.byn"),
        include_str!("../fixtures/scipy/filter_design.txt"),
        3e-11,
    )
}

/// The windows of `signal.windows`, symmetric and periodic, of odd, even and tiny lengths.
#[test]
fn windows_match_scipy() -> io::Result<()> {
    matches_scipy(
        "windows",
        include_str!("../fixtures/scipy/windows.byn"),
        include_str!("../fixtures/scipy/windows.txt"),
        1e-11,
    )
}

/// Filters run along a noisy signal, with states and paddings, their responses, and filters
/// without feedback.
#[test]
fn filtering_matches_scipy() -> io::Result<()> {
    matches_scipy(
        "filtering",
        include_str!("../fixtures/scipy/filtering.byn"),
        include_str!("../fixtures/scipy/filtering.txt"),
        1e-11,
    )
}

/// The program of the filters page prints what the page shows.
#[test]
fn the_filters_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "filters-page",
        include_str!("../../../../docs/reference/signal-filters.md"),
    )
}

/// Averaged spectra, spectra by time and the way back, trends, and samples at uneven times.
#[test]
fn spectra_match_scipy() -> io::Result<()> {
    matches_scipy(
        "spectra",
        include_str!("../fixtures/scipy/spectra.byn"),
        include_str!("../fixtures/scipy/spectra.txt"),
        1e-11,
    )
}

/// Peaks chosen by each condition, their measures, and convolutions and correlations of signals
/// and images with every mode and boundary.
#[test]
fn peaks_and_convolutions_match_scipy() -> io::Result<()> {
    matches_scipy(
        "peaks",
        include_str!("../fixtures/scipy/peaks.byn"),
        include_str!("../fixtures/scipy/peaks.txt"),
        1e-11,
    )
}

/// Smoothing, other sampling rates, the analytic signal and the test waves.
#[test]
fn smoothing_matches_scipy() -> io::Result<()> {
    matches_scipy(
        "smoothing",
        include_str!("../fixtures/scipy/smoothing.byn"),
        include_str!("../fixtures/scipy/smoothing.txt"),
        1e-11,
    )
}

/// The program of the spectra page prints what the page shows.
#[test]
fn the_spectra_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "spectra-page",
        include_str!("../../../../docs/reference/signal-spectra.md"),
    )
}

/// Coefficients of a high degree, against the exact ones worked out in 80 digits. `SciPy` keeps
/// four of their decimals.
#[test]
fn savgol_coefficients_of_a_high_degree_are_exact() -> io::Result<()> {
    matches_scipy(
        "savgol-exact",
        "from signal import savgol_coeffs\n\n\ndef main():\n    \
         c = savgol_coeffs(51, 11)\n    \
         print(c[0] + 10.0, c[1] + 10.0, c[25] + 10.0)\n",
        "9.985512653112991 10.02474921759864 10.14491104996526\n",
        1e-12,
    )
}

/// `minimize` by BFGS, conjugate gradients and Newton-CG, with and without derivatives, and every
/// way a search can end. The counts are exact; the points are printed to 5 decimals.
#[test]
fn gradient_methods_match_scipy() -> io::Result<()> {
    matches_scipy(
        "gradients",
        include_str!("../fixtures/scipy/gradients.byn"),
        include_str!("../fixtures/scipy/gradients.txt"),
        1e-11,
    )
}

/// `curve_fit` with models written as `f(x, a, b)`, of one to six parameters, one of them a
/// `lambda`, with and without `p0` and `sigma`, and a fit that runs out of calls. `exp` and `sin`
/// differ from `NumPy`'s in the last bit, which the finite differences of the fit, of steps near
/// 1e-8, make 1e-7 of a covariance.
#[test]
fn models_of_separate_parameters_match_scipy() -> io::Result<()> {
    matches_scipy(
        "fitted-curves",
        include_str!("../fixtures/scipy/fitted_curves.byn"),
        include_str!("../fixtures/scipy/fitted_curves.txt"),
        1e-6,
    )
}

/// `stats.histogram` with a number of bins or their edges, `range=`, `density=` and `weights=`, and
/// `integrate.trapezoid` along each axis of a matrix. Weights over edges differ from `NumPy`'s in
/// the last digits, since it takes them from a running sum.
#[test]
fn histograms_and_matrix_integrals_match_numpy() -> io::Result<()> {
    matches_scipy(
        "histograms",
        include_str!("../fixtures/scipy/histograms.byn"),
        include_str!("../fixtures/scipy/histograms.txt"),
        1e-13,
    )
}

/// Systems of equations with and without a Jacobian, every way a search can end, and assignments of
/// real and equal costs.
#[test]
fn roots_and_assignments_match_scipy() -> io::Result<()> {
    matches_scipy(
        "roots",
        include_str!("../fixtures/scipy/roots.byn"),
        include_str!("../fixtures/scipy/roots.txt"),
        1e-11,
    )
}

/// The program of the page on gradients prints what the page shows.
#[test]
fn the_gradients_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "gradients-page",
        include_str!("../../../../docs/reference/optimize-methods.md"),
    )
}

/// Cosine and sine transforms of every type, scale and length, along either axis, and the lengths
/// and scales of Fourier transforms.
#[test]
fn cosine_transforms_match_scipy() -> io::Result<()> {
    matches_scipy(
        "cosines",
        include_str!("../fixtures/scipy/cosines.byn"),
        include_str!("../fixtures/scipy/cosines.txt"),
        1e-11,
    )
}

/// The program of the page on cosine transforms prints what the page shows.
#[test]
fn the_transforms_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "transforms-page",
        include_str!("../../../../docs/reference/fourier-transforms.md"),
    )
}

/// SLSQP with inequalities, equalities, bounds and none of them, with and without derivatives, and
/// `nnls`. The counts are exact; the points are printed to 5 decimals.
#[test]
fn constraints_match_scipy() -> io::Result<()> {
    matches_scipy(
        "constraints",
        include_str!("../fixtures/scipy/constraints.byn"),
        include_str!("../fixtures/scipy/constraints.txt"),
        1e-11,
    )
}

/// Linear programs from the guide, from Beale and drawn at random, with every limit's worth, and
/// programs in whole numbers. The points are printed to 8 decimals.
#[test]
fn linear_programs_match_scipy() -> io::Result<()> {
    matches_scipy(
        "programs",
        include_str!("../fixtures/scipy/programs.byn"),
        include_str!("../fixtures/scipy/programs.txt"),
        1e-10,
    )
}

/// The program of the page on linear programs prints what the page shows.
#[test]
fn the_programs_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "programs-page",
        include_str!("../../../../docs/reference/optimize-programs.md"),
    )
}

/// Differential evolution by every strategy, annealing, basin hopping by every method and grids.
/// With the same seeds the counts are exact; the points are printed to 3 decimals.
#[test]
fn searches_of_a_box_match_scipy() -> io::Result<()> {
    matches_scipy(
        "searches",
        include_str!("../fixtures/scipy/searches.byn"),
        include_str!("../fixtures/scipy/searches.txt"),
        1e-9,
    )
}

/// The program of the page on searches prints what the page shows.
#[test]
fn the_searches_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "searches-page",
        include_str!("../../../../docs/reference/optimize-global.md"),
    )
}

/// `bootstrap`, `permutation_test` and `monte_carlo_test` with every method, type and alternative,
/// and the same seeds; densities in one, two and three dimensions; and odds ratios.
#[test]
fn resampling_matches_scipy() -> io::Result<()> {
    matches_scipy(
        "resampling",
        include_str!("../fixtures/scipy/resampling.byn"),
        include_str!("../fixtures/scipy/resampling.txt"),
        1e-10,
    )
}

/// `permutation_test` of a list of one to four samples, with every type and alternative: the
/// statistic of each way in `SciPy`'s order, and that of each random one for a seed.
#[test]
fn permutations_of_many_samples_match_scipy() -> io::Result<()> {
    matches_scipy(
        "permutations",
        include_str!("../fixtures/scipy/permutations.byn"),
        include_str!("../fixtures/scipy/permutations.txt"),
        1e-9,
    )
}

/// A statistic that is an infinity in some samples has the limits `SciPy` 1.18.1 gives (issue
/// #3080): with both signs, though the sum of its values is NaN, and between two values that are
/// the same infinity.
#[test]
fn a_bootstrap_of_infinities_has_limits() -> io::Result<()> {
    let program = "\
from math import inf
from stats import bootstrap, median

def average(x: Array[f64, 1]) -> f64:
    return x.mean()

def middle(x: Array[f64, 1]) -> f64:
    return median(x)

def main() -> Raises[None, ValueError]:
    x = Array([-inf, 1.0, 2.0, 3.0, inf])
    for method in [\"percentile\", \"basic\"]:
        found = bootstrap(
            (x.copy(),), middle, n_resamples=200, method=method, confidence_level=0.6, rng=3
        )
        print(found.confidence_interval.low, found.confidence_interval.high)
    raised = Array([inf, -3.2, -3.1])
    found = bootstrap((raised,), average, n_resamples=200, method=\"percentile\", rng=3)
    print(found.confidence_interval.low, found.confidence_interval.high)
";
    prints(
        "bootstrap-infinities",
        program,
        "1.0 3.0\n1.0 3.0\n-3.2000000000000006 inf\n",
    )
}

/// The program of the page on resampling prints what the page shows.
#[test]
fn the_resampling_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "resampling-page",
        include_str!("../../../../docs/reference/statistical-resampling.md"),
    )
}

/// Triangles, outlines and cells of random points, of grids and of a cloud far from 0.
#[test]
fn triangles_match_scipy() -> io::Result<()> {
    matches_scipy(
        "triangles",
        include_str!("../fixtures/scipy/triangles.byn"),
        include_str!("../fixtures/scipy/triangles.txt"),
        1e-9,
    )
}

/// Every measure of `spatial.distance`, of two points, of two arrays and of pairs of rows.
#[test]
fn distances_match_scipy() -> io::Result<()> {
    matches_scipy(
        "distances",
        include_str!("../fixtures/scipy/distances.byn"),
        include_str!("../fixtures/scipy/distances.txt"),
        1e-12,
    )
}

/// The program of the page on triangles and distances prints what the page shows.
#[test]
fn the_triangles_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "triangles-page",
        include_str!("../../../../docs/reference/spatial-triangles.md"),
    )
}

/// Points nearly on one line, whole numbers, and doubled points, where rounding errors would leave
/// holes: the triangles cover the outline, turn left and hold each place once. Points that have no
/// triangles are errors.
#[test]
fn points_nearly_in_line_have_whole_triangulations() -> io::Result<()> {
    prints(
        "spatial-near",
        include_str!("../fixtures/scipy/near_lines.byn"),
        "\
line 1 0
whole 1 31
tenths 1 31
near 1 0
the points are all on one line, so they have no triangles
a triangulation needs at least 3 points
only points in the plane, rows of 2, can be triangulated
Points cannot contain NaN
the points are all on one line, so they have no ConvexHull
",
    )
}

/// `griddata` by its three methods on a grid and on places in rows, and the interpolators over
/// triangles, `rescale` and places on the outline among them.
#[test]
fn scattered_interpolation_matches_scipy() -> io::Result<()> {
    matches_scipy(
        "scattered",
        include_str!("../fixtures/scipy/scattered.byn"),
        include_str!("../fixtures/scipy/scattered.txt"),
        1e-10,
    )
}

/// The programs of the page on scattered points print what the page shows.
#[test]
fn the_scattered_page_s_examples_run() -> io::Result<()> {
    page_example_runs(
        "scattered-page",
        include_str!("../../../../docs/reference/scattered-interpolation.md"),
    )
}

/// `odeint` on a pendulum, stiff equations, bands and single numbers, with and without a Jacobian.
#[test]
fn odeint_matches_scipy() -> io::Result<()> {
    matches_scipy(
        "older-equations",
        include_str!("../fixtures/scipy/older_equations.byn"),
        include_str!("../fixtures/scipy/older_equations.txt"),
        1e-8,
    )
}

/// A solution that runs off to infinity stops there with `SciPy`'s warning, and the rows after are
/// not numbers. Times that turn round are an error.
#[test]
fn odeint_warns_when_it_stops() -> io::Result<()> {
    let program = "\
from integrate import odeint


def blow_up(y: f64, t: f64) -> f64:
    return y * y


def main() -> Raises[None, ValueError]:
    sol = odeint(blow_up, 1.0, Array([0.0, 0.5, 2.0, 3.0]))
    print(f\"{sol[1, 0]:.5f} {sol[2, 0] > 1.0e6} {sol[3, 0]}\")
    try:
        odeint(blow_up, 1.0, Array([0.0, 2.0, 1.0]))
    except ValueError as error:
        print(error.message)
";
    let directory = package("scipy-odeint-stops", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
2.00000 True nan
The values in t must be monotonically increasing or monotonically decreasing; repeated values are \
         allowed.
"
    );
    assert!(stderr(&ran).contains("ODEintWarning: Excess work done on this call"));
    Ok(())
}

/// The programs of the page on `odeint` print what the page shows.
#[test]
fn the_odeint_page_s_examples_run() -> io::Result<()> {
    page_example_runs(
        "odeint-page",
        include_str!("../../../../docs/reference/odeint.md"),
    )
}

/// `truncnorm.mean` and `var` on narrow intervals and far out in a tail, where the closed form has
/// no digits left, against mpmath; and the medians of `hypergeom` and `binom` where exactly half of
/// the probability lies at or below one number, issue #3218.
#[test]
fn narrow_truncnorm_and_tied_medians() -> io::Result<()> {
    matches_scipy(
        "narrow-truncnorm",
        NARROW,
        "20.00004998333329\n8.333331663841978e-10\n0.5000049999958333\n8.333333333219288e-12\n\
         0.0\n3.333333328888889e-09\n100000.00001\n9.999999994e-11\n0.22963717909132897\n\
         0.5197625392115339\n3.0\n3.0\n4.0\n41.0\n41.0\n42.0\n",
        1e-14,
    )
}

/// The program of [`narrow_truncnorm_and_tied_medians`]: seven of ten things are drawn, of which
/// five are marked.
const NARROW: &str = r"from math import inf
from stats import binom, hypergeom, truncnorm


def show(a: f64, b: f64):
    print(truncnorm.mean(a, b))
    print(truncnorm.var(a, b))


def main():
    show(20.0, 20.0001)
    show(0.5, 0.50001)
    show(-1e-4, 1e-4)
    show(1e5, inf)
    show(-1.0, 2.0)
    print(hypergeom.median(10, 5, 7))
    print(hypergeom.isf(0.5, 10, 5, 7))
    print(hypergeom.ppf(0.500001, 10, 5, 7))
    print(binom.median(83, 0.5))
    print(binom.isf(0.5, 83, 0.5))
    print(binom.ppf(0.500001, 83, 0.5))
";

/// `truncnorm` and `hypergeom`, the zeros of Bessel functions, and transforms of real arrays.
#[test]
fn more_functions_match_scipy() -> io::Result<()> {
    matches_scipy(
        "more-functions",
        include_str!("../fixtures/scipy/more_functions.byn"),
        include_str!("../fixtures/scipy/more_functions.txt"),
        1e-11,
    )
}

/// Functions of `special` given arrays, numbers and arrays mixed, matrices and complex arrays,
/// those with a real and a complex form among them.
#[test]
fn special_functions_take_arrays() -> io::Result<()> {
    matches_scipy(
        "special-arrays",
        include_str!("../fixtures/scipy/special_arrays.byn"),
        include_str!("../fixtures/scipy/special_arrays.txt"),
        1e-7,
    )
}

/// Step, impulse, driven and frequency responses of five systems, and matrix exponentials.
#[test]
fn linear_systems_match_scipy() -> io::Result<()> {
    matches_scipy(
        "linear-systems",
        include_str!("../fixtures/scipy/linear_systems.byn"),
        include_str!("../fixtures/scipy/linear_systems.txt"),
        1e-10,
    )
}

/// The program of the page on linear systems prints what the page shows.
#[test]
fn the_systems_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "systems-page",
        include_str!("../../../../docs/reference/linear-systems.md"),
    )
}

/// The program under `linalg.expm` in the reference prints what the page shows.
#[test]
fn the_exponential_in_the_reference_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/linear-algebra.md");
    let example = page
        .split("one gram of the first kind at the start:")
        .last();
    let example = example.and_then(|rest| rest.split("\n## ").next());
    page_example_runs(
        "exponential-reference",
        example.unwrap_or("```text\nthe page has no example"),
    )
}

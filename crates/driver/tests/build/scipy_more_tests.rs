//! The tests of `stats` that compare means pair by pair, whole distributions, counts and shares
//! (roadmap 3.23.11), against `SciPy` 1.18.1, and against finer numbers where `SciPy`'s own are
//! rounded early or differ from run to run.

use super::examples::prints;
use super::scipy::matches_scipy;
use std::io;

/// Every test but `dunnett`, whose p-values `SciPy` draws at random, as `SciPy` prints it.
#[test]
fn more_tests_match_scipy() -> io::Result<()> {
    matches_scipy(
        "more-tests",
        include_str!("../fixtures/scipy/more_tests.byn"),
        include_str!("../fixtures/scipy/more_tests.txt"),
        1e-11,
    )
}

/// `dunnett`, small p-values of `tukey_hsd` and `anderson` for a logistic distribution, against
/// the same integrals and equations solved with 18 digits by `mpmath`. `SciPy` gives the tiny
/// p-values of `tukey_hsd` to six to nine digits, and finds no logistic distribution for two
/// values.
#[test]
fn more_tests_keep_their_digits() -> io::Result<()> {
    matches_scipy(
        "more-tests-exact",
        r#"
from stats import anderson, dunnett, tukey_hsd


def main():
    control = Array([26.1, 28.3, 24.3, 26.2, 27.8])
    a = Array([24.5, 23.5, 26.4, 27.1, 29.9])
    b = Array([28.4, 34.2, 29.5])
    both = dunnett(a, b, control=control)
    print(both.statistic[0], both.pvalue[0], both.statistic[1], both.pvalue[1])
    above = dunnett(a, b, control=control, alternative="greater")
    print(above.pvalue[0], above.pvalue[1])
    below = dunnett(-a, -b, control=-control, alternative="less")
    print(below.pvalue[0], below.pvalue[1])
    print(dunnett(b + 20.0, control=control).pvalue[0])
    pairs = tukey_hsd(control, a, b + 20.0)
    print(pairs.pvalue[0, 1], pairs.pvalue[0, 2], pairs.pvalue[1, 2])
    print(anderson(Array([1.3, 2.9]), "logistic").statistic)
    print(anderson(Array([0.3, -1.2, 0.8, 1.9, -0.4]), "logistic").statistic)
"#,
        "-0.17743410439059958 0.978104472526693 2.4585990703999878 0.0611800443909477\n\
         0.744251927733303 0.0306676196843356\n\
         0.744251927733303 0.0306676196843356\n\
         5.42354403247246e-6\n\
         0.9828232543709383 1.535737506959759e-7 1.386299264362975e-7\n\
         0.31794211286210512\n\
         0.15396939086490566\n",
        1e-12,
    )
}

/// With two samples both tests of means are the t-test, and their ranges are its confidence
/// interval, for sizes that are far apart as well. The range and the p-value agree with each other:
/// at the level of the p-value one end of the range is 0.
#[test]
fn two_samples_give_the_t_test() -> io::Result<()> {
    matches_scipy(
        "two-samples",
        r#"
from stats import dunnett, tukey_hsd, ttest_ind


def same(one: f64, other: f64) -> bool:
    """Whether two numbers agree to 11 digits."""
    return abs(one - other) <= 1e-11 * abs(one)


def main():
    for n, m in [(200, 3), (3, 200), (2, 2), (40, 41)]:
        a = Array([((i * 7919) % 101) * 0.1 for i in range(n)])
        b = Array([((i * 7907) % 103) * 0.1 + 9.0 for i in range(m)])
        known = ttest_ind(a, b)
        pair = tukey_hsd(a, b)
        one = dunnett(a, control=b)
        print(same(known.pvalue, pair.pvalue[0, 1]), same(known.pvalue, one.pvalue[0]))
        low = known.confidence_interval(0.9).low
        print(same(low, pair.confidence_interval(0.9).low[0, 1]))
        print(same(low, one.confidence_interval(0.9).low[0]))
        welch = ttest_ind(a, b, equal_var=False).pvalue
        print(same(welch, tukey_hsd(a, b, equal_var=False).pvalue[1, 0]))
        less = ttest_ind(a, b, alternative="less")
        side = dunnett(a, control=b, alternative="less")
        print(same(less.pvalue, side.pvalue[0]))
        print(same(less.confidence_interval().high, side.confidence_interval().high[0]))
        print(side.confidence_interval().low[0])
    a = Array([1.0, 2.0, 4.0, 3.0])
    three = tukey_hsd(a, a + 1.5, a * 2.0)
    edge = three.confidence_interval(1.0 - three.pvalue[0, 1])
    print(abs(edge.high[0, 1]) < 1e-12, abs(edge.low[1, 0]) < 1e-12)
"#,
        &format!(
            "{}True True\n",
            "True True\nTrue\nTrue\nTrue\nTrue\nTrue\n-inf\n".repeat(4)
        ),
        0.0,
    )
}

/// What `anderson` gives besides the p-value, samples that hold a missing value or only one, and
/// the largest p-value of `boschloo_exact` for a table whose tests `SciPy` would take hours over.
#[test]
fn more_tests_at_their_edges() -> io::Result<()> {
    matches_scipy(
        "more-tests-edges",
        r#"
from math import nan
from stats import anderson, boschloo_exact, cramervonmises, cramervonmises_2samp, dunnett
from stats import tukey_hsd


def main():
    x = Array([0.3, -1.2, 0.8, 1.9, -0.4, 0.05, -2.2, 1.1, 0.6, 2.4, -0.9, 0.7])
    for dist in ["norm", "expon", "logistic", "gumbel_l"]:
        found = anderson(x + 3.0, dist)
        print(found.critical_values, found.significance_level)
    flat = Array([1.0, 1.0, 1.0])
    gap = Array([1.0, nan, 2.0])
    print(anderson(flat).pvalue, anderson(gap, "logistic").pvalue, anderson(gap, "gumbel_r").pvalue)
    print(cramervonmises(gap, "norm").pvalue, cramervonmises_2samp(x, gap).pvalue)
    print(cramervonmises(x[0:1], "norm").pvalue, cramervonmises(x + 50.0, "norm").pvalue)
    print(cramervonmises_2samp(flat, flat).pvalue, cramervonmises_2samp(x[0:2], x[0:1]).pvalue)
    print(tukey_hsd(flat, flat, flat + 1.0).pvalue[0, 2], tukey_hsd(x, gap).pvalue[0, 1])
    print(dunnett(flat + 1.0, control=flat).pvalue[0], dunnett(gap, control=x).pvalue[0])
    print(boschloo_exact(Array([[0, 0], [3, 4]])).pvalue)
    print(boschloo_exact(Array([[0, 3], [0, 4]])).pvalue)
    print(boschloo_exact(Array([[740, 1310], [690, 1420]])).pvalue)
"#,
        "[0.52 0.585 0.698 0.81 0.96] [15. 10. 5. 2.5 1.]\n\
         [0.872 1.011 1.258 1.515 1.866] [15. 10. 5. 2.5 1.]\n\
         [0.417 0.552 0.647 0.753 0.888 0.989] [25. 10. 5. 2.5 1. 0.5]\n\
         [0.448 0.602 0.716 0.829 0.981] [25. 10. 5. 2.5 1.]\n\
         nan nan nan\n\
         nan nan\n\
         nan 0.0\n\
         1.0 nan\n\
         0.0 nan\n\
         0.0 nan\n\
         1.0\n\
         nan\n\
         0.02123920341937016\n",
        1e-10,
    )
}

/// The reference's example of which means differ prints what the page says.
#[test]
fn the_reference_example_of_means_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/statistical-tests.md");
    let (_, section) = page.split_once("## Which means differ").unwrap();
    let (_, code) = section.split_once("```python\n").unwrap();
    let (code, rest) = code.split_once("```\n").unwrap();
    let (_, said) = rest.split_once("```text\n").unwrap();
    let (said, _) = said.split_once("```").unwrap();
    prints("means-that-differ", code, said)
}

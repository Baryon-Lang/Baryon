//! Eleven more distributions of the `stats` module (roadmap 3.23.10), against `SciPy` 1.18.1:
//! `tests/fixtures/scipy/more_distributions.byn` is a Python program too, and `record.py` wrote
//! what it prints there. What `SciPy` gives as minus infinity is held to values from `mpmath`.

use super::scipy::{matches_scipy, page_example_runs};
use std::io;

/// Every method, called on the class and on fixed parameters, with numbers and arrays, in the
/// tails, past the ends and with parameters out of range.
#[test]
fn more_distributions_match_scipy() -> io::Result<()> {
    matches_scipy(
        "more-distributions",
        include_str!("../fixtures/scipy/more_distributions.byn"),
        include_str!("../fixtures/scipy/more_distributions.txt"),
        1e-12,
    )
}

/// Logarithms where the probability is 0, small arguments, and ends near a pole, whose digits come
/// from `mpmath` at 40 digits, and densities at an infinity: `SciPy` gives minus infinity, NaN or
/// fewer digits for some of them.
#[test]
fn the_far_tails_keep_their_digits() -> io::Result<()> {
    matches_scipy(
        "distribution-tails",
        r"
from math import inf

from stats import cauchy, gumbel_r, halfnorm, laplace, logistic, maxwell, rayleigh


def main():
    print(maxwell.logsf(60.0), maxwell.logsf(2.5), halfnorm.logsf(60.0), halfnorm.logsf(1.0e-5))
    print(laplace.logcdf(-900.0), logistic.logcdf(-900.0), gumbel_r.logsf(900.0))
    print(halfnorm.ppf(1.0e-20), cauchy.isf(1.0e-20), cauchy.logpdf(1.0e200), rayleigh.logsf(60.0))
    print(maxwell.pdf(inf), gumbel_r.pdf(-inf), gumbel_r.logpdf(-inf))
",
        "-1796.1311691282928 -2.30197694675851 -1804.3204135000072 -7.978877439053608e-06\n\
         -900.6931471805599 -900.0 -900.0\n\
         1.2533141373155002e-20 3.183098861837907e+19 -922.1787670834677 -1800.0\n\
         0.0 0.0 -inf\n",
        1e-14,
    )
}

/// The program of the page about a gas and a flood prints what the page shows.
#[test]
fn the_distributions_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "distributions-page",
        include_str!("../../../../docs/reference/probability-distributions.md"),
    )
}

//! L-BFGS-B, whose history of steps is read along its rows, integrals of piecewise polynomials,
//! which leave out the start of a piece, and the exact tests of ranks, which look only between
//! their limits (roadmap 3.10.44), beside the results they gave before.

use super::examples::prints;
use std::io;

/// The same steps to the same digits with a history that wraps around, for no bounds, bounds that
/// hold no variable, and bounds that hold some; and integrals of a spline over many pieces and
/// within one, and NaN where a coefficient is infinite.
#[test]
fn minimizers_and_integrals_keep_their_digits() -> io::Result<()> {
    let program = "\
from interpolate import CubicSpline, PPoly
from math import inf, isnan
from optimize import minimize, rosen, rosen_der
from random import Philox


def mixed(values: Array[f64, 1]) -> f64:
    \"\"\"One number that changes when a digit of any of `values` does.\"\"\"
    total = 0.0
    for value in values:
        total = 0.999 * total + value
    return total


def main() -> Raises[None, ValueError]:
    for n in [2, 30, 300]:
        start = Array.fill(n, -1.0)
        free = minimize(rosen, start, method=\"L-BFGS-B\", jac=rosen_der)
        print(n, free.success, free.nit, repr(mixed(free.x)))
        wide = (Array.fill(n, -30.0), Array.fill(n, 30.0))
        loose = minimize(rosen, start, method=\"L-BFGS-B\", jac=rosen_der, bounds=wide)
        print(n, loose.success, loose.nit, repr(mixed(loose.x)))
        upper = Array.fill(n, 30.0)
        for i in range(0, n, 7):
            upper[i] = 0.5
        narrow = (Array.fill(n, -30.0), upper)
        tight = minimize(rosen, start, method=\"L-BFGS-B\", jac=rosen_der, bounds=narrow)
        print(n, tight.success, tight.nit, repr(mixed(tight.x)), tight.x[0])
    rng = Philox(3)
    x = Array.linspace(0.0, 10.0, 200)
    spline = CubicSpline(x, Array([rng.uniform() for _ in range(200)]))
    print(repr(spline.integrate(0.5, 9.5)), repr(spline.integrate(9.0, 9.01)))
    steps = Array.ones((2, 3))
    steps[0, 1] = inf
    pieces = PPoly(steps, Array([0.0, 1.0, 2.0, 3.0]))
    print(pieces.integrate(0.0, 1.0), isnan(pieces.integrate(0.0, 2.5)))
";
    let expected = "\
2 True 26 1.9989998069481283
2 True 19 1.9989997159661919
2 True 20 0.7495 0.5
30 True 163 29.56902906336508
30 True 47 29.569006711175213
30 True 42 5.317242882972532 -0.9879018917223769
300 True 1500 259.2929884621901
300 True 48 259.2929555702012
300 True 43 6.4726661583602185 -0.9878998241150687
4.71157175667493 0.0045446845780761705
nan True
";
    prints("minimizers-and-ranks", program, expected)
}

/// The exact chances of `ks_2samp` for samples of 1 to 7 values, each the longer, the shorter or as
/// long, to either side and to both; and `kendalltau` with many equal values.
#[test]
fn tests_of_ranks_keep_their_digits() -> io::Result<()> {
    let program = "\
from stats import kendalltau, ks_2samp


def main():
    for n1 in range(1, 8):
        total = 0.0
        for n2 in range(1, 8):
            first = Array([f64(i * 7 % 11) for i in range(n1)])
            second = Array([f64(i * 5 % 13) + 0.5 for i in range(n2)])
            for way in [\"two-sided\", \"less\", \"greater\"]:
                found = ks_2samp(first, second, alternative=way, method=\"exact\")
                total = 0.9 * total + found.pvalue
        print(n1, repr(total))
    x = Array([f64(i * 37 % 101 // 3) for i in range(100)])
    y = Array([f64(i * 53 % 103 // 2) for i in range(100)])
    order = kendalltau(x, y)
    print(repr(order.statistic), repr(order.pvalue))
";
    let expected = "\
1 4.554501212865787
2 6.351465962147206
3 6.429670550935444
4 7.012182544705357
5 6.379978816852699
6 6.842751910527852
7 6.448654674403082
0.0012302806709703084 0.9857330687439732
";
    prints("ranks-between-limits", program, expected)
}

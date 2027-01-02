//! Quasi-random points, `stats.qmc` (roadmap 3.23.12): the points of `SciPy` 1.18.1 from a seed, to
//! the last bit, and the examples of the reference.

use super::examples::prints;
use super::scipy::matches_scipy;
use std::io;

/// Points of every class, with and without mixing, in up to 1,024 dimensions, in parts, after a
/// skip and a restart, in a box and as whole numbers.
#[test]
fn points_are_scipys_to_the_last_bit() -> io::Result<()> {
    matches_scipy(
        "quasi-random-points",
        include_str!("../fixtures/scipy/quasi_random_points.byn"),
        include_str!("../fixtures/scipy/quasi_random_points.txt"),
        0.0,
    )
}

/// 20,000 points at once, which every core makes a part of, are those made one at a time, which one
/// core makes.
#[test]
fn points_do_not_depend_on_how_the_work_is_shared() -> io::Result<()> {
    prints(
        "quasi-random-shares",
        r"
from stats.qmc import Halton, Sobol


def main() -> Raises[None, ValueError]:
    sobol, halton = Sobol(3, rng=5).random(20000), Halton(3, rng=5).random(20000)
    one_sobol, one_halton = Sobol(3, rng=5), Halton(3, rng=5)
    unlike = 0
    for i in range(20000):
        from_sobol, from_halton = one_sobol.random(1), one_halton.random(1)
        for j in range(3):
            if from_sobol[0, j] != sobol[i, j] or from_halton[0, j] != halton[i, j]:
                unlike += 1
    print(unlike)
",
        "0\n",
    )
}

/// The four measures of `discrepancy`, for a few points as `SciPy` has them, and for 2,048 as the
/// same sums give in `NumPy`'s `longdouble`, where `SciPy`'s are right to eight digits.
#[test]
fn discrepancies_keep_their_digits() -> io::Result<()> {
    matches_scipy(
        "discrepancies",
        r#"
from stats.qmc import LatinHypercube, Sobol, discrepancy


def main() -> Raises[None, ValueError]:
    few = LatinHypercube(3, rng=7).random(5)
    many = Sobol(6, rng=1).random(2048)
    for method in ["CD", "WD", "MD", "L2-star"]:
        print(discrepancy(few, method=method))
    print(discrepancy(many), discrepancy(many, method="WD"))
"#,
        "0.043056594552464134\n\
         0.09563487260513881\n\
         0.10796184277382537\n\
         0.09191432001682513\n\
         1.84234851319475769e-05 7.92002410697411827e-05\n",
        1e-9,
    )
}

/// What `SciPy` raises `ValueError` for raises it here.
#[test]
fn wrong_arguments_raise() -> io::Result<()> {
    prints(
        "quasi-random-refusals",
        r#"
from stats.qmc import Halton, LatinHypercube, Sobol, discrepancy, scale


def tried(case: int) -> Raises[int, ValueError]:
    """Runs one call that must raise."""
    if case == 0:
        return Sobol(1025).d
    if case == 1:
        return Sobol(2, bits=63).d
    if case == 2:
        return Sobol(2, rng=-1).d
    if case == 3:
        return len(Sobol(2, bits=3).random(9))
    if case == 4:
        points = Sobol(2)
        points.fast_forward(3)
        return len(points.random_base2(2))
    if case == 5:
        return Halton(0).d
    if case == 6:
        return LatinHypercube(2, strength=3).d
    if case == 7:
        return len(LatinHypercube(2, strength=2).random(16))
    if case == 8:
        return len(LatinHypercube(5, strength=2).random(9))
    if case == 9:
        return len(scale(Array([[0.5, 1.5]]), 0.0, 1.0))
    if case == 10:
        return len(scale(Array([[0.5, 0.5]]), 1.0, 1.0))
    if case == 11:
        return len(Halton(2).integers(3, u_bounds=3))
    return int(discrepancy(Array([[0.5, 0.5]]), method="AD"))


def main():
    for case in range(13):
        try:
            print(case, tried(case))
        except ValueError as error:
            print(case, "raised")
"#,
        &(0..13).fold(String::new(), |said, case| {
            said + &format!("{case} raised\n")
        }),
    )
}

/// The examples of the reference print what the page says.
#[test]
fn the_reference_examples_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/quasi-random-points.md");
    for (place, part) in page.split("```python\n").skip(1).enumerate() {
        let (code, rest) = part.split_once("```\n").unwrap();
        let (_, said) = rest.split_once("```text\n").unwrap();
        let (said, _) = said.split_once("```").unwrap();
        prints(&format!("quasi-random-page-{place}"), code, said)?;
    }
    Ok(())
}

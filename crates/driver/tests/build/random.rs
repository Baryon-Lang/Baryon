//! `random.default_rng` (roadmap 1.14.31), built and run: every method draws what `NumPy` 2.5.5's
//! generator draws, in every shape, for five seeds, one of them past 2^64 and one longer than
//! the words `SeedSequence` mixes first, and its errors have `NumPy`'s messages.
//! [`fixtures/random`](../fixtures/random/README.md) says how the numbers were recorded. Then
//! `random.Random` (roadmap 1.7.124), against Python 3.13's.

use super::examples::prints;
use super::{BARYON, build_runtime, package, stderr};
use std::io;
use std::process::Command;

/// The program that draws through every method, one after another.
const DRAWS: &str = include_str!("../fixtures/random/draws.byn");

/// What `NumPy` prints for the same calls.
const PRINTED: &str = include_str!("../fixtures/random/draws.txt");

/// Every number is `NumPy`'s in a debug build, where a sum past an integer's range panics.
#[test]
fn random_draws_match_numpy() -> io::Result<()> {
    prints("random-draws", DRAWS, PRINTED)
}

/// Every number is `NumPy`'s in an optimized build, where such a sum wraps.
#[test]
fn random_draws_match_numpy_optimized() -> io::Result<()> {
    build_runtime();
    let directory = package("random-draws-optimized", &[("main.byn", DRAWS)])?;
    let ran = Command::new(BARYON)
        .args(["run", "--release"])
        .arg(directory.join("package"))
        .output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
    Ok(())
}

/// Numbers that vary together are those of `NumPy` 2.5.3's `method="cholesky"`, one draw and
/// several, to twelve digits after the point, since `NumPy` adds products in another order. The
/// generator stands where `NumPy`'s does after them, and matrices that fit no draw are refused.
#[test]
fn numbers_that_vary_together_match_numpy() -> io::Result<()> {
    let program = r#"
from random import default_rng


def show(values: Array[f64, 1]):
    print(" ".join([f"{value:.12f}" for value in values]))


def main() -> Raises[None, ValueError]:
    rng = default_rng(5)
    mean = Array([1.0, -2.0, 0.5])
    cov = Array([[4.0, 1.2, 0.3], [1.2, 2.0, -0.5], [0.3, -0.5, 1.0]])
    show(rng.multivariate_normal(mean, cov, method="cholesky"))
    three = rng.multivariate_normal(mean, cov, size=3, method="cholesky")
    two = rng.multivariate_normal(mean, cov, 2, method="cholesky")
    for i in range(3):
        show(three[i, :])
    for i in range(2):
        show(two[i, :])
    print(rng.random())
    for matrix in [cov - 3.0, cov[:2, :].copy(), cov[:2, :2].copy()]:
        try:
            show(rng.multivariate_normal(mean, matrix, method="cholesky"))
        except ValueError as problem:
            print(problem)
"#;
    let printed = "\
-0.603862850507 -4.177165891946 0.772596832323
1.840890476131 -0.292883439753 0.135645042431
-0.105294641072 -3.336597615195 1.433650572658
4.269566085917 -0.669815702260 -0.459344520382
-0.916530410872 -0.525934921437 -0.203410783242
-2.464269684879 -3.146464329625 -0.738829715439
0.676689351831066
Matrix is not positive definite
cov must be 2 dimensional and square
mean and cov must have same length
";
    prints("random-together", program, printed)
}

/// Each argument no distribution has is a `ValueError` with `NumPy`'s message.
#[test]
fn random_arguments_out_of_range_raise() -> io::Result<()> {
    let program = r"
from random import default_rng


def attempt(k: int) -> Raises[None, ValueError]:
    rng = default_rng(-1 if k == 0 else 1)
    if k == 1:
        print(rng.normal(0.0, -1.0, 3))
    elif k == 2:
        print(rng.exponential(-1.0))
    elif k == 3:
        print(rng.uniform(3.0, 1.0))
    elif k == 4:
        print(rng.uniform(-1.7e308, 1.7e308))
    elif k == 5:
        print(rng.poisson(-1.0))
    elif k == 6:
        print(rng.poisson(1.0e19))
    elif k == 7:
        print(rng.poisson(Array([1.0, -1.0])))
    elif k == 8:
        print(rng.integers(5, 5))
    elif k == 9:
        print(rng.integers(6, 5, 3, endpoint=True))
    elif k == 10:
        print(rng.choice(3, 5, replace=False))
    elif k == 11:
        print(rng.choice(3, p=Array([0.5, 0.2, 0.2])))
    elif k == 12:
        print(rng.choice(3, p=Array([1.5, -0.5, 0.0])))
    elif k == 13:
        print(rng.choice(3, 3, False, Array([0.5, 0.5, 0.0])))
    elif k == 14:
        print(rng.choice(0))


def main():
    for k in range(15):
        try:
            attempt(k)
        except ValueError as error:
            print(error.message)
";
    let printed = "expected non-negative integer
scale < 0
scale < 0
high - low < 0
high - low range exceeds valid bounds
lam < 0 or lam is NaN
lam value too large
lam < 0 or lam contains NaNs
low >= high
low > high
Cannot take a larger sample than population when replace is False
Probabilities do not sum to 1. See Notes section of docstring for more information.
Probabilities are not non-negative
Fewer non-zero entries in p than size
a must be a positive integer unless no samples are taken
";
    prints("random-errors", program, printed)
}

/// Without a seed, two generators draw different numbers, from 0 up to 1.
#[test]
fn random_without_a_seed_differs() -> io::Result<()> {
    let program = r"
from random import default_rng


def main():
    first = default_rng()
    second = default_rng()
    a = first.random(100)
    b = second.random(100)
    print((a == b).sum(), a.min() >= 0.0 and a.max() < 1.0)
";
    prints("random-unseeded", program, "0 True\n")
}

/// The reference page's first example prints what the page says.
#[test]
fn random_reference_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/random-numbers.md");
    let block = |fence: &str| {
        let after = page.split(fence).nth(1).unwrap_or_default();
        after.split("```").next().unwrap_or_default()
    };
    prints("random-example", block("```python\n"), block("```text\n"))
}

/// `random.Random` draws what Python's draws: single numbers, picks, samples, orders and each
/// distribution, for eight seeds, among them negative ones and ones past 32 bits.
#[test]
fn random_class_draws_pythons_numbers() -> io::Result<()> {
    prints(
        "random-python",
        include_str!("../fixtures/random/python.byn"),
        include_str!("../fixtures/random/python.txt"),
    )
}

/// Whole numbers from the widest ranges, with negative ends and steps, are Python's in a debug
/// build, where a sum past an integer's range panics, and in an optimized one, where it wraps.
#[test]
fn random_class_draws_from_the_widest_ranges() -> io::Result<()> {
    build_runtime();
    let program = include_str!("../fixtures/random/wide.byn");
    let directory = package("random-python-wide", &[("main.byn", program)])?;
    for mode in [&["run"][..], &["run", "--release"][..]] {
        let ran = Command::new(BARYON)
            .args(mode)
            .arg(directory.join("package"))
            .output()?;
        assert_eq!(stderr(&ran), "", "{mode:?}");
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            include_str!("../fixtures/random/wide.txt"),
            "{mode:?}"
        );
    }
    Ok(())
}

/// `Random()` takes another seed each time.
#[test]
fn random_class_without_a_seed_differs() -> io::Result<()> {
    let program = r"
from random import Random


def main():
    first = Random()
    second = Random()
    print([first.getrandbits(60) for _ in range(3)] == [second.getrandbits(60) for _ in range(3)])
";
    prints("random-python-unseeded", program, "False\n")
}

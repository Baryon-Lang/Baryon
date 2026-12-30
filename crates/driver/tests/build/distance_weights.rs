//! The weights `w=` of `spatial.distance` (roadmap 3.22.12), against `SciPy` 1.18.1, as `scipy.rs`
//! does it.

use super::examples::prints;
use super::scipy::matches_scipy;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Every measure that takes weights, by position and by name, of two points and of tables.
#[test]
fn weighted_distances_match_scipy() -> io::Result<()> {
    matches_scipy(
        "distance-weights",
        include_str!("../fixtures/scipy/distance_weights.byn"),
        include_str!("../fixtures/scipy/distance_weights.txt"),
        1e-11,
    )
}

/// Where the coordinates that count are all equal there is nothing to correlate: NaN, though their
/// mean rounds away from them. `SciPy` gives NaN for the first, and NaN, 0 or 1 for the others, by
/// the rounding of its mean.
#[test]
fn equal_values_have_no_correlation() -> io::Result<()> {
    prints(
        "distance-weights-equal",
        "\
from spatial.distance import cdist, correlation, pdist


def main():
    w = Array([1.5, 0.3, 0.0])
    a = Array([[0.1, 0.1, 0.7], [0.3, 0.2, 0.2], [0.7, 0.7, 0.1]])
    print(correlation(Array([0.1, 0.7]), Array([0.3, 0.2]), Array([1.5, 0.0])))
    print(correlation(a[0, :], a[1, :], w), correlation(a[1, :], a[2, :], w))
    print(cdist(a, a, \"correlation\", w=w)[0, :], pdist(a, \"correlation\", w=w))
    print(correlation(Array([0.1, 0.1, 0.1]), a[1, :], Array([1.5, 0.3, 2.2])))
",
        "nan\nnan nan\n[nan nan nan] [nan nan nan]\nnan\n",
    )
}

/// A weight below 0, weights of another length and a measure that takes none stop with the reason.
#[test]
fn wrong_weights_are_refused() -> io::Result<()> {
    let directory = package("distance-weights-refused", &[("main.byn", REFUSING)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, message) in [
        ("below", "Input weights should be all non-negative"),
        ("length", "`w` must have a weight for each coordinate"),
        ("table", "`w` must have a weight for each coordinate"),
        ("metric", "'seuclidean' takes no weights `w=`"),
    ] {
        let run = Command::new(&executable).arg(case).output()?;
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
    Ok(())
}

/// Makes one wrong call, by the program's argument.
const REFUSING: &str = r#"import sys
from spatial.distance import cdist, euclidean, pdist


def main():
    case = sys.argv[1].copy()
    a = Array([[1.0, 2.0], [3.0, 5.0]])
    if case == "below":
        print(euclidean(a[0, :], a[1, :], w=Array([1.0, -1.0])))
    if case == "length":
        print(euclidean(a[0, :], a[1, :], w=Array([1.0])))
    if case == "table":
        print(cdist(a, a, w=Array([1.0])))
    if case == "metric":
        print(pdist(a, "seuclidean", w=Array([1.0, 1.0])))
"#;

/// The tables of the measures that go through the points coordinate by coordinate hold the bits of
/// the measure of each pair, NaN among them, for more pairs than one core is given.
#[test]
fn weighted_tables_hold_the_measure_of_each_pair() -> io::Result<()> {
    let directory = package("distance-weighted-tables", &[("main.byn", TABLES)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert!(run.status.success(), "{}", stderr(&run));
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "euclidean 0\nsqeuclidean 0\ncityblock 0\nchebyshev 0\n"
    );
    Ok(())
}

/// Counts, for each measure, the entries of `cdist` and `pdist` that differ from the measure.
const TABLES: &str = r#"from math import nan
from spatial.distance import cdist, chebyshev, cityblock, euclidean, pdist, sqeuclidean


def wrong(
    points: Array[f64, 2], w: Array[f64, 1], name: str,
    measure: Callable[[Array[f64, 1], Array[f64, 1]], f64],
) -> int:
    table = cdist(points, points, name, w=w)
    pairs = pdist(points, name, w=w)
    count = 0
    place = 0
    for i in range(points.shape[0]):
        for j in range(points.shape[0]):
            one = measure(points[i, :], points[j, :])
            if table[i, j] != one and (table[i, j] == table[i, j] or one == one):
                count += 1
            if j > i:
                if pairs[place] != one and (pairs[place] == pairs[place] or one == one):
                    count += 1
                place += 1
    return count


def main():
    points = Array.zeros((90, 5))
    for i in range(90):
        for k in range(5):
            points[i, k] = 1.0 / (1 + (i * 7 + k * 3) % 13)
    points[4, 1] = nan
    points[7, 2] = nan
    w = Array([0.3, 1.7, 0.0, 2.0, 0.9])
    print("euclidean", wrong(points, w, "euclidean", lambda u, v: euclidean(u, v, w)))
    print("sqeuclidean", wrong(points, w, "sqeuclidean", lambda u, v: sqeuclidean(u, v, w)))
    print("cityblock", wrong(points, w, "cityblock", lambda u, v: cityblock(u, v, w)))
    print("chebyshev", wrong(points, w, "chebyshev", lambda u, v: chebyshev(u, v, w)))
"#;

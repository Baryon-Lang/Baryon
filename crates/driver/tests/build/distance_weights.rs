//! The weights `w=` of `spatial.distance` (roadmap 3.22.12), against `SciPy` 1.18.1, as `scipy.rs`
//! does it.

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

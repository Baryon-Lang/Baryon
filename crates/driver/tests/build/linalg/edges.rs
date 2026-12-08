//! Edge cases of `linalg` that the `linalg` oracle suite found (roadmap 1.9.752 to 1.9.754,
//! 1.9.756 to 1.9.758): an empty matrix in `svd`, a missing direction with no large coordinate in
//! `svd`'s completion, an infinite entry in `svd`, a zero matrix in `eig`, a row near the largest
//! number in `eig`'s balancing, and the checks of `lu_solve` with a `b` of no columns. Each line
//! is the one `NumPy` prints for the same input, from the Python in each test's comment.

use super::super::examples::prints;
use super::super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program `edge_cases_match_numpy` builds.
const PROGRAM: &str = r#"
from linalg import LinAlgError, eig, eigvals, svd, svdvals
from math import inf


def shape(a: Array[f64, 2]) -> str:
    return f"({a.shape[0]}, {a.shape[1]})"


def main() -> Raises[None, LinAlgError]:
    for rows, columns in [(0, 0), (0, 3), (3, 0)]:
        u, s, vh = svd(Array.zeros((rows, columns)))
        print(shape(u), len(s), shape(vh), u.sum() + vh.sum())
        print(len(svdvals(Array.zeros((rows, columns)))))
    steps = Array.zeros((5, 4))
    for i in range(4):
        steps[i, i] = 1.0
        steps[i + 1, i] = -1.0
    u, s, vh = svd(steps)
    last = u[:, 4].copy()
    print(f"{abs(last[0]):.12f} {abs(last[4]):.12f}")
    gram = u.T @ u
    worst = 0.0
    for i in range(5):
        for j in range(5):
            expected = 0.0
            if i == j:
                expected = 1.0
            worst = max(worst, abs(gram[i, j] - expected))
    print(worst < 1e-14)
    infinite = Array.zeros((2, 2))
    infinite[0, 0] = inf
    try:
        svdvals(infinite)
    except LinAlgError as error:
        print(error.message)
    for n in [2, 3]:
        w, v = eig(Array.zeros((n, n)))
        print(w)
        print(v)
    near = Array.ones((2, 2))
    near[0, 1] = 1.7e308
    w = eigvals(near)
    high = max(w[0].real, w[1].real)
    print(f"{high:.12g} {min(w[0].real, w[1].real):.12g}")
"#;

/// What [`PROGRAM`] prints. `NumPy` prints the same lines, apart from the orthonormality
/// check `True` and the error, which it raises for a NaN but not an infinity, and the order of
/// the last two eigenvalues, printed largest first since `eig`'s order is its own, from
///
/// ```python
/// for shape in [(0, 0), (0, 3), (3, 0)]:
///     u, s, vh = numpy.linalg.svd(numpy.zeros(shape))
/// steps = numpy.zeros((5, 4)); steps[range(4), range(4)] = 1; steps[range(1, 5), range(4)] = -1
/// numpy.linalg.svd(steps)[0][:, 4]
/// numpy.linalg.svd(numpy.array([[numpy.inf, 0], [0, 0]]))
/// numpy.linalg.eig(numpy.zeros((n, n)))
/// numpy.linalg.eigvals(numpy.array([[1.0, 1.7e308], [1.0, 1.0]]))
/// ```
const OUTPUT: &str = "\
(0, 0) 0 (0, 0) 0.0
0
(0, 0) 0 (3, 3) 3.0
0
(3, 3) 0 (0, 0) 3.0
0
0.447213595500 0.447213595500
True
SVD did not converge
[0.+0.j 0.+0.j]
[[1.+0.j 0.+0.j]
 [0.+0.j 1.+0.j]]
[0.+0.j 0.+0.j 0.+0.j]
[[1.+0.j 0.+0.j 0.+0.j]
 [0.+0.j 1.+0.j 0.+0.j]
 [0.+0.j 0.+0.j 1.+0.j]]
1.30384048104e+154 -1.30384048104e+154
";

/// The edge cases print what `NumPy` prints, as [`OUTPUT`] lists.
#[test]
fn edge_cases_match_numpy() {
    prints("linalg-edges", PROGRAM.trim_start(), OUTPUT).unwrap();
}

/// `lu_solve` with a `b` of no columns still checks `lu` and `piv`, as `SciPy` does.
#[test]
fn lu_solve_checks_a_b_of_no_columns() {
    let program = "\
from linalg import lu_solve


def main():
    print(lu_solve(Array.zeros((2, 3)), Array([0, 1]), Array.zeros((2, 0))))
";
    let directory = package("linalg-lu-solve-empty", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "panic: assertion failed: lu.shape[1] == n, \"lu_solve needs a square lu\"\n  \
         --> <std>/linalg_factor.byn:197:5\n"
    );
}

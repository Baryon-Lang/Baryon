//! Edge cases of `linalg` that the `linalg` oracle suite found (roadmap 1.9.752 to 1.9.754,
//! 1.9.756 to 1.9.758) and later finds: an empty matrix in `svd`, a missing direction with no
//! large coordinate in `svd`'s completion, an infinite entry in `svd`, a zero matrix in `eig`, a
//! row near the largest number in `eig`'s balancing, and the checks of `lu_solve` with a `b` of no
//! columns. Each line is the one `NumPy` prints for the same input, from the Python in each
//! test's comment.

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

/// Two columns whose lengths differ by more than the square root of the number range keep the
/// short one's length and its unit vector, whose squares are subnormal or 0, in `f64` and
/// `f32`; and two such short columns come out orthonormal (roadmap 1.9.2043, issue #1944).
#[test]
fn a_singular_value_whose_square_underflows() {
    let program = "\
from linalg import LinAlgError, svd


def gap(u: Array[f64, 2]) -> f64:
    \"\"\"How far `u` is from orthonormal columns.\"\"\"
    gram = u.T @ u
    worst = 0.0
    for i in range(gram.shape[0]):
        for j in range(gram.shape[1]):
            worst = max(worst, abs(gram[i, j] - (1.0 if i == j else 0.0)))
    return worst


def main() -> Raises[None, LinAlgError]:
    u, s, vh = svd(Array([[1.0, 0.0], [0.0, 3e-162]]))
    print(s, u[1, 1])
    narrow: Array[f32, 2] = Array([[1.0, 0.0], [0.0, 5e-23]])
    v, t, wh = svd(narrow)
    print(t, v[1, 1])
    x, y, zh = svd(Array([[1.0, 0.0, 0.0], [0.0, 2e-170, 1e-170], [0.0, 1e-170, 1e-170]]))
    print(gap(x) < 1e-14, gap(zh) < 1e-14, y[0], y[1] >= y[2])
";
    prints(
        "linalg-svd-short-column",
        program,
        "[1.e+000 3.e-162] 1.0\n[1.e+00 5.e-23] 1.0\nTrue True 1.0 True\n",
    )
    .unwrap();
}

/// Two matrices of ordinary full rank whose sweeps never ended: with this many rows a pair of
/// orthogonal columns stayed just above ε under rotations too small to change it, and `svd`
/// raised "SVD did not converge" (roadmap 1.9.2065, issue #1988). The columns are the powers of
/// x at even steps from −1 to 1; the singular values are `NumPy`'s to 1e-14.
#[test]
fn an_svd_of_many_rows_converges() {
    let program = "\
from linalg import LinAlgError, svd


def powers(rows: int, columns: int) -> Array[f64, 2]:
    a = Array.zeros((rows, columns))
    for i in range(rows):
        power = 1.0
        for j in range(columns):
            a[i, j] = power
            power *= -1.0 + 2.0 * i / (rows - 1.0)
    return a


def main() -> Raises[None, LinAlgError]:
    a = powers(82, 4)
    u, s, vh = svd(a, False)
    known = Array([9.614042347424657, 6.258159818179496, 2.6051198904684676, 1.1999087694008053])
    print(abs(s - known).max() < 1e-14 * known[0])
    print(abs((u * s) @ vh - a).max() < 1e-14 * known[0])
    gram = u.T @ u
    for i in range(4):
        gram[i, i] -= 1.0
    print(abs(gram).max() < 1e-14)
    _, t, _ = svd(powers(163, 7), False)
    print(len(t), t[6] > 0.1)
";
    prints(
        "linalg-svd-many-rows",
        program,
        "True\nTrue\nTrue\n7 True\n",
    )
    .unwrap();
}

/// Complex `eigh` ignores the numbers above the diagonal and the diagonal's imaginary parts, as
/// `NumPy` does, also when it picks the power of two it scales by: a `1e308` there gave
/// eigenvalues of zero for a lower triangle near `1e-100` (roadmap 1.9.1378, issue #2004).
/// `numpy.linalg.eigh(a)[0]` prints the same line for each matrix.
#[test]
fn hermitian_eigh_scales_by_the_entries_it_reads() {
    prints(
        "linalg-hermitian-scale",
        "\
import linalg


def main() -> Raises[None, linalg.LinAlgError]:
    above = Array([[1e-100 + 0.0j, 1e308 + 0.0j], [1e-100 + 0.0j, 2e-100 + 0.0j]])
    diagonal = Array([[1e-100 + 1e308j, 0.0j], [1e-100 + 0.0j, 2e-100 + 0.0j]])
    print(linalg.eigh(above)[0])
    print(linalg.eigh(diagonal)[0])
",
        "[3.81966011e-101 2.61803399e-100]\n[3.81966011e-101 2.61803399e-100]\n",
    )
    .unwrap();
}

//! `linalg.lstsq`, `pinv` and `matrix_rank` (roadmap 3.10.21) against `NumPy`, and the example of the
//! reference page.

use super::super::examples::prints;
use super::super::scipy::matches_scipy;
use std::io;

/// Matrices with more rows than columns, fewer and as many, with columns that follow from the others,
/// of rank 1 and of nothing but zeros: `x`, the residuals, the rank, the singular values and the
/// inverse, also with a limit that drops some singular values.
#[test]
fn least_squares_match_numpy() -> io::Result<()> {
    matches_scipy(
        "least-squares-of-matrices",
        include_str!("../../fixtures/scipy/least_squares_of_matrices.byn"),
        include_str!("../../fixtures/scipy/least_squares_of_matrices.txt"),
        1e-9,
    )
}

/// Every way through `lstsq` gives the shortest solution, `pinv(a) @ b`: by rotations up to 20 rows
/// or columns and by divide and conquer past them; straight on, after a triangle, and after the
/// triangles of blocks of rows; with more rows than columns and fewer. Of a full rank, of rank 3,
/// of one number, with an empty column and an empty row, of nothing but zeros, and near both ends of
/// the type's range; an infinity raises (roadmap 3.10.24).
#[test]
fn every_shape_gives_the_shortest_solution() -> io::Result<()> {
    let program = r"
from linalg import LinAlgError, lstsq, pinv, svdvals
from math import inf
from random import default_rng


def main() -> Raises[None, LinAlgError | ValueError]:
    rng = default_rng(7)
    shapes = [(1, 1), (3, 5), (20, 20), (21, 21), (30, 25), (25, 30), (90, 40), (40, 90), (600, 5)]
    shapes += [(511, 30), (512, 30), (1700, 30), (30, 700), (160, 150)]
    for m, n in shapes:
        for kind in range(8):
            a = rng.standard_normal((m, n))
            size = 1.0
            if kind == 1:
                a = rng.standard_normal((m, 3)) @ rng.standard_normal((3, n))
            elif kind == 2:
                a = Array.ones((m, n))
            elif kind == 3:
                a[:, n // 2] = 0.0
            elif kind == 4:
                a[m // 2, :] = 0.0
            elif kind == 5:
                a = Array.zeros((m, n))
            elif kind == 6:
                size = 1e200
            elif kind == 7:
                size = 1e-200
            b = rng.standard_normal((m, 2))
            best = pinv(a) @ b
            # The factor comes back out of `x` before it is compared.
            x, residuals, rank, s = lstsq(a * size, b)
            apart = abs(x * size - best).max()
            values = svdvals(a)
            fine = apart <= 1e-10 * (1.0 + abs(best).max())
            fine = fine and abs(s / size - values).max() <= 1e-13 * (1.0 + values[0]) * max(m, n)
            wanted = min(m, n)
            if kind == 1:
                wanted = min(wanted, 3)
            elif kind == 2:
                wanted = 1
            elif kind == 3:
                wanted = min(m, n - 1)
            elif kind == 4:
                wanted = min(m - 1, n)
            elif kind == 5:
                wanted = 0
            fine = fine and rank == wanted
            fine = fine and len(residuals) == (2 if rank == n and m > n else 0)
            if not fine:
                print(m, n, kind, rank, wanted, apart)
    a = rng.standard_normal((600, 30))
    a[599, 3] = inf
    try:
        lstsq(a, a[:, 0].copy())
    except LinAlgError as error:
        print(error.message)
";
    prints("least_squares_shapes", program, "SVD did not converge\n")
}

/// The program under `linalg.lstsq` in the reference prints what the page shows.
#[test]
fn the_page_s_fit_runs() -> io::Result<()> {
    let page = include_str!("../../../../../docs/reference/linear-algebra.md");
    let section = page.split("## `linalg.lstsq`").nth(1).unwrap_or_default();
    let mut blocks = section.split("```");
    let program = blocks
        .nth(3)
        .and_then(|block| block.strip_prefix("python\n"));
    let expected = blocks.nth(1).and_then(|block| block.strip_prefix("text\n"));
    prints(
        "least_squares_reference",
        program.unwrap_or_default(),
        expected.unwrap_or("the page has no output"),
    )
}

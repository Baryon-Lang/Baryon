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

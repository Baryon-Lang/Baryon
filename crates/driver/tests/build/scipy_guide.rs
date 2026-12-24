//! The page that sets `SciPy`'s user guide beside Baryon, `docs/guide/scipy-guide.md` (roadmap
//! 0.8.34): the programs `tests/fixtures/scipy/guide_<chapter>.byn` hold every line of the page's
//! middle column, and print the numbers that `SciPy` 1.18.1 prints for the same programs, which
//! `record.py` wrote beside them.

use super::scipy::matches_scipy;
use std::io;

/// The page itself.
const PAGE: &str = include_str!("../../../../docs/guide/scipy-guide.md");

/// Runs the program of the chapter that the page gives under `heading` and compares its numbers
/// with `SciPy`'s; then looks for each piece of code in the middle column of that chapter's table
/// in the program's text.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the page has no such chapter, a number differs, or a piece of code is not in the program.
fn holds(heading: &str, program: &str, expected: &str) -> io::Result<()> {
    matches_scipy(
        &format!("guide-{}", heading.replace(' ', "-")),
        program,
        expected,
        1e-9,
    )?;
    let (_, rest) = PAGE
        .split_once(&format!("\n## {heading}\n"))
        .unwrap_or_default();
    let chapter = rest.split("\n## ").next().unwrap_or(rest);
    let pieces: Vec<&str> = chapter
        .lines()
        .filter(|line| line.starts_with("| "))
        .filter_map(|line| line.split('|').nth(2))
        // Code stands between backquotes: every second piece of the cell.
        .flat_map(|cell| cell.split('`').skip(1).step_by(2))
        .collect();
    assert!(!pieces.is_empty(), "no code under {heading}");
    let missing: Vec<&&str> = pieces
        .iter()
        .filter(|code| !program.contains(**code))
        .collect();
    assert!(missing.is_empty(), "not in the program: {missing:?}");
    Ok(())
}

/// The chapter "Integration".
#[test]
fn integration_runs_as_written() -> io::Result<()> {
    holds(
        "Integration",
        include_str!("../fixtures/scipy/guide_integrate.byn"),
        include_str!("../fixtures/scipy/guide_integrate.txt"),
    )
}

/// The chapter "Special functions".
#[test]
fn special_functions_run_as_written() -> io::Result<()> {
    holds(
        "Special functions",
        include_str!("../fixtures/scipy/guide_special.byn"),
        include_str!("../fixtures/scipy/guide_special.txt"),
    )
}

/// The chapter "Fourier transforms".
#[test]
fn fourier_transforms_run_as_written() -> io::Result<()> {
    holds(
        "Fourier transforms",
        include_str!("../fixtures/scipy/guide_fft.byn"),
        include_str!("../fixtures/scipy/guide_fft.txt"),
    )
}

/// The chapter "Linear algebra".
#[test]
fn linear_algebra_runs_as_written() -> io::Result<()> {
    holds(
        "Linear algebra",
        include_str!("../fixtures/scipy/guide_linalg.byn"),
        include_str!("../fixtures/scipy/guide_linalg.txt"),
    )
}

/// The chapter "Spatial data".
#[test]
fn spatial_data_runs_as_written() -> io::Result<()> {
    holds(
        "Spatial data",
        include_str!("../fixtures/scipy/guide_spatial.byn"),
        include_str!("../fixtures/scipy/guide_spatial.txt"),
    )
}

/// The chapter "Optimization".
#[test]
fn optimization_runs_as_written() -> io::Result<()> {
    holds(
        "Optimization",
        include_str!("../fixtures/scipy/guide_optimize.byn"),
        include_str!("../fixtures/scipy/guide_optimize.txt"),
    )
}

/// The chapter "Interpolation".
#[test]
fn interpolation_runs_as_written() -> io::Result<()> {
    holds(
        "Interpolation",
        include_str!("../fixtures/scipy/guide_interpolate.byn"),
        include_str!("../fixtures/scipy/guide_interpolate.txt"),
    )
}

/// The chapter "Signal processing".
#[test]
fn signal_processing_runs_as_written() -> io::Result<()> {
    holds(
        "Signal processing",
        include_str!("../fixtures/scipy/guide_signal.byn"),
        include_str!("../fixtures/scipy/guide_signal.txt"),
    )
}

/// The chapter "Image processing".
#[test]
fn image_processing_runs_as_written() -> io::Result<()> {
    holds(
        "Image processing",
        include_str!("../fixtures/scipy/guide_ndimage.byn"),
        include_str!("../fixtures/scipy/guide_ndimage.txt"),
    )
}

/// The chapter "Statistics".
#[test]
fn statistics_runs_as_written() -> io::Result<()> {
    holds(
        "Statistics",
        include_str!("../fixtures/scipy/guide_stats.byn"),
        include_str!("../fixtures/scipy/guide_stats.txt"),
    )
}

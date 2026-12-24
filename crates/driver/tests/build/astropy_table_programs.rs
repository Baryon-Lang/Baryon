//! The three programs of `docs/reference/astropy-table-programs.md`, written as `AstroPy`'s users
//! write them (roadmap 4.2.6.19): each Baryon version builds, runs without a warning and prints the
//! text the page gives, which `AstroPy` 8.0.3 printed.
//! `tests/fixtures/astropy_table_programs/run_astropy.py` runs the page's `AstroPy` programs again
//! and compares.

use super::time_columns::run;
use std::io;

/// The page.
const PAGE: &str = include_str!("../../../../docs/reference/astropy-table-programs.md");

/// The text between `start` and the line that ends a block, in `section`.
fn block<'a>(section: &'a str, start: &str) -> &'a str {
    let after = section.split(start).nth(1).unwrap_or_default();
    after.split("```\n").next().unwrap_or_default()
}

/// Builds and runs the Baryon program under the heading `title` beside `files`, and compares what
/// it prints.
fn runs(title: &str, name: &str, files: &[&str]) -> io::Result<()> {
    let section = PAGE.split(&format!("\n## {title}\n")).nth(1);
    let section = section.unwrap_or_default();
    let program = block(section, "With Baryon:\n\n```python\n");
    let (printed, _) = run(name, program, files, &[])?;
    assert_eq!(printed, block(section, "Both print:\n\n```text\n"));
    Ok(())
}

/// A catalog cleaned, matched to another and grouped.
#[test]
fn the_matched_catalog_prints_what_astropy_does() -> io::Result<()> {
    let files = [
        "astropy_table_programs/vizier.vot",
        "astropy_table_programs/gaia.fits",
    ];
    runs(
        "A catalog cleaned and matched",
        "astropy-table-match",
        &files,
    )
}

/// The exposures of three nights, grouped by night and by target.
#[test]
fn the_observing_log_prints_what_astropy_does() -> io::Result<()> {
    let files = ["astropy_table_programs/log.csv"];
    runs(
        "An observing log grouped by night",
        "astropy-table-log",
        &files,
    )
}

/// One table written to three formats and read back.
#[test]
fn the_three_formats_print_what_astropy_does() -> io::Result<()> {
    runs(
        "A table kept in three formats",
        "astropy-table-formats",
        &[],
    )
}

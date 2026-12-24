//! The page that sets `NumPy`'s and pandas's beginner guides beside Baryon,
//! `docs/guide/beginner-guides.md` (roadmap 0.8.26): the programs in
//! `tests/fixtures/beginner_guides/` hold every line of the page's middle column, and print what
//! `NumPy` 2.5.5 prints for the same lines, the random numbers aside, and the values pandas 3.1.2
//! does. `docs/guide/pandas-tutorials.md` does the same for pandas's ten "Getting started
//! tutorials" (roadmap 3.13.39).

use super::{baryon_build, package, program_command, stderr};
use std::io;

/// The page itself.
const PAGE: &str = include_str!("../../../../docs/guide/beginner-guides.md");

/// The page for pandas's tutorials.
const TUTORIALS: &str = include_str!("../../../../docs/guide/pandas-tutorials.md");

/// The heading that parts the two guides.
const PANDAS: &str = "## 10 minutes to pandas";

/// Builds `program`, runs it in its package's directory, where it writes its files, and compares
/// what it prints with `expected`; then looks for each piece of code in the middle column of the
/// tables of `page` in the program's text.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn holds(name: &str, page: &str, program: &str, expected: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, built) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&built).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    let missing: Vec<&str> = page
        .lines()
        .filter(|line| line.starts_with("| "))
        .filter_map(|line| line.split('|').nth(2))
        // Code stands between backquotes: every second piece of the cell.
        .flat_map(|cell| cell.split('`').skip(1).step_by(2))
        .filter(|code| !program.contains(code))
        .collect();
    assert!(missing.is_empty(), "not in the program: {missing:?}");
    Ok(())
}

/// The lines beside `NumPy`'s "the absolute basics for beginners".
#[test]
fn the_numpy_tables_run_as_written() -> io::Result<()> {
    let (page, _) = PAGE.split_once(PANDAS).unwrap();
    let program = include_str!("../fixtures/beginner_guides/numpy.byn");
    let expected = include_str!("../fixtures/beginner_guides/numpy.txt");
    holds("beginner-guides-numpy", page, program, expected)
}

/// The lines beside "10 minutes to pandas".
#[test]
fn the_pandas_tables_run_as_written() -> io::Result<()> {
    let (_, page) = PAGE.split_once(PANDAS).unwrap();
    let program = include_str!("../fixtures/beginner_guides/pandas.byn");
    let expected = include_str!("../fixtures/beginner_guides/pandas.txt");
    holds("beginner-guides-pandas", page, program, expected)
}

/// The lines beside pandas's "Getting started tutorials".
#[test]
fn the_tutorials_tables_run_as_written() -> io::Result<()> {
    let program = include_str!("../fixtures/beginner_guides/tutorials.byn");
    let expected = include_str!("../fixtures/beginner_guides/tutorials.txt");
    holds("beginner-guides-tutorials", TUTORIALS, program, expected)
}

//! The page that sets `NumPy`'s quickstart beside Baryon, `docs/guide/numpy-quickstart.md`
//! (roadmap 0.8.29): the program in `tests/fixtures/numpy_quickstart/` holds every line of the
//! page's middle column, and prints what `NumPy` 2.5.5 prints for the same lines. One number
//! differs in its last digit: `27 ** (1 / 3.0)` is 3.0 here and in Python, and 2.9999999999999996
//! for a `NumPy` integer.

use super::{baryon_build, package, program_command, stderr};
use std::io;

/// The page.
const PAGE: &str = include_str!("../../../../docs/guide/numpy-quickstart.md");

/// The program that holds its lines.
const PROGRAM: &str = include_str!("../fixtures/numpy_quickstart/main.byn");

/// What the program prints.
const OUTPUT: &str = include_str!("../fixtures/numpy_quickstart/output.txt");

/// The program runs, in its package's directory, where it draws its two plots.
#[test]
fn the_program_prints_what_numpy_prints() -> io::Result<()> {
    let directory = package("numpy-quickstart", &[("main.byn", PROGRAM)])?;
    let (output, built) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&built).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), OUTPUT);
    Ok(())
}

/// Each piece of code in the middle column of the page's tables stands in the program.
#[test]
fn the_tables_show_lines_of_the_program() {
    let missing: Vec<&str> = PAGE
        .lines()
        .filter(|line| line.starts_with("| "))
        .filter_map(|line| line.split('|').nth(2))
        // Code stands between backquotes: every second piece of the cell.
        .flat_map(|cell| cell.split('`').skip(1).step_by(2))
        .filter(|code| !PROGRAM.contains(code))
        .collect();
    assert!(missing.is_empty(), "not in the program: {missing:?}");
}

//! `fits.FITSDiff`, `fits.HDUDiff`, `fits.HeaderDiff` and `fits.printdiff` (roadmap 4.2.19.9),
//! against the reports `AstroPy` 8.0.3 gave of the same files, recorded in
//! `tests/fixtures/fits_diff/` by its `record.py`. The programs run under Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// Two files whose headers, images, tables of every type of column and text tables differ give
/// `AstroPy`'s reports letter for letter, with each option.
#[test]
fn reports_are_astropy_s() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_diff/compare.byn");
    let files = [
        "fits_diff/first.fits",
        "fits_diff/second.fits",
        "fits_diff/third.fits",
    ];
    let (shown, _) = run("fits-diff-compare", program, &files, &[])?;
    assert_eq!(shown, include_str!("../fixtures/fits_diff/reports.txt"));
    Ok(())
}

/// Headers, HDUs and lists of them a program makes are compared too; what differs can be read from
/// each class's attributes, and a report can be written to a file.
#[test]
fn what_a_program_makes_is_compared() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_diff/made.byn");
    let (shown, _) = run("fits-diff-made", program, &[], &[])?;
    assert_eq!(shown, include_str!("../fixtures/fits_diff/made.txt"));
    Ok(())
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/fits-compare.md");
    let block = |fence: &str| {
        let text = page.split(fence).nth(1).unwrap_or_default();
        &text[..text.find("```").unwrap_or_default()]
    };
    let (shown, _) = run("fits-diff-page", block("```python\n"), &[], &[])?;
    assert_eq!(shown, block("```text\n"));
    Ok(())
}

/// A file with altered cards is compared as far as it can be, or raises an error that says what is
/// wrong with it (issue #2992): each of these ended the program, or asked for more memory or time
/// than there is.
#[test]
fn a_damaged_file_does_not_stop_the_program() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_diff/damaged.byn");
    let (shown, _) = run("fits-diff-damaged", program, &["fits_diff/first.fits"], &[])?;
    assert_eq!(shown, include_str!("../fixtures/fits_diff/damaged.txt"));
    Ok(())
}

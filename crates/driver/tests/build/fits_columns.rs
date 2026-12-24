//! `fits.Column`, `fits.ColDefs`, `fits.BinTableHDU.from_columns` and `hdu.columns` (roadmap
//! 4.2.19.7), against the files `AstroPy` 8.0.3 made with the same calls, recorded in
//! `tests/fixtures/fits_columns/` by its `record.py`. The programs run under Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// Columns of every type a table stores, of lists and arrays of every type of number, of `bool`s
/// and text, of one value or several for each row and of different lengths, make `AstroPy`'s file
/// byte for byte, as do columns taken from a file.
#[test]
fn tables_of_columns_are_astropy_s() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_columns/made.byn");
    let files = ["columns.fits", "picked.fits"];
    let (shown, written) = run("fits-columns-made", program, &[], &files)?;
    let astropy = include_str!("../fixtures/fits_columns/made.txt");
    assert_eq!(
        shown.strip_prefix(astropy),
        Some("True F8.3 -1 None\n"),
        "{shown}"
    );
    let columns = include_bytes!("../fixtures/fits_columns/columns.fits");
    assert!(written[0] == columns, "columns.fits differs");
    let picked = include_bytes!("../fixtures/fits_columns/picked.fits");
    assert!(written[1] == picked, "picked.fits differs");
    Ok(())
}

/// What a format, a name, a unit and the cells of a column may be, with `AstroPy`'s messages where
/// it has them, and what a `ColDefs` finds, changes and joins.
#[test]
fn what_a_column_refuses_is_told() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_columns/told.byn");
    let (shown, _) = run("fits-columns-told", program, &[], &[])?;
    assert_eq!(shown, include_str!("../fixtures/fits_columns/told.txt"));
    Ok(())
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/fits-tables.md");
    let section = page.split("## Tables made of columns\n").nth(1);
    let section = section.unwrap_or_default();
    let block = |fence: &str| {
        let text = section.split(fence).nth(1).unwrap_or_default();
        &text[..text.find("```").unwrap_or_default()]
    };
    let (shown, _) = run("fits-columns-page", block("```python\n"), &[], &[])?;
    assert_eq!(shown, block("```text\n"));
    Ok(())
}

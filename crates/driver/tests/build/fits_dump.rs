//! `fits.tabledump` and `fits.tableload` (roadmap 4.2.5.13), against the files `AstroPy` 8.0.3 wrote
//! of the same table, recorded in `tests/fixtures/fits_dump/` by its `record.py`. The programs run
//! under Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// A table of every type of column is written as `AstroPy`'s text files, byte for byte, and those
/// make the table again; unsigned numbers, a unit with a space and a missing number of 0, which
/// `AstroPy` cannot read back, do too; and what is no such file is told by its line or column.
#[test]
fn a_table_goes_to_text_and_back() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_dump/dumped.byn");
    let files = [
        "fits_dump/table.fits",
        "fits_dump/table.txt",
        "fits_dump/table.cd",
        "fits_dump/table.h",
    ];
    let (shown, _) = run("fits-dump", program, &files, &[])?;
    assert_eq!(shown, include_str!("../fixtures/fits_dump/dumped.txt"));
    Ok(())
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_page_s_dump_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/fits-tables.md");
    let section = page.split("## A table as text files to edit\n").nth(1);
    let section = section.unwrap_or_default();
    let block = |fence: &str| {
        let text = section.split(fence).nth(1).unwrap_or_default();
        &text[..text.find("```").unwrap_or_default()]
    };
    let (shown, _) = run("fits-dump-page", block("```python\n"), &[], &[])?;
    assert_eq!(shown, block("```text\n"));
    Ok(())
}

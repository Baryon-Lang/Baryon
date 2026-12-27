//! `fits.TableHDU.from_columns` (roadmap 4.2.5.12), against the files `AstroPy` 8.0.3 made with the
//! same calls, recorded in `tests/fixtures/fits_ascii_write/` by its `record.py`. The programs run
//! under Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// ASCII tables of text, floats and whole numbers, at places the program gives or one after the
/// other, are `AstroPy`'s files byte for byte, and read back as they were; so is a binary table of
/// the same columns. A table of every binary format is written with its own numbers, unsigned ones
/// too, which `AstroPy` gets wrong.
#[test]
fn ascii_tables_are_astropy_s() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_ascii_write/made.byn");
    let files = ["ascii.fits", "wide.fits", "back.fits"];
    let (shown, written) = run("fits-ascii-made", program, &[], &files)?;
    assert_eq!(shown, include_str!("../fixtures/fits_ascii_write/made.txt"));
    let ascii = include_bytes!("../fixtures/fits_ascii_write/ascii.fits");
    assert!(written[0] == ascii, "ascii.fits differs");
    let wide = include_bytes!("../fixtures/fits_ascii_write/wide.fits");
    assert!(written[1] == wide, "wide.fits differs");
    let back = include_bytes!("../fixtures/fits_ascii_write/back.fits");
    assert!(written[2] == back, "back.fits differs");
    Ok(())
}

/// What an ASCII table and the format, the place and the missing number of a column of one may not
/// be, with `AstroPy`'s messages where it has them.
#[test]
fn what_an_ascii_table_refuses_is_told() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_ascii_write/told.byn");
    let (shown, _) = run("fits-ascii-told", program, &[], &[])?;
    assert_eq!(shown, include_str!("../fixtures/fits_ascii_write/told.txt"));
    Ok(())
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_page_s_ascii_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/fits-tables.md");
    let section = page.split("## Making an ASCII table\n").nth(1);
    let section = section.unwrap_or_default();
    let block = |fence: &str| {
        let text = section.split(fence).nth(1).unwrap_or_default();
        &text[..text.find("```").unwrap_or_default()]
    };
    let (shown, _) = run("fits-ascii-page", block("```python\n"), &[], &[])?;
    assert_eq!(shown, block("```text\n"));
    Ok(())
}

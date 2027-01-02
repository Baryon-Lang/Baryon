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

/// `column.array` gives the numbers of every column, one or several in each row, that `AstroPy`'s
/// `hdu.data` gives, of a file and of a column the program made, and refuses the others and a file
/// that was cut short.
#[test]
fn arrays_in_each_row_are_read() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_columns/arrays.byn");
    let files = [
        "fits_columns/columns.fits",
        "fits_tables/scaled.fits",
        "fits_tables/refused.fits",
    ];
    let (shown, _) = run("fits-columns-arrays", program, &files, &[])?;
    let astropy = include_str!("../fixtures/fits_columns/arrays.txt");
    let numbers: Vec<&str> = shown
        .lines()
        .filter(|line| !line.starts_with("the column"))
        .collect();
    let (rows, last) = numbers.split_at(astropy.lines().count());
    assert_eq!(rows, astropy.lines().collect::<Vec<_>>());
    assert_eq!(
        last,
        [
            "[[1.  2.5]",
            " [0.1 4. ]]",
            "the file ends before the rows of its table: 'short.fits'",
            "[[-9.22337204e+18]",
            " [            nan]",
            " [ 3.00000000e+00]]",
        ]
    );
    let refused: Vec<&str> = shown
        .lines()
        .filter(|line| line.starts_with("the column"))
        .collect();
    let held = [
        ("target", "8A", "text"),
        ("seen", "L", "`bool`s"),
        ("lit", "L", "`bool`s"),
        ("none", "3A", "text"),
        ("unseen", "L", "`bool`s"),
        ("wave", "C", "complex numbers"),
        ("phase", "2M", "complex numbers"),
        ("Z", "C", "complex numbers"),
        (
            "VLA",
            "PJ(2)",
            "arrays of a length of their own in each row",
        ),
        ("WORDS", "6A", "text"),
        ("BITS", "12X", "`bool`s"),
    ];
    let expected = held.map(|(name, format, held)| {
        format!(
            "the column '{name}' of the format '{format}' holds {held}, and `array` gives real \
             numbers"
        )
    });
    let wide = ["300E", "3J", "30000000000E"].map(|format| {
        format!("the column 'N' of the format '{format}' ends beyond the 8 bytes of a row")
    });
    assert_eq!(refused, [&expected[..], &wide[..]].concat());
    Ok(())
}

/// Columns beside a spectrum of 160,000 bytes in each row, which the reader passes over, have their
/// numbers in a frame, in `column.array` and in a table made of them, and a file without its last
/// byte is an error in all three, though two columns are whole.
#[test]
fn columns_far_apart_are_read() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_columns/far.byn");
    let (shown, _) = run("fits-columns-far", program, &[], &[])?;
    assert_eq!(shown, include_str!("../fixtures/fits_columns/far.txt"));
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

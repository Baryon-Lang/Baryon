//! The ASCII tables of FITS files (roadmap 4.2.5.11): `fits.getdata`, `hdu.data`, `Table.read` and
//! `Table.info` of the files that `tests/fixtures/fits_ascii/record_ascii.py` wrote, plain and
//! gzipped, against what `AstroPy` 8.0.3 reads in them. The program runs under Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// Texts, whole numbers of three widths, floats in the three formats, a scaled column, missing
/// values, an empty table and one with a space between its rows' columns have `AstroPy`'s values;
/// a frame says which are missing, and `Table.info` the columns' types; characters that are no
/// number and a column outside its rows are errors that say where.
#[test]
fn ascii_tables_read_as_astropy_reads_them() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_ascii/main.byn");
    let files = [
        "fits_ascii/ascii.fits",
        "fits_ascii/ascii.fits.gz",
        "fits_ascii/damaged.fits",
    ];
    let (printed, _) = run("fits-ascii", program, &files, &[])?;
    let rows = include_str!("../fixtures/fits_ascii/ascii.txt");
    let frames = include_str!("../fixtures/fits_ascii/frames.txt");
    assert_eq!(printed, format!("{rows}{frames}"));
    Ok(())
}

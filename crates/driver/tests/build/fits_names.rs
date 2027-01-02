//! HDUs of a FITS file asked for by name, `fits.getdata(path, "EVENTS")` (roadmap 4.2.5.28),
//! against `AstroPy` 8.0.3, which wrote the expected output with
//! `tests/fixtures/fits_names/astropy_lines.py`, the same program.

use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::io;

/// `getdata` of an image, a table and a pair with its header, `getheader` and `getval` find the HDU
/// of a name and the version 1, in a plain and in a gzipped file, and raise `AstroPy`'s `KeyError`
/// for a name that no HDU has. The program runs under Valgrind on Linux.
#[test]
fn hdus_are_found_by_name_as_in_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_names/main.byn");
    let (printed, _) = run("fits-names", program, &[], &[])?;
    assert_eq!(printed, include_str!("../fixtures/fits_names/expected.txt"));
    Ok(())
}

/// A call with a name can raise `KeyError`, which a program must handle; a version beside the name
/// and a number as `extname=` are errors.
#[test]
fn names_of_hdus_are_checked() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_names/refused.byn");
    let directory = package("fits-names-refused", &[("main.byn", program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output).trim_end(),
        include_str!("../fixtures/fits_names/refused.expected").trim_end()
    );
    Ok(())
}

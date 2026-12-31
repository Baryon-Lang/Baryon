//! Complex columns in the files of tables: FITS, ECSV, `VOTable`, IPAC and CSV (roadmap 4.2.6.33),
//! as `AstroPy` 8.0.3 reads and writes them.
//!
//! The files are those of `tests/fixtures/complex_tables`, which `generate.py` there wrote.

use super::time_columns::{fixture, run};
use std::{fs, io};

/// The directory of the fixtures.
const TABLES: &str = "complex_tables";

/// Every file `AstroPy` wrote reads as the numbers it holds, one with a NaN in either part being
/// missing where a field may be `None`, and the FITS, ECSV and IPAC files written again have
/// `AstroPy`'s bytes. The other files read back as they were.
#[test]
fn complex_columns_match_astropy() -> io::Result<()> {
    let program = fs::read_to_string(fixture(TABLES).join("main.byn"))?;
    let files: Vec<String> = [
        "visibilities.fits",
        "visibilities.ecsv",
        "visibilities1.vot",
        "visibilities2.vot",
        "visibilities3.vot",
        "gaps.fits",
        "gaps.ecsv",
        "gaps1.vot",
        "gaps2.vot",
        "gaps3.vot",
        "scaled.fits",
    ]
    .iter()
    .map(|name| format!("{TABLES}/{name}"))
    .collect();
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    let written = [
        ("written.fits", "visibilities.fits"),
        ("written.ecsv", "visibilities.ecsv"),
        ("written.ipac", "visibilities.ipac"),
        ("holes.ecsv", "gaps.ecsv"),
        ("holes.fits", "gaps.fits"),
    ];
    let kept = written.map(|(name, _)| name);
    let (printed, bytes) = run("table-complex", &program, &files, &kept)?;
    assert_eq!(printed, include_str!("../fixtures/complex_tables/main.txt"));
    for ((name, expected), found) in written.iter().zip(bytes) {
        let expected = fs::read(fixture(TABLES).join(expected))?;
        assert!(found == expected, "{name} is not as AstroPy writes it");
    }
    Ok(())
}

/// The ways to write a complex number that Python reads are read, any other text is refused with
/// its row, and so are a column of another type and a unit, which no complex column keeps.
#[test]
fn what_is_no_complex_column_is_refused() -> io::Result<()> {
    let program = fs::read_to_string(fixture(TABLES).join("errors.byn"))?;
    let files = [
        "complex_tables/visibilities.fits",
        "complex_tables/visibilities.ecsv",
    ];
    let (printed, _) = run("table-complex-errors", &program, &files, &[])?;
    assert_eq!(
        printed,
        include_str!("../fixtures/complex_tables/errors.txt")
    );
    Ok(())
}

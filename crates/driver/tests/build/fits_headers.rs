//! FITS headers in full (roadmap 4.2.5.5), built and run: `fits.Header`'s methods make, change
//! and write cards as `AstroPy` 8.0.3's do, and `fits.getheader` reads every kind of card,
//! long strings on `CONTINUE` cards and HIERARCH keywords among them, as `AstroPy` reads it.
//! The programs and what they must print are in `tests/fixtures/fits_headers/`, written by its
//! `record.py`.

use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds the fixture's program `program` as the package `name`, with the fixture's files
/// `files` beside it, and runs it there; returns what it printed, what `record.py` recorded in
/// `expected`, and the package's directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(
    name: &str,
    program: &str,
    files: &[&str],
    expected: &str,
) -> io::Result<(Output, String, Scratch)> {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fits_headers");
    let source = fs::read_to_string(fixtures.join(program))?;
    let directory = package(name, &[("main.byn", &source)])?;
    for file in files {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    let wanted = fs::read_to_string(fixtures.join(expected))?;
    Ok((ran, wanted, directory))
}

/// 139 edits in seven headers, appends, inserts, sets, renames and removals of every type of
/// value, with long strings, HIERARCH keywords, commentary and blank cards and the errors
/// `AstroPy` raises, print what they print in `AstroPy`, to the character.
#[test]
fn header_edits_match_astropy() -> io::Result<()> {
    let (ran, wanted, _directory) = run("fits-edits", "edits.byn", &["ops.txt"], "edits.txt")?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), wanted);
    Ok(())
}

/// Every kind of card in `cards.fits`, numbers, strings, logical values, no value, unparsable
/// text, commentary, HIERARCH and long strings on `CONTINUE` cards, reads as `AstroPy` reads
/// it, and the header writes as `AstroPy` writes it, its faulty cards fixed.
#[test]
fn headers_read_as_astropy_reads_them() -> io::Result<()> {
    let (ran, wanted, _directory) = run("fits-cards", "cards.byn", &["cards.fits"], "cards.txt")?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), wanted);
    Ok(())
}

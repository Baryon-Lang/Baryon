//! The checksums of FITS files (roadmap 4.2.5.5), built and run: `fits.writeto(...,
//! checksum=True)` and `CompImageHDU.writeto(..., checksum=True)` write the files of
//! `tests/fixtures/fits_checksum/` as `AstroPy` 8.0.3 writes them, the times in the cards'
//! comments and so the `CHECKSUM` values aside; and `fits.getdata(..., checksum=True)` passes
//! every file whose sums hold and raises `OSError` with `AstroPy`'s warning for each that does
//! not.

use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The fixture's directory.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fits_checksum")
}

/// Builds `checksum.byn` beside the fixture's files and runs it there: what it printed, and
/// the package's directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run() -> io::Result<(String, Scratch)> {
    let program = include_str!("../fixtures/fits_checksum/checksum.byn");
    let directory = package("fits-checksum", &[("main.byn", program)])?;
    for entry in fs::read_dir(fixtures())? {
        let path = entry?.path();
        let wanted = path
            .extension()
            .is_some_and(|extension| extension == "fits" || extension == "txt");
        if let (true, Some(file)) = (wanted, path.file_name()) {
            fs::copy(&path, directory.join(file))?;
        }
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok((String::from_utf8_lossy(&ran.stdout).into_owned(), directory))
}

/// `bytes` with each `CHECKSUM` card's 16 characters and each comment's time, `updated
/// 2026-12-19T12:00:00`, put out of the comparison: the only bytes the time of writing
/// changes.
pub(super) fn timeless(bytes: &[u8]) -> Vec<u8> {
    let mut bytes = bytes.to_vec();
    for card in bytes.chunks_exact_mut(80) {
        if card.starts_with(b"CHECKSUM= '") {
            card[11..27].fill(b'-');
        }
        if let Some(at) = card.windows(8).position(|window| window == b"updated ") {
            let stamp = &mut card[at + 8..(at + 27).min(80)];
            assert!(
                stamp.iter().enumerate().all(|(index, &byte)| match index {
                    4 | 7 => byte == b'-',
                    10 => byte == b'T',
                    13 | 16 => byte == b':',
                    _ => byte.is_ascii_digit(),
                }) && stamp.len() == 19,
                "{}",
                String::from_utf8_lossy(card)
            );
            stamp.fill(b'-');
        }
    }
    bytes
}

/// Every file written with `checksum=True` is `AstroPy`'s, cards placed as it places them,
/// moved, kept, or taking the place of blank cards, and every check is `AstroPy`'s.
#[test]
fn checksums_are_written_and_checked_as_astropy_does() -> io::Result<()> {
    let (printed, directory) = run()?;
    let checks = fs::read_to_string(fixtures().join("checks.txt"))?;
    let mut expected = String::new();
    let mut written = 0;
    for line in checks.lines() {
        expected.push_str(line);
        expected.push('\n');
        if let Some(case) = line
            .split('\t')
            .next()
            .and_then(|name| name.strip_prefix("astropy_"))
        {
            expected.push_str("ours_");
            expected.push_str(case);
            expected.push_str("\tOK\n");
            let ours = fs::read(directory.join(format!("ours_{case}.fits")))?;
            let astropy = fs::read(fixtures().join(format!("astropy_{case}.fits")))?;
            assert!(
                timeless(&ours) == timeless(&astropy),
                "ours_{case}.fits differs"
            );
            written += 1;
        }
    }
    assert_eq!(written, 11);
    assert_eq!(printed, expected);
    Ok(())
}

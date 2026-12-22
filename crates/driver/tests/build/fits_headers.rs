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

/// 137 edits in seven headers, appends, inserts, sets, renames and removals of every type of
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

/// Reads and writes by index, counted from the end when negative, comments read and set by
/// keyword and by index, `Card`s made of each type of value, appended, inserted, listed by
/// `header.cards` and read through `card.value`, and each card of `cards.fits` verified in
/// three modes, print what `AstroPy` prints, its errors' messages included (the chief
/// designer, card 206).
#[test]
fn header_access_matches_astropy() -> io::Result<()> {
    let (ran, wanted, _directory) =
        run("fits-access", "access.byn", &["cards.fits"], "access.txt")?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), wanted);
    Ok(())
}

/// Comments too long for their card are kept whole, and written whole once a value set later
/// gives them a card of their own, in the header, in a `Card` and beside a file that holds them
/// cut (roadmap 1.9.496, issue #1801); and a string after a HIERARCH keyword of 56 to 95
/// characters is cut into the text `AstroPy` writes, where 67 or more left its first card no
/// room and panicked (roadmap 1.9.1300, Neon's issue #1838).
#[test]
fn cut_comments_and_long_keywords_match_astropy() -> io::Result<()> {
    let (ran, wanted, _directory) = run("fits-cut", "cut.byn", &[], "cut.txt")?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), wanted);
    Ok(())
}

/// The program of `a_value_no_card_can_hold_panics`: each case, named by the first argument,
/// writes one value, keyword or comment that no FITS card can hold.
const BAD_VALUES: &str = r#"import sys
import fits


def main() -> Raises[None, ValueError]:
    which = sys.argv[1].copy()
    header = fits.Header()
    if which == "nan":
        header["BAD"] = float("nan")
    elif which == "inf":
        header["BAD"] = (float("-inf"), "minus")
    elif which == "text":
        header["BAD"] = "café"
    elif which == "comment":
        header["BADC"] = (1, "café")
    elif which == "keyword":
        header["KEY=BAD"] = 1
    elif which == "append":
        header.append(("KEY=BAD", 1))
    elif which == "insert":
        header.insert(0, ("END", 1))
    elif which == "history":
        header.add_history("café")
    print(header.tostring())
"#;

/// A NaN or infinite float, text or a comment that is not printable ASCII, and a keyword no card
/// can hold stop the program with `AstroPy`'s message, as `header[key] = value`, `append`,
/// `insert` or `add_history` writes them: a bug in the program, where `AstroPy` raises
/// `ValueError` (the chief designer, card 207). The message is the failed `assert`'s source
/// text, as every panic of an `assert` prints it until idea I.28 prints its value.
#[test]
fn a_value_no_card_can_hold_panics() -> io::Result<()> {
    let directory = package("fits-bad-values", &[("main.byn", BAD_VALUES)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let values = concat!(
        r#"card_printable(text), ( f"FITS header values must contain standard printable ASCII "#,
        r#"characters; {text!r} " "contains characters not representable in ASCII or "#,
        r#"non-printable characters." )"#,
    );
    let comments = concat!(
        r#"card_printable(comment), ( f"FITS header comments must contain standard printable "#,
        r#"ASCII characters; {comment!r} " "contains characters not representable in ASCII or "#,
        r#"non-printable characters." )"#,
    );
    let illegal = r#"standard or card_keyword_legal(name), f"Illegal keyword name: {name!r}.""#;
    let cases = [
        (
            "nan",
            r#"value == value, "Floating point nan values are not allowed in FITS headers.""#,
        ),
        (
            "inf",
            r#"value != -inf, "Floating point -inf values are not allowed in FITS headers.""#,
        ),
        ("text", values),
        ("comment", comments),
        ("keyword", illegal),
        ("append", illegal),
        (
            "insert",
            r#"not standard or name.upper() != "END", "Keyword 'END' not allowed.""#,
        ),
        ("history", values),
    ];
    for (case, message) in cases {
        let ran = Command::new(&executable)
            .arg(case)
            .current_dir(&directory)
            .output()?;
        assert_eq!(ran.status.code(), Some(101), "{case}: {}", stderr(&ran));
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "", "{case}");
        let report = stderr(&ran);
        assert!(
            report.contains(&format!("panic: assertion failed: {message}")),
            "{case}: {report}"
        );
    }
    Ok(())
}

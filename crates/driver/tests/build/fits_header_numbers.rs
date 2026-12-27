//! FITS headers whose numbers are too large for the arithmetic done with them (Neon's issues
//! #1907, #1908, #1921, #1922 and #1923). Each overflowed an `int`: a panic in a debug build, and
//! in a release build a wrong size read on from. Each is now refused as a damaged file, or read
//! where `AstroPy` reads it.
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// `cards` as a FITS header: 80 characters each, then `END`, padded to 2,880 bytes.
fn header(cards: &[&str]) -> Vec<u8> {
    let padded: Vec<String> = cards.iter().map(|card| format!("{card:<80}")).collect();
    let mut text = padded.concat();
    text.push_str("END");
    let length = text.len().next_multiple_of(2880);
    format!("{text:<length$}").into_bytes()
}

/// `bytes` padded with zeros to 2,880, as an HDU's data.
fn data(bytes: &[u8]) -> Vec<u8> {
    let mut padded = bytes.to_vec();
    padded.resize(bytes.len().next_multiple_of(2880), 0);
    padded
}

/// A primary HDU with no data.
fn empty() -> Vec<u8> {
    header(&["SIMPLE  = T", "BITPIX  = 8", "NAXIS   = 0"])
}

/// A binary table's header of `rows` rows of `width` bytes, then `cards`.
fn table(width: i64, rows: i64, cards: &[&str]) -> Vec<u8> {
    let sizes = [format!("NAXIS1  = {width}"), format!("NAXIS2  = {rows}")];
    let start = ["XTENSION= 'BINTABLE'", "BITPIX  = 8", "NAXIS   = 2"];
    let all: Vec<&str> = start
        .into_iter()
        .chain(sizes.iter().map(String::as_str))
        .chain(cards.iter().copied())
        .collect();
    header(&all)
}

/// The table of a compressed image of 4 `i16`s, its one row the descriptor `count` and `offset`.
fn compressed(count: i64, offset: i64) -> Vec<u8> {
    let cards = [
        "PCOUNT  = 8",
        "GCOUNT  = 1",
        "TFIELDS = 1",
        "TTYPE1  = 'COMPRESSED_DATA'",
        "TFORM1  = '1QB(8)'",
        "ZIMAGE  = T",
        "ZBITPIX = 16",
        "ZNAXIS  = 1",
        "ZNAXIS1 = 4",
        "ZCMPTYPE= 'NOCOMPRESS'",
    ];
    let mut row = [count.to_be_bytes(), offset.to_be_bytes()].concat();
    row.extend([0, 1, 0, 2, 0, 3, 0, 4]);
    [empty(), table(16, 1, &cards), data(&row)].concat()
}

/// The files the programs read, by name.
fn files() -> Vec<(&'static str, Vec<u8>)> {
    let axis = |bitpix: &str, length: &str| header(&["SIMPLE  = T", bitpix, "NAXIS   = 1", length]);
    let scaled = {
        let cards = [
            "TFIELDS = 1",
            "TTYPE1  = 'x'",
            "TFORM1  = 'K'",
            "TZERO1  = 1.0E300",
        ];
        [empty(), table(8, 1, &cards), data(&3_i64.to_be_bytes())].concat()
    };
    let small = [
        table(8, 1, &["TFIELDS = 1", "TTYPE1  = 'x'", "TFORM1  = 'K'"]),
        data(&[0; 8]),
    ];
    let small = small.concat();
    let smallest = [
        axis("BITPIX  = -9223372036854775808", "NAXIS1  = 10"),
        small.clone(),
    ];
    let longest = [
        axis("BITPIX  = 8", "NAXIS1  = 9223372036854775807"),
        small.clone(),
    ];
    let bits = [
        "TFIELDS = 1",
        "TTYPE1  = 'x'",
        "TFORM1  = '9223372036854775807X'",
    ];
    let sum = ["PCOUNT  = 4611686018427387904", "ZIMAGE  = T"];
    let rows = [
        "XTENSION= 'BINTABLE'",
        "BITPIX  = 8",
        "NAXIS   = 0",
        "NAXIS1  = 3",
        "NAXIS2  = -9223372036854775808",
        "TFIELDS = 1",
        "TTYPE1  = 'COMPRESSED_DATA'",
        "TFORM1  = '1PB(8)'",
        "ZIMAGE  = T",
        "ZBITPIX = 16",
        "ZNAXIS  = 1",
        "ZNAXIS1 = 4",
        "ZCMPTYPE= 'NOCOMPRESS'",
    ];
    vec![
        ("bitpix.fits", smallest.concat()),
        ("naxis.fits", longest.concat()),
        (
            "tform.fits",
            [empty(), table(8, 1, &bits), data(&[0; 8])].concat(),
        ),
        (
            "tfields.fits",
            [empty(), table(0, 0, &["TFIELDS = 9223372036854775807"])].concat(),
        ),
        (
            "sum.fits",
            [empty(), table(1 << 31, 1 << 31, &sum)].concat(),
        ),
        ("rows.fits", [empty(), header(&rows)].concat()),
        ("offset.fits", compressed(8, -1)),
        ("count.fits", compressed(i64::MIN, 0)),
        ("good.fits", compressed(8, 0)),
        ("large.fits", scaled),
    ]
}

/// Builds and runs `program` in the package `name` beside the [`files`], and returns what it printed.
///
/// # Errors
///
/// Fails when a file cannot be written or the program cannot be run.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    for (name, bytes) in files() {
        std::fs::write(directory.join(name), bytes)?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The largest and smallest numbers in `BITPIX`, `NAXISn`, `PCOUNT`, `TFIELDS`, `TFORMn`, `TZEROn`
/// and a compressed tile's descriptor are refused or read, never overflowed; and every `ext` a
/// program gives is an HDU's number, the one that once stood for no `ext` included (roadmap
/// 1.9.1339, 1.9.1340 and 1.9.1342 to 1.9.1344).
#[test]
fn numbers_past_an_int_never_overflow() -> io::Result<()> {
    assert_eq!(printed("fits-header-numbers", PROGRAM)?, PRINTED);
    Ok(())
}

/// The program of [`numbers_past_an_int_never_overflow`].
const PROGRAM: &str = r#"
import fits


class Row(Struct):
    x: f64


def table(path: str, ext: int):
    try:
        frame: DataFrame[Row] = fits.getdata(path, ext)
        print(frame.x[0])
    except OSError as error:
        print("table", error.strerror)
    except ValueError as error:
        print("table", error.message)


def image(path: str, ext: int):
    try:
        pixels: Array[i16, 1] = fits.getdata(path, ext)
        print(pixels)
    except OSError as error:
        print("image", error.strerror)


def main() -> Raises[None, OSError | ValueError]:
    for name in ["bitpix.fits", "naxis.fits"]:
        table(name, 1)
        image(name, 1)
    for name in ["tform.fits", "tfields.fits", "large.fits"]:
        table(name, 1)
    for name in ["sum.fits", "rows.fits", "offset.fits", "count.fits", "good.fits"]:
        image(name, 1)
    for ext in [-9223372036854775808, -9223372036854775807]:
        table("large.fits", ext)
        image("good.fits", ext)
    pixels: Array[i16, 1] = fits.getdata("good.fits")
    frame: DataFrame[Row] = fits.getdata("large.fits")
    print(pixels, frame.x[0])
"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = "\
table bitpix.fits: BITPIX = -9223372036854775808, which the standard does not allow
image bitpix.fits: the FITS header has BITPIX = -9223372036854775808, which the standard does not allow
table naxis.fits: the file has no HDU 1
image naxis.fits: the FITS header describes more data than a file can hold
table tform.fits: the columns' widths do not add up to NAXIS1
table tfields.fits: the card TFIELDS must be between 0 and 999
1e+300
image sum.fits: the FITS header describes more data than a file can hold
image rows.fits: the compressed image's table has -9223372036854775808 rows of 3 bytes
image offset.fits: the descriptor of tile 1 points past the heap
image count.fits: the descriptor of tile 1 points past the heap
[1 2 3 4]
table large.fits: the file has no HDU -9223372036854775808
image there is no HDU -9223372036854775808; the file has 2
table large.fits: the file has no HDU -9223372036854775807
image there is no HDU -9223372036854775807; the file has 2
[1 2 3 4] 1e+300
";

/// A table that claims 2**63 - 1 columns is refused by everything that goes through its columns,
/// which ran without end and took ever more memory (issue #3346, roadmap 1.9.2256).
#[test]
fn a_table_that_claims_too_many_columns_is_refused() -> io::Result<()> {
    assert_eq!(printed("fits-many-columns", COLUMNS)?, COLUMNS_PRINTED);
    Ok(())
}

/// The program of [`a_table_that_claims_too_many_columns_is_refused`].
const COLUMNS: &str = r#"
import fits
from astrobaryon.table import Table


class Row(Struct):
    x: f64


def read(path: str) -> Raises[None, OSError | ValueError]:
    rows: DataFrame[Row] = Table.read(path)
    print(len(rows))


def main() -> None:
    path = "tfields.fits"
    try:
        read(path)
    except OSError as error:
        print("read", error.strerror)
    except ValueError as error:
        print("read", error.message)
    try:
        print(Table.info(path))
    except OSError as error:
        print("Table.info", error.strerror)
    except ValueError as error:
        print("Table.info", error.message)
    try:
        print(len(fits.open(path)[1].columns))
    except OSError as error:
        print("columns", error.strerror)
    except ValueError as error:
        print("columns", error.message)
    try:
        fits.open(path).info()
    except OSError as error:
        print("info", error.strerror)
"#;

/// What [`COLUMNS`] prints.
const COLUMNS_PRINTED: &str = "\
read tfields.fits: the card TFIELDS must be between 0 and 999
Table.info tfields.fits: the card TFIELDS must be between 0 and 999
columns the card TFIELDS is 9223372036854775807, and a table has between 0 and 999 columns
info tfields.fits: the card TFIELDS must be between 0 and 999
";

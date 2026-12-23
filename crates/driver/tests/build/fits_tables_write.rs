//! Writing FITS binary tables (roadmap 4.2.5.2), built and run: `fits.writeto(filename, frame)`
//! writes a frame as a binary table, byte for byte the file `AstroPy` 8.0.3 writes for the same
//! columns where `AstroPy` writes them correctly, and as the FITS standard stores the three
//! kinds it does not, which `AstroPy` reads back with the values written.
//!
//! The files in `tests/fixtures/fits_tables_write` were written by `generate.py` there, which
//! checks what `AstroPy` reads back from each; its `README.md` says what each holds.

use super::{Scratch, baryon_build, package};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// The directory of the files `AstroPy` wrote.
fn fixtures() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/fits_tables_write"
    ))
}

/// Builds `program` as the package `name`, runs it in its directory, and returns what it
/// printed and the directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let program = program.strip_prefix('\n').unwrap_or(program);
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    Ok((run, directory))
}

/// The program: frames of every type a column holds, with and without `None`, the three
/// kinds of column `AstroPy` writes wrongly, and a table of no rows, each written to a file;
/// then one of them read back, and the two errors writing can raise.
const PROGRAM: &str = r#"
import fits
from math import inf, nan


class Types(Struct):
    F64: f64
    F32: f32
    I16: i16
    I32: i32
    I64: i64
    U8: u8
    U16: u16
    U32: u32
    U64: u64
    FLAG: bool
    NAME: str


class Missing(Struct):
    F64: f64 | None
    F32: f32 | None
    I32: i32 | None
    I64: i64 | None
    NAME: str | None


class Departures(Struct):
    I8: i8
    SEEN: bool | None
    I16: i16 | None
    U8: u8 | None
    TAKEN: i32 | None


class Shifted(Struct):
    I8: i8 | None
    U16: u16 | None
    U32: u32 | None
    U64: u64 | None


class Empty(Struct):
    ID: i32


class Named(Struct):
    NAME: str


def errors():
    """Writing text that is not ASCII, and over a file without `overwrite`."""
    named: DataFrame[Named] = DataFrame({"NAME": Array(["a", "café"])})
    try:
        fits.writeto("named.fits", named)
    except ValueError as error:
        print("ValueError:", error.message)
    except OSError as error:
        print("OSError:", error.strerror)
    try:
        fits.writeto("types.fits", named[named.NAME == "a"])
    except ValueError as error:
        print("ValueError:", error.message)
    except OSError as error:
        print("OSError:", error.strerror)


def main() -> Raises[None, OSError | ValueError]:
    types: DataFrame[Types] = DataFrame({
        "F64": Array([1.5, -0.0, inf, 1e-308, nan]),
        "F32": Array([f32(1.5), f32(-0.0), f32(-inf), f32(3.4e38), f32(nan)]),
        "I16": Array([i16(0), i16(-32768), i16(32767), i16(1), i16(-1)]),
        "I32": Array([i32(0), i32(-2147483648), i32(2147483647), i32(1), i32(-1)]),
        "I64": Array([0, -9223372036854775807 - 1, 9223372036854775807, 1, -1]),
        "U8": Array([u8(0), u8(255), u8(1), u8(2), u8(3)]),
        "U16": Array([u16(0), u16(65535), u16(1), u16(32768), u16(32767)]),
        "U32": Array([u32(0), u32(4294967295), u32(1), u32(2147483648), u32(2147483647)]),
        "U64": Array([u64(0), ~u64(0), u64(1), u64(1) << u64(63), (u64(1) << u64(63)) - u64(1)]),
        "FLAG": Array([True, False, True, True, False]),
        "NAME": Array(["Sirius", "", "Vega", "a b", "it's"]),
    })
    fits.writeto("types.fits", types)
    missing: DataFrame[Missing] = DataFrame({
        "F64": Array([1.5, None, 2.5]),
        "F32": Array([f32(1.5), None, f32(2.5)]),
        "I32": Array([i32(7), None, i32(-7)]),
        "I64": Array([None, 5, 6]),
        "NAME": Array(["Deneb", None, "Altair"]),
    })
    fits.writeto("missing.fits", missing)
    departures: DataFrame[Departures] = DataFrame({
        "I8": Array([i8(1), i8(-2), i8(127), i8(-128)]),
        "SEEN": Array([True, None, False, True]),
        "I16": Array([i16(5), None, i16(999), i16(0)]),
        "U8": Array([u8(1), None, u8(255), u8(7)]),
        "TAKEN": Array([i32(999999), None, i32(3), i32(4)]),
    })
    fits.writeto("departures.fits", departures)
    shifted: DataFrame[Shifted] = DataFrame({
        "I8": Array([i8(1), None, i8(-128)]),
        "U16": Array([u16(50000), None, u16(0)]),
        "U32": Array([u32(4294967295), None, u32(999999)]),
        "U64": Array([~u64(0), None, u64(999999)]),
    })
    fits.writeto("shifted.fits", shifted)
    again: DataFrame[Shifted] = fits.getdata("shifted.fits", 1)
    print(again)
    empty: DataFrame[Empty] = DataFrame({"ID": Array([i32(1)])})
    fits.writeto("empty.fits", empty[empty.ID > i32(1)])
    back: DataFrame[Departures] = fits.getdata("departures.fits", 1)
    print(back)
    errors()
"#;

/// Every file is the one `AstroPy` wrote, or, for an `i8`, a missing `bool` and a missing
/// whole number `AstroPy` would write wrongly, the one the FITS standard describes; the
/// departures read back as written; text that is not ASCII raises Python's `ValueError`, and
/// writing over a file without `overwrite` raises `AstroPy`'s `OSError`. A `u16 | None` and its
/// kin are written in the next wider signed type, whose missing values `AstroPy` finds (roadmap
/// 1.9.1291, Neon's issue #1829); before, `AstroPy` could not read a table with one.
#[test]
fn frames_are_written_as_astropy_writes_them() {
    let (output, directory) = run("fits_tables_write", PROGRAM).unwrap();
    assert!(output.status.success(), "{output:?}");
    for file in [
        "types.fits",
        "missing.fits",
        "departures.fits",
        "shifted.fits",
        "empty.fits",
    ] {
        let written = fs::read(directory.join(file)).unwrap();
        let expected = fs::read(fixtures().join(file)).unwrap();
        assert!(
            written == expected,
            "{file} differs from the file AstroPy wrote"
        );
    }
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        concat!(
            "     I8    U16         U32                   U64\n",
            "0     1  50000  4294967295  18446744073709551615\n",
            "1  <NA>   <NA>        <NA>                  <NA>\n",
            "2  -128      0      999999                999999\n",
            "    I8   SEEN   I16    U8   TAKEN\n",
            "0    1   True     5     1  999999\n",
            "1   -2   <NA>  <NA>  <NA>    <NA>\n",
            "2  127  False   999   255       3\n",
            "3 -128   True     0     7       4\n",
            "ValueError: 'ascii' codec can't encode character '\\xe9' in position 3: ordinal ",
            "not in range(128)\n",
            "OSError: File types.fits already exists. If you mean to replace it then use the ",
            "argument \"overwrite=True\".\n",
        )
    );
}

/// Two columns of 200,000 consecutive row ids and one missing value, whose `TNULL` is the first
/// number after the run: a `u64` run that takes 999999 and an `i32` run that starts at the
/// type's least number and takes 999999 too.
const LONG_RUNS: &str = r#"
import fits

class Ids(Struct):
    WIDE: u64 | None
    LEAST: i32 | None

def main() -> Raises[None, OSError | KeyError | ValueError]:
    count = 200000
    wide: list[u64 | None] = [None]
    least: list[i32 | None] = [None]
    for k in range(count):
        wide.append(u64(900000 + k))
        least.append(i32(999999) if k == count - 1 else i32(k - 2147483647 - 1))
    ids: DataFrame[Ids] = DataFrame({"WIDE": Array(wide), "LEAST": Array(least)})
    fits.writeto("runs.fits", ids)
    header = fits.getheader("runs.fits", 1)
    first: int = header["TNULL1"]
    second: int = header["TNULL2"]
    print(first, second)
"#;

/// The `TNULL` of a long run of consecutive ids is found in one pass over the rows: a search that
/// started again at the first row for each number in use took 100,000 passes for the `u64` column
/// here, and hours for one of millions of rows.
#[test]
fn a_missing_row_id_finds_its_null_in_one_pass() {
    let (output, _directory) = run("fits_null_runs", LONG_RUNS).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1100000 -2147283649\n"
    );
}

/// Column names a FITS header cannot hold raise `ValueError` before anything is written: a
/// name past 68 characters, or past them once its quotes are doubled, with `AstroPy`'s message
/// (roadmap 1.9.1111, Neon's issue #1529), and a name that is not ASCII, with Python's (roadmap
/// 1.9.1112, issue #1530). Before, the long card made the header never fill whole blocks, and
/// the write ran until memory ran out, or the file could not be read. A name of exactly 68
/// characters still fills one card and reads back.
#[test]
fn column_names_must_fit_one_card() {
    let (output, _directory) = run("fits-table-names", NAMES).unwrap();
    let card = "Column name must be a string able to fit in a single FITS card--typically this \
                means a maximum of 68 characters, though it may be fewer if the string contains \
                special characters like quotes.";
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!(
            "long {card}\nwrote fits\nquotes {card}\nunicode 'ascii' codec can't encode \
             character '\\xe9' in position 3: ordinal not in range(128)\n1\n"
        )
    );
}

/// The program of [`column_names_must_fit_one_card`].
const NAMES: &str = r#"
import fits


class Long(Struct):
    c69_abcdefghijklmnopqrstuvwxyz0123456789_abcdefghijklmnopqrstuvwxyz01: int


class Fits(Struct):
    c68_abcdefghijklmnopqrstuvwxyz0123456789_abcdefghijklmnopqrstuvwxyz0: int


def write(kind: str) -> Raises[None, OSError | ValueError]:
    if kind == "long":
        fits.writeto("long.fits", DataFrame([Long(1)]), overwrite=True)
    elif kind == "fits":
        fits.writeto("fits.fits", DataFrame([Fits(1)]), overwrite=True)
    elif kind == "quotes":
        fits.writeto("quotes.fits", DataFrame({"'''''''''''''''''''''''''''''''''''": Array([1, 2])}), overwrite=True)
    else:
        fits.writeto("uni.fits", DataFrame({"café": Array([1, 2])}), overwrite=True)
    print("wrote", kind)


def main() -> Raises[None, OSError | ValueError]:
    for kind in ["long", "fits", "quotes", "unicode"]:
        try:
            write(kind)
        except ValueError as error:
            print(kind, error.message)
    back: DataFrame[Fits] = fits.getdata("fits.fits", 1)
    print(len(back))
"#;

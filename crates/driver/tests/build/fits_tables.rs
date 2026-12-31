//! FITS binary tables (decision 0079, roadmap 4.2.5.1), built and run: `fits.getdata` reads
//! tables `AstroPy` wrote into a `DataFrame` whose type the program names, with every fixed-size
//! type code, `TSCAL` and `TZERO`, and `TNULL`, and a table unlike the program raises
//! `ValueError` or `OSError` with a message that says what was wrong.
//!
//! The files in `tests/fixtures/fits_tables` were written by `AstroPy` 8.0.2; its `README.md`
//! says what each holds and what `AstroPy` reads from it, which is what these tests expect.

use super::{Scratch, baryon_build, package};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// The directory of tables `AstroPy` wrote.
fn fixtures() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/fits_tables"
    ))
}

/// Builds `program` as the package `name` with `AstroPy`'s tables beside it, and a file
/// `text.fits` that is not FITS, runs it there, and returns what it printed and the package's
/// directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let program = program.strip_prefix('\n').unwrap_or(program);
    let directory = package(name, &[("main.byn", program)])?;
    for entry in fs::read_dir(fixtures())? {
        let path = entry?.path();
        if let Some(file) = path
            .file_name()
            .filter(|file| file.as_encoded_bytes().ends_with(b".fits"))
        {
            fs::copy(&path, directory.join(file))?;
        }
    }
    fs::write(directory.join("text.fits"), "not fits")?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    Ok((run, directory))
}

/// A program reads `AstroPy`'s tables into the frames it names: text with an empty value, floats
/// with a NaN, whole numbers with `TNULL`, logical values, every fixed-size type code, unsigned
/// and signed-byte columns stored with `TZERO`, whole numbers read as floats, columns scaled by
/// `TSCAL` and `TZERO`, a table chosen among several HDUs, a table whose rows span many of the
/// reader's chunks, and a table with no rows. Each value is the one `AstroPy` reads.
#[test]
fn astropy_tables_are_read() {
    let program = r#"
import fits
from fits import getdata


class Star(Struct):
    NAME: str | None
    RA: f64
    DEC: f64
    VMAG: f64 | None
    HIP: i32 | None
    SEEN: bool


class Plain(Struct):
    name: str
    vmag: f64


class Types(Struct):
    L: bool
    X: bool
    B: u8
    I: i16
    J: i32
    K: i64
    A: str
    E: f32
    D: f64
    U2: u16
    U4: u32
    U8: u64
    S1: i8


class Floats(Struct):
    B: f64
    I: f32
    J: f64
    K: f64
    U8: f64
    S1: f64


class Scaled(Struct):
    TEMP: f64
    COUNT: i16 | None
    FLUX: f32


class Id(Struct):
    ID: i32


class Wide(Struct):
    VALUE: f64
    PAD: str
    ID: i32


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = fits.getdata("catalog.fits")
    print(stars)
    plain: DataFrame[Plain] = getdata("catalog.fits", ext=1)
    print(plain)
    types: DataFrame[Types] = getdata(filename="types.fits")
    print(types["L"], types["X"], types["B"], types["I"])
    print(types["J"], types["K"])
    print(types["A"], types["E"], types["D"])
    print(types["U2"], types["U4"], types["U8"], types["S1"])
    floats: DataFrame[Floats] = getdata("types.fits")
    print(floats["B"], floats["I"], floats["J"])
    print(floats["K"], floats["U8"], floats["S1"])
    scaled: DataFrame[Scaled] = getdata("scaled.fits", 1)
    print(scaled)
    first: DataFrame[Id] = getdata("several.fits", 2)
    second: DataFrame[Id] = getdata("several.fits", 3)
    print(first["ID"], second["ID"])
    wide: DataFrame[Wide] = getdata("wide.fits")
    print(len(wide), wide["VALUE"].sum(), wide["PAD"][0], wide["PAD"][99], wide["ID"].sum())
    empty: DataFrame[Id] = getdata("empty.fits")
    print(len(empty))
"#;
    let (output, _) = run("fits_tables_read", program).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "      NAME          RA        DEC  VMAG    HIP   SEEN\n0   Sirius  101.287155 \
        -16.716116 -1.46  32349   True\n1  Canopus   95.987958 -52.695661 -0.74  30438  False\n\
        2     <NA>  213.915300  19.182409  <NA>   <NA>   True\n3     Vega  279.234735  \
        38.783689  0.03  91262   True\n      name  vmag\n0   Sirius -1.46\n1  Canopus -0.74\n\
        2            NaN\n3     Vega  0.03\n[ True False  True] [ True False  True] [  0 200 \
        255] [-32768      0  32767]\n[-2147483648           7  2147483647] \
        [-9223372036854775808                   -5  9223372036854775807]\n['abc' '' 'hello'] [ \
        1.5e+00 -2.5e-01  3.0e+38] [ 1.00000000e-300 -2.50000000e+000  6.02214076e+023]\n[    0 \
        40000 65535] [         0 3000000000 4294967295] [                   0 \
        10000000000000000000 18446744073709551615] [-128   -1  127]\n[  0. 200. 255.] \
        [-32768.      0.  32767.] [-2.14748365e+09  7.00000000e+00  2.14748365e+09]\n\
        [-9.22337204e+18 -5.00000000e+00  9.22337204e+18] [0.00000000e+00 1.00000000e+19 \
        1.84467441e+19] [-128.   -1.  127.]\n     TEMP  COUNT  FLUX\n0  100.00      5   1.0\n1  \
        101.50   <NA>   3.0\n2   99.25     12  11.0\n[1 2 3] [10 20]\n100 2475.0 row 0 row 99 4949300\n0\n"
    );
}

/// The program of [`tables_unlike_the_program_are_errors`]: one function for each table that
/// does not fit, each called in turn and its error printed.
const ERRORS: &str = r#"
import fits


class Vec(Struct):
    VEC: f64


class Z(Struct):
    Z: f64


class Vla(Struct):
    VLA: i32


class Words(Struct):
    WORDS: str


class Bits(Struct):
    BITS: bool


class Id(Struct):
    ID: i32


class Hip(Struct):
    HIP: i32


class Narrow(Struct):
    B: i8


class Temp(Struct):
    TEMP: i64


class Big(Struct):
    U8: i64


class Single(Struct):
    D: f32


class Name(Struct):
    NAME: f64


class Missing(Struct):
    NOPE: f64


def vec() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Vec] = fits.getdata("refused.fits")
    print(len(table))


def z() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Z] = fits.getdata("refused.fits")
    print(len(table))


def vla() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Vla] = fits.getdata("refused.fits")
    print(len(table))


def words() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Words] = fits.getdata("refused.fits")
    print(len(table))


def bits() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Bits] = fits.getdata("refused.fits")
    print(len(table))


def image(ext: int) -> Raises[None, OSError | ValueError]:
    table: DataFrame[Id] = fits.getdata("several.fits", ext)
    print(len(table))


def hip() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Hip] = fits.getdata("catalog.fits")
    print(len(table))


def narrow() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Narrow] = fits.getdata("types.fits")
    print(len(table))


def temp() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Temp] = fits.getdata("scaled.fits")
    print(len(table))


def big() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Big] = fits.getdata("types.fits")
    print(len(table))


def single() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Single] = fits.getdata("types.fits")
    print(len(table))


def name() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Name] = fits.getdata("catalog.fits")
    print(len(table))


def missing() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Missing] = fits.getdata("catalog.fits")
    print(len(table))


def text() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Id] = fits.getdata("text.fits")
    print(len(table))


def run(case: int) -> Raises[None, OSError | ValueError]:
    if case == 0:
        vec()
    elif case == 1:
        z()
    elif case == 2:
        vla()
    elif case == 3:
        words()
    elif case == 4:
        bits()
    elif case == 5:
        image(0)
    elif case == 6:
        image(1)
    elif case == 7:
        image(9)
    elif case == 8:
        hip()
    elif case == 9:
        narrow()
    elif case == 10:
        temp()
    elif case == 11:
        big()
    elif case == 12:
        single()
    elif case == 13:
        name()
    elif case == 14:
        missing()
    else:
        text()


def main() -> None:
    for case in range(16):
        try:
            run(case)
        except ValueError as error:
            print("ValueError:", error.message)
        except OSError as error:
            print("OSError:", error.strerror)
"#;

/// A table the program's frame cannot hold is an error that names the column and says why: a
/// vector, a complex number, a variable-length array, an array of strings or a bit field in a
/// column, an HDU that is an image or is not there, a missing value or a value out of range
/// where the field's type cannot hold it, a scaled column or a `u64` column read as whole
/// numbers, a `D` column read as `f32`, text read as a float, a column the table lacks, and a
/// file that is not FITS.
#[test]
fn tables_unlike_the_program_are_errors() {
    let (output, _) = run("fits_tables_errors", ERRORS).unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "ValueError: refused.fits: the column 'VEC' holds 3 values in each row, and a frame's \
        column holds one; `hdu.columns[\"VEC\"].array` of `fits.open` reads them all\nValueError: refused.fits: the column 'Z' holds complex numbers, which \
        a frame's column does not hold yet\nValueError: refused.fits: the column 'VLA' holds \
        variable-length arrays, which are not read yet\nValueError: refused.fits: the column \
        'WORDS' holds an array of strings, shaped (3,2), and a frame's column holds one string\n\
        ValueError: refused.fits: the column 'BITS' holds 12 values in each row, and a frame's \
        column holds one\nValueError: several.fits: HDU 0 is the primary HDU, an image, not a \
        binary table\nValueError: several.fits: HDU 1 is an image, not a binary table\nOSError: \
        several.fits: the file has no HDU 9\nValueError: catalog.fits: column 'HIP', row 3: the \
        value is missing, and the column's type has no None\nValueError: types.fits: column 'B', \
        row 2: the value is outside the range of i8\nValueError: scaled.fits: the column 'TEMP' \
        holds 16-bit whole numbers (type code I) scaled by TSCAL and TZERO to numbers that need \
        not be whole, which a column of i64 does not read\nValueError: types.fits: the column \
        'U8' holds u64 values (type code K with TZERO = 2**63), which a column of i64 does not \
        read\nValueError: types.fits: the column 'D' holds 64-bit floats (type code D), which a \
        column of f32 does not read\nValueError: catalog.fits: the column 'NAME' holds text \
        (type code A), which a column of f64 does not read\nValueError: catalog.fits: the table \
        has no column 'NOPE'; it has NAME, RA, DEC, VMAG, HIP, SEEN\nOSError: text.fits: the \
        file is too short to be FITS\n"
    );
}

/// A missing value of an unsigned column in a table that `AstroPy`'s `Table.write` wrote, which
/// marks it by the value and not by the stored number, is missing in every type of field, and an
/// error where the field has no `None` (issue #2834).
#[test]
fn a_missing_unsigned_number_astropy_wrote_is_missing() {
    let program = r#"
import fits


class Counts(Struct):
    U2: u16 | None
    U4: u32 | None
    U8: u64 | None


class Floats(Struct):
    U4: f64
    U8: f64 | None


class Whole(Struct):
    U8: u64


def main() -> Raises[None, OSError | ValueError]:
    counts: DataFrame[Counts] = fits.getdata("unsigned.fits", 1)
    print(counts)
    floats: DataFrame[Floats] = fits.getdata("unsigned.fits", 1)
    print(floats)
    try:
        whole: DataFrame[Whole] = fits.getdata("unsigned.fits", 1)
        print(whole)
    except ValueError as error:
        print(error.message)
"#;
    let (output, _directory) = run("fits_tables_unsigned", program).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        concat!(
            "      U2          U4                    U8\n",
            "0  65535  4294967295  18446744073709551615\n",
            "1   <NA>        <NA>                  <NA>\n",
            "2      0           0                     0\n",
            "3  16960      999998                999998\n",
            "             U4                      U8\n",
            "0  4.294967e+09  18446744073709551616.0\n",
            "1           NaN                    <NA>\n",
            "2  0.000000e+00                     0.0\n",
            "3  9.999980e+05                999998.0\n",
            "unsigned.fits: column 'U8', row 2: the value is missing, and the column's type has no None\n",
        )
    );
}

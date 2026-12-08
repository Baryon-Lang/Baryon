//! `read_parquet` reads a column of 32-bit whole numbers straight into a field of another
//! width or sign (roadmap 3.14.6.3), built and run on `types_snappy.parquet`: the numbers
//! that fit are read, and one that does not, or a missing one, is an error that names its row.
//! A second test reads the columns of 64-bit unsigned numbers the same way.

use super::{baryon_build, package};
use std::fs;
use std::path::Path;
use std::process::Command;

/// The directory of the Parquet files.
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/parquet");

/// Reads columns of `types_snappy.parquet` into fields wider than the file's marks, then
/// into fields each column does not fit: too narrow, of the other sign, or with no `None`
/// where a value is missing past the first eight rows.
const PROGRAM: &str = r#"
class Wider(Struct):
    p: i16
    q: i32 | None
    r: i64
    a: i64 | None


class Narrow(Struct):
    b: i8


class Past(Struct):
    r: i32


class Below(Struct):
    b: u16


class Marked(Struct):
    q: i16 | None


class Gap(Struct):
    a: i8


class GapWide(Struct):
    c: i32


class GapUnsigned(Struct):
    q: u16


def show(which: int) -> Raises[None, OSError | ValueError]:
    if which == 0:
        narrow: DataFrame[Narrow] = DataFrame.read_parquet("types_snappy.parquet")
    elif which == 1:
        past: DataFrame[Past] = DataFrame.read_parquet("types_snappy.parquet")
    elif which == 2:
        below: DataFrame[Below] = DataFrame.read_parquet("types_snappy.parquet")
    elif which == 3:
        marked: DataFrame[Marked] = DataFrame.read_parquet("types_snappy.parquet")
    elif which == 4:
        gap: DataFrame[Gap] = DataFrame.read_parquet("types_snappy.parquet")
    elif which == 5:
        wide: DataFrame[GapWide] = DataFrame.read_parquet("types_snappy.parquet")
    elif which == 6:
        unsigned: DataFrame[GapUnsigned] = DataFrame.read_parquet("types_snappy.parquet")
    else:
        frame: DataFrame[Wider] = DataFrame.read_parquet("types_snappy.parquet")
        print(frame["p"].sum(), frame["q"].sum(), frame["r"].sum(), frame["a"].sum())
        print(frame.head(3))
        print(frame["q"][13], frame["q"][14], frame["a"][13], frame["a"][14])


def main() -> None:
    for which in range(8):
        try:
            show(which)
        except ValueError as error:
            print(error.message)
        except OSError as error:
            print(error)
"#;

/// A number outside the field's range is named with its row, as the file means it: an
/// unsigned column's number past the greatest `i32` is shown whole, not as the number below
/// zero its bits spell. A missing value is found past the first eight rows. Columns read
/// into wider fields hold the file's numbers; the sums are those of `types.csv`.
#[test]
fn whole_numbers_are_read_into_other_widths() {
    let directory = package("frame_parquet_whole", &[("main.byn", PROGRAM)]).unwrap();
    let file = fs::read(Path::new(FIXTURES).join("types_snappy.parquet")).unwrap();
    fs::write(directory.join("types_snappy.parquet"), file).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stderr), "");
    let missing = "the value is missing, and the column's type has no None";
    let expected = format!(
        "types_snappy.parquet: column 'b', row 1: could not read 6213 as i8\n\
         types_snappy.parquet: column 'r', row 1: could not read 2797234027 as i32\n\
         types_snappy.parquet: column 'b', row 2: could not read -32274 as u16\n\
         types_snappy.parquet: column 'q', row 1: could not read 61134 as i16\n\
         types_snappy.parquet: column 'a', row 14: {missing}\n\
         types_snappy.parquet: column 'c', row 9: {missing}\n\
         types_snappy.parquet: column 'q', row 14: {missing}\n\
         13821 3237196 279275416375 191\n     \
              p      q           r     a\n\
         0  244  61134  2797234027  -128\n\
         1   68  19452  4128445427    45\n\
         2  136  17218  3921280790   -67\n\
         None 50223 None 63\n"
    );
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
}

/// Reads columns of `types_snappy.parquet` into fields of `u64`: one the file marks
/// unsigned, with missing values; then two of signed numbers, of 64 and of 32 bits, that
/// hold one below 0 after a missing value; then the first into a field with no `None`.
const UNSIGNED: &str = r#"
class Marked(Struct):
    s: u64 | None
    r: u64


class Wide(Struct):
    d: u64 | None


class Signed(Struct):
    c: u64 | None


class Gap(Struct):
    s: u64


def show(which: int) -> Raises[None, OSError | ValueError]:
    if which == 0:
        frame: DataFrame[Marked] = DataFrame.read_parquet("types_snappy.parquet")
        print(frame.head(10))
        print(frame["r"].sum(), len(frame))
    elif which == 1:
        wide: DataFrame[Wide] = DataFrame.read_parquet("types_snappy.parquet")
    elif which == 2:
        signed: DataFrame[Signed] = DataFrame.read_parquet("types_snappy.parquet")
    else:
        gap: DataFrame[Gap] = DataFrame.read_parquet("types_snappy.parquet")


def main() -> None:
    for which in range(4):
        try:
            show(which)
        except ValueError as error:
            print(error.message)
        except OSError as error:
            print(error)
"#;

/// A column of `u64` with missing values has each value in its own row, past the greatest
/// `i64` included, and 0 is not put where one is missing. A number below 0 in a column the
/// file does not mark unsigned is an error naming its row in the file, which counts the
/// missing values before it. The values are those of `types.csv`.
#[test]
fn unsigned_numbers_of_64_bits_are_read() {
    let directory = package("frame_parquet_unsigned", &[("main.byn", UNSIGNED)]).unwrap();
    let file = fs::read(Path::new(FIXTURES).join("types_snappy.parquet")).unwrap();
    fs::write(directory.join("types_snappy.parquet"), file).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stderr), "");
    let missing = "the value is missing, and the column's type has no None";
    let below = "could not read a number below 0 as u64";
    let expected = format!(
        "\
\x20                     s           r
0                     7  2797234027
1                     7  4128445427
2                     7  3921280790
3                  <NA>  2378729033
4                     7  1663713977
5                  <NA>  2005809227
6                  <NA>  1479526257
7   6871217008278717785  1870786570
8                  <NA>   108594758
9  16429111333419764429  3456894721
279275416375 120
types_snappy.parquet: column 'd', row 6: {below}
types_snappy.parquet: column 'c', row 2: {below}
types_snappy.parquet: column 's', row 4: {missing}
"
    );
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
}

//! `read_parquet` reads a column of 32-bit whole numbers straight into a field of another
//! width or sign (roadmap 3.14.6.3), built and run on `types_snappy.parquet`: the numbers
//! that fit are read, and one that does not, or a missing one, is an error that names its row.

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
              p      q           r    a\n\
         0  244  61134  2797234027 -128\n\
         1   68  19452  4128445427   45\n\
         2  136  17218  3921280790  -67\n\
         None 50223 None 63\n"
    );
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
}

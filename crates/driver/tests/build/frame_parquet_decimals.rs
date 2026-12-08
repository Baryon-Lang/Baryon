//! `read_parquet` reads a decimal stored as bytes into an `f64` (roadmap 3.14.6.3), built and
//! run on `decimals.parquet`, which polars wrote: the way pyarrow and pandas store every
//! decimal, and every writer one of more than 18 digits.

use super::{baryon_build, package};
use std::fs;
use std::path::Path;
use std::process::Command;

/// The directory of the Parquet files.
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/parquet");

/// Reads every column of `decimals.parquet` into `f64` fields and writes them as CSV, then
/// reads one into a field of a type that does not take a decimal, and one with missing
/// values into a field with no `None`, where a float column holds NaN.
const PROGRAM: &str = r#"
import math


class Row(Struct):
    price: f64
    price_gap: f64 | None
    huge: f64
    tiny: f64
    whole: f64


class Whole(Struct):
    price: i64


class Gap(Struct):
    price_gap: f64


def show(which: int) -> Raises[None, OSError | ValueError]:
    if which == 0:
        whole: DataFrame[Whole] = DataFrame.read_parquet("decimals.parquet")
    elif which == 1:
        gap: DataFrame[Gap] = DataFrame.read_parquet("decimals.parquet")
        print(gap["price_gap"][0], math.isnan(gap["price_gap"][1]), gap["price_gap"][4])
    else:
        frame: DataFrame[Row] = DataFrame.read_parquet("decimals.parquet")
        frame.to_csv("read.csv")
        print(frame["price"][0] == 189.5, frame["price"][2] == 0.1, frame["tiny"][0] == 1e-30)


def main() -> None:
    for which in range(3):
        try:
            show(which)
        except ValueError as error:
            print(error.message)
        except OSError as error:
            print(error)
"#;

/// The rows of `decimals.parquet` as Baryon reads them. Each is the float Python's
/// `float(Decimal(...))` gives, the closest one, but for the third and fourth of `huge`,
/// 38 digits, where the closest ends in `69` and this is the float before it.
const ROWS: &str = "\
price,price_gap,huge,tiny,whole
189.5,1.25,1.0,1e-30,0.0
-0.01,,-1.0,-1e-30,1.0
0.1,-2.5,1.2345678901234567e+27,0.5,-1.0
1.2345678901234568e+16,,-1.2345678901234567e+27,0.12345678901234568,1e+38
0.0,0.3,1e-10,100000000.0,-1e+38
-189.5,,1.8446744073709552e+19,0.0,9007199254740992.0
";

/// What the program prints for `decimals.parquet`.
const PRINTED: &str = "decimals.parquet: the column 'price' holds decimals, which only a \
                       column of f64 reads, rounded\n\
                       1.25 True 0.3\n\
                       True True True\n";

/// A decimal stored as bytes comes back as a float: short ones as the closest float,
/// negative ones, ones past 64 bits and ones with 30 digits after the point included, and a
/// missing one as `None`, or NaN where the field has no `None`. A field that is not an
/// `f64` is a `ValueError`. The same columns stored in `DELTA_BYTE_ARRAY`, which pyarrow
/// writes when asked, read the same.
#[test]
fn decimals_stored_as_bytes_are_read_as_floats() {
    let directory = package("frame_parquet_decimals", &[("main.byn", PROGRAM)]).unwrap();
    let file = fs::read(Path::new(FIXTURES).join("decimals.parquet")).unwrap();
    fs::write(directory.join("decimals.parquet"), file).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stderr), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
    let read = fs::read_to_string(directory.join("read.csv")).unwrap();
    assert_eq!(read, ROWS);
    // The same columns as pyarrow writes them when asked for `DELTA_BYTE_ARRAY`.
    let delta = fs::read(Path::new(FIXTURES).join("decimals_delta.parquet")).unwrap();
    fs::write(directory.join("decimals.parquet"), delta).unwrap();
    fs::remove_file(directory.join("read.csv")).unwrap();
    let ran = Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stderr), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
    let read = fs::read_to_string(directory.join("read.csv")).unwrap();
    assert_eq!(read, ROWS);
}

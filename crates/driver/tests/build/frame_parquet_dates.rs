//! `read_parquet` reads a date, a timestamp and a decimal as the numbers the file holds
//! (roadmap 3.14.6.3), built and run on `dates.parquet`, which polars wrote.

use super::{baryon_build, package};
use std::fs;
use std::path::Path;
use std::process::Command;

/// The directory of the Parquet files.
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/parquet");

/// Reads every column of `dates.parquet` a field type takes and writes them as CSV, then
/// reads each kind of column into a field of a type that does not take it, and a decimal
/// stored as bytes into a whole number, and a time, which no type takes, printing each error.
const PROGRAM: &str = r#"
class Row(Struct):
    day: i32
    day_gap: i32 | None
    ms: i64
    us: i64
    ns: i64
    us_gap: i64 | None
    zone: i64
    small: f64
    money: f64
    money_gap: f64 | None
    units: f64


class DayWide(Struct):
    day: i64


class DayUnsigned(Struct):
    day: u64


class StampNarrow(Struct):
    us: i32


class MoneyWhole(Struct):
    money: i64


class SmallSingle(Struct):
    small: f32


class Huge(Struct):
    huge: i64


class Clock(Struct):
    clock: i64


class Gap(Struct):
    day_gap: i32


def show(which: int) -> Raises[None, OSError | ValueError]:
    if which == 0:
        wide: DataFrame[DayWide] = DataFrame.read_parquet("dates.parquet")
    elif which == 1:
        unsigned: DataFrame[DayUnsigned] = DataFrame.read_parquet("dates.parquet")
    elif which == 2:
        narrow: DataFrame[StampNarrow] = DataFrame.read_parquet("dates.parquet")
    elif which == 3:
        whole: DataFrame[MoneyWhole] = DataFrame.read_parquet("dates.parquet")
    elif which == 4:
        single: DataFrame[SmallSingle] = DataFrame.read_parquet("dates.parquet")
    elif which == 5:
        huge: DataFrame[Huge] = DataFrame.read_parquet("dates.parquet")
    elif which == 6:
        clock: DataFrame[Clock] = DataFrame.read_parquet("dates.parquet")
    elif which == 7:
        gap: DataFrame[Gap] = DataFrame.read_parquet("dates.parquet")
    else:
        frame: DataFrame[Row] = DataFrame.read_parquet("dates.parquet")
        frame.to_csv("read.csv")
        print(frame["money"][2] == 0.1, frame["money"][4] == 0.3, frame["small"][3] == 99999.99)


def main() -> None:
    for which in range(9):
        try:
            show(which)
        except ValueError as error:
            print(error.message)
        except OSError as error:
            print(error)
"#;

/// The rows of `dates.parquet` as Baryon reads them: days since 1970-01-01, each
/// timestamp's count in the unit of its column, and each decimal as a float. polars reads
/// this text back as the table it gets by casting the file's columns to those types.
const ROWS: &str = "\
day,day_gap,ms,us,ns,us_gap,zone,small,money,money_gap,units
0,20455,0,0,0,1767323045000000,1767323045000000,1.25,1.25,1.25,1.0
20455,,1767323045678,1767323045678901,1767323045678901000,,1767323045000000,-2.5,-2.5,,-2.0
-1,-1,-1,-1,-1000,,1767323045000000,0.0,0.1,0.1,0.0
-719162,,-62135596800000,-62135596800000000,-8520336000000000000,-1000000,1767323045000000,\
99999.99,12345678.9,,1.2345678901234568e+17
2932896,11016,253402300799000,253402300799000000,7289654399000000000,951782400000000,\
1767323045000000,-99999.99,0.3,-0.01,7.0
";

/// A date comes back as days in an `i32`, a timestamp as the file's count in an `i64` and a
/// decimal stored as a whole number as the closest `f64`, missing values included; each is a
/// `ValueError` for a field of any other type, a decimal stored as bytes included, as is a
/// time. `frame_parquet_decimals.rs` reads decimals stored as bytes.
#[test]
fn dates_timestamps_and_decimals_are_read_as_numbers() {
    let directory = package("frame_parquet_dates", &[("main.byn", PROGRAM)]).unwrap();
    let file = fs::read(Path::new(FIXTURES).join("dates.parquet")).unwrap();
    fs::write(directory.join("dates.parquet"), file).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stderr), "");
    let day = "dates, which only a column of i32 reads, as days since 1970-01-01";
    let unread = "a time, a decimal of more than 38 digits or another kind of value that is not \
                  read yet";
    let expected = format!(
        "dates.parquet: the column 'day' holds {day}\n\
         dates.parquet: the column 'day' holds {day}\n\
         dates.parquet: the column 'us' holds timestamps, which only a column of i64 reads, \
         as the file's own count\n\
         dates.parquet: the column 'money' holds decimals, which only a column of f64 reads, \
         rounded\n\
         dates.parquet: the column 'small' holds decimals, which only a column of f64 reads, \
         rounded\n\
         dates.parquet: the column 'huge' holds decimals, which only a column of f64 reads, \
         rounded\n\
         dates.parquet: the column 'clock' holds {unread}\n\
         dates.parquet: column 'day_gap', row 2: the value is missing, and the column's type \
         has no None\n\
         True True True\n"
    );
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    let read = fs::read_to_string(directory.join("read.csv")).unwrap();
    assert_eq!(read, ROWS);
}

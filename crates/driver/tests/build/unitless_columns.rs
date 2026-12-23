//! Quantities without a unit in `AstroPy`'s ECSV files (issue #2523). `AstroPy` leaves the unit
//! `u.dimensionless_unscaled` out of a column's own line and names it in the header's
//! `__serialized_columns__` alone; the README of `tests/fixtures/ecsv_tables` says more.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// The file `AstroPy` wrote.
const FILE: &str = include_str!("../fixtures/ecsv_tables/unitless.ecsv");

/// Reads the columns as quantities, in another unit and as plain numbers, writes them and reads
/// them again. The plain column stays without a unit.
const PROGRAM: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Row(Struct):
    ratio: Quantity[u.dimensionless_unscaled]
    faint: Quantity[f32, u.dimensionless_unscaled]
    gap: Quantity[u.dimensionless_unscaled]
    share: Quantity[u.dimensionless_unscaled]


class Percent(Struct):
    ratio: Quantity[u.percent]


class Numbers(Struct):
    ratio: f64
    gap: f64 | None
    plain: f64


class Wrong(Struct):
    plain: Quantity[u.dimensionless_unscaled]


def main() -> Raises[None, OSError | ValueError]:
    print(Table.info("unitless.ecsv").struct("Row"))
    rows: DataFrame[Row] = Table.read("unitless.ecsv")
    print(rows)
    Table.write(rows, "again.ecsv")
    again: DataFrame[Row] = Table.read("again.ecsv")
    print(again.ratio.sum(), again.faint.sum())
    percent: DataFrame[Percent] = Table.read("unitless.ecsv")
    print(percent.ratio)
    numbers: DataFrame[Numbers] = Table.read("unitless.ecsv")
    print(numbers)
    try:
        wrong: DataFrame[Wrong] = Table.read("unitless.ecsv")
        print(wrong)
    except ValueError as error:
        print(error.message)
"#;

#[test]
fn quantities_without_a_unit_are_read() -> io::Result<()> {
    let directory = package("tables-unitless", &[("main.byn", PROGRAM)])?;
    fs::write(directory.join("unitless.ecsv"), FILE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(stderr(&run), "");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        r#"class Row(Struct):
    ratio: Quantity[u.dimensionless_unscaled]
    faint: Quantity[f32, u.dimensionless_unscaled]
    gap: Quantity[u.dimensionless_unscaled]
    share: Quantity[u.percent]
    plain: f64


table: DataFrame[Row] = Table.read("unitless.ecsv")
   ratio  faint  gap  share
0    0.5   0.25  NaN   0.25
1    2.0   4.00  3.0   0.50
2.5 4.25
[ 50. 200.] %
   ratio   gap  plain
0    0.5  <NA>    1.5
1    2.0   3.0    2.5
unitless.ecsv: the column 'plain' has no unit, and its field is a dimensionless quantity; declare the field as a plain number to read it
"#
    );
    Ok(())
}

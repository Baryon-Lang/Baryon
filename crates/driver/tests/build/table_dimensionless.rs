//! Columns of plain numbers that `AstroPy` holds as a `Quantity` in the unit `''`, read by
//! `Table.read` and named by `Table.info` in each format (roadmap 1.9.1440).
//!
//! The files are those of `tests/fixtures/dimensionless`, which `generate.py` there wrote.

use super::time_columns::run;
use std::io;

/// Reads one table in three formats into its own units, into other units and into plain floats, and
/// prints the fields that `Table.info` gives its columns.
const PROGRAM: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Same(Struct):
    ratio: Quantity[u.dimensionless_unscaled]
    share: Quantity[u.percent]
    bright: Quantity[u.mag]
    number: f64
    single: Quantity[f32, u.dimensionless_unscaled]


class Other(Struct):
    ratio: Quantity[u.percent]
    share: Quantity[u.dimensionless_unscaled]


class Plain(Struct):
    ratio: f64
    single: f32


class Wrong(Struct):
    number: Quantity[u.percent]


def main() -> Raises[None, OSError | ValueError]:
    for path in ["ratios.ecsv", "ratios.fits", "ratios.vot"]:
        print(path)
        for field in Table.info(path).fields:
            print(field)
        same: DataFrame[Same] = Table.read(path)
        print(same)
        other: DataFrame[Other] = Table.read(path)
        print(other.ratio, other.share)
        plain: DataFrame[Plain] = Table.read(path)
        print(plain.ratio, plain.single)
        try:
            wrong: DataFrame[Wrong] = Table.read(path)
            print(len(wrong))
        except ValueError as error:
            print(error.message)
"#;

/// Every format gives the columns `AstroPy` reads back, and `Table.info` the struct that reads them:
/// a FITS card cannot say percent, so there `share` is in units of `10**-2`. A column without any
/// unit is still not a quantity.
#[test]
fn dimensionless_columns_are_read_in_every_format() -> io::Result<()> {
    let files = [
        "dimensionless/ratios.ecsv",
        "dimensionless/ratios.fits",
        "dimensionless/ratios.vot",
    ];
    let (printed, _) = run("table_dimensionless", PROGRAM, &files, &[])?;
    let mut expected = String::new();
    for (path, share) in [
        ("ratios.ecsv", "u.percent"),
        ("ratios.fits", "u.dimensionless_unscaled"),
        ("ratios.vot", "u.percent"),
    ] {
        expected.push_str(&EXPECTED.replace("PATH", path).replace("SHARE", share));
    }
    assert_eq!(printed, expected);
    Ok(())
}

/// What [`PROGRAM`] prints for the file `PATH`, whose column `share` is in `SHARE`.
const EXPECTED: &str = "\
PATH
Quantity[u.dimensionless_unscaled]
Quantity[SHARE]
Quantity[u.mag]
f64
Quantity[f32, u.dimensionless_unscaled]
   ratio  share  bright  number  single
              %     mag               \x20
0    1.0   10.0     1.0     3.0     1.5
1    2.0   20.0     2.0     4.0     2.5
[100. 200.] % [0.1 0.2]
[1. 2.] [1.5 2.5]
PATH: the column 'number' has no unit, and its field is a quantity in '%'; \
declare the field as a plain number to read it
";

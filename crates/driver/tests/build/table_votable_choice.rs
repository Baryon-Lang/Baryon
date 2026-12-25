//! `Table.read(path, table_id=...)` and `Table.info(path, table_id=...)`: one table of a `VOTable`
//! that holds several (roadmap 4.2.6.24).
//!
//! `several.vot` of `tests/fixtures/votable` is `AstroPy` 8.0.3's, whose `Table.read` gives the same
//! rows for each of the choices here.

use super::time_columns::run;
use std::io;

/// Reads each table of a file by its number and by its name, then asks for tables that are not
/// there and for a table of files that do not hold several.
const CHOICES: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Source(Struct):
    id: int
    wide: Quantity[u.arcmin]


def refused(name: str, number: int, path: str) -> Raises[None, OSError]:
    """Prints what is wrong with the choice `name`, and with `number`."""
    try:
        rows: DataFrame[Source] = Table.read(path, table_id=name)
        print(len(rows))
    except ValueError as error:
        print(error.message)
    try:
        print(Table.info(path, table_id=number).rows)
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, OSError | ValueError]:
    for number in range(3):
        rows: DataFrame[Source] = Table.read("several.vot", table_id=number)
        print(rows.id, rows.wide.to(u.arcsec), Table.info("several.vot", table_id=number).units)
    for name in ["stars", "middle", "far"]:
        chosen: DataFrame[Source] = Table.read("several.vot", format="votable", table_id=name)
        print(name, chosen.id, Table.info("several.vot", table_id=name).meta)
    try:
        rows: DataFrame[Source] = Table.read("several.vot")
        print(len(rows))
    except ValueError as error:
        print(error.message)
    refused("moons", 3, "several.vot")
    refused("", -1, "several.vot")
    single: DataFrame[Source] = DataFrame([Source(7, 1.5 * u.arcmin)])
    Table.write(single, "one.vot")
    Table.write(single, "one.ecsv")
    again: DataFrame[Source] = Table.read("one.vot", table_id=0)
    print(again.id)
    refused("stars", 1, "one.vot")
    refused("stars", 0, "one.ecsv")
"#;

/// What [`CHOICES`] prints.
const CHOICES_PRINTED: &str = r"[30 31 32] [ 0. 30. 60.] arcsec ['', 'arcmin']
[20 21] [   0. 1800.] arcsec ['', 'deg']
[40 41 42 43] [0.  0.5 1.  1.5] arcsec ['', 'arcsec']
stars [30 31 32] {'ID': 'stars', 'name': 's'}
middle [20 21] {'name': 'middle'}
far [40 41 42 43] {'ID': 'far', 'name': 'f'}
several.vot: the file holds 3 tables; choose one with `table_id=`: 0 to 2, or 'stars', 'middle', 'far'
several.vot: no table is `table_id='moons'`; choose 0 to 2, or 'stars', 'middle', 'far'
several.vot: no table is `table_id=3`; choose 0 to 2, or 'stars', 'middle', 'far'
several.vot: `table_id=` is the `ID` of a table or its number, from 0
several.vot: `table_id=` is the `ID` of a table or its number, from 0
[7]
one.vot: no table is `table_id='stars'`; choose 0
one.vot: no table is `table_id=1`; choose 0
one.ecsv: `table_id=` chooses a table of a VOTable
one.ecsv: `table_id=` chooses a table of a VOTable
";

/// Every form of `table_id=` reads the table that `AstroPy` reads, and any other is an error.
#[test]
fn a_table_of_a_votable_is_chosen_by_name_or_number() -> io::Result<()> {
    let (printed, _) = run("votable-choice", CHOICES, &["votable/several.vot"], &[])?;
    assert_eq!(printed, CHOICES_PRINTED);
    Ok(())
}

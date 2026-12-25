//! Plain CSV files, read and written by `Table` of `astrobaryon.table` for columns without units
//! (roadmap 4.2.6.22, decision 0100, rule 4).

use super::time_columns::run;
use std::io;

/// Reads a CSV file with the forms spreadsheets write, writes it again, and prints the message for
/// each file and each column that a CSV file cannot serve.
const PLAIN: &str = r##"
import astrobaryon.units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Star(Struct):
    name: str
    mag: f64
    n: i64 | None
    good: bool
    note: str | None


class Far(Struct):
    name: str
    mag: Quantity[u.mag]


class When(Struct):
    mag: Time


def main() -> Raises[None, OSError | ValueError]:
    with open("survey.csv", "w") as file:
        # The mark spreadsheets begin a file with, line ends of two bytes, a blank line, a name that
        # starts with `#`, spaces around fields and a comma, a quote and a line end inside them.
        file.write("\ufeffname,mag,n,good,note\r\n#1, 5.5 ,3,True,\"a, b\"\r\n\r\n")
        file.write("\"q\"\"u\",nan,,False,\r\nthree,-1e3,-4,True,\"two\nlines \"\r\n")
    with open("really.csv", "w") as file:
        file.write("# %ECSV 1.0\n# ---\n# datatype:\n# - {name: a, datatype: int64}\na\n1\n")
    with open("empty.csv", "w") as file:
        file.write("\n")
    with open("ragged.csv", "w") as file:
        file.write("name,mag,n,good,note\na,1.0\n")
    with open("wrong.csv", "w") as file:
        file.write("name,mag,n,good,note\na,bright,1,True,\n")
    info = Table.info("survey.csv")
    print(info)
    print(info.struct("Star"))
    stars: DataFrame[Star] = Table.read("survey.csv")
    print(stars)
    Table.write(stars, "out.csv", overwrite=True)
    with open("out.csv") as file:
        print(file.read())
    again: DataFrame[Star] = Table.read("out.csv", format="ascii.csv")
    assert again.equals(stars)
    try:
        far: DataFrame[Far] = Table.read("survey.csv")
    except ValueError as error:
        print(error.message)
    try:
        when: DataFrame[When] = Table.read("survey.csv")
    except ValueError as error:
        print(error.message)
    for path in ["really.csv", "empty.csv", "ragged.csv", "wrong.csv"]:
        try:
            other: DataFrame[Star] = Table.read(path)
        except ValueError as error:
            print(error.message)
    withs: DataFrame[Far] = DataFrame({"name": Array(["a"]), "mag": Array([1.0]) * u.mag})
    try:
        Table.write(withs, "no.csv")
    except ValueError as error:
        print(error.message)
    try:
        Table.write(stars, "out.csv")
    except OSError as error:
        print(error)
"##;

/// What [`PLAIN`] prints.
const PLAIN_PRINTED: &str = r#"survey.csv: 3 rows, 5 columns
name  type     missing
name  string
mag   float64
n     int64    1
good  bool
note  string   1
class Star(Struct):
    name: str
    mag: f64
    n: i64 | None
    good: bool
    note: str | None


table: DataFrame[Star] = Table.read("survey.csv")
    name     mag     n   good         note
0     #1     5.5     3   True         a, b
1    q"u     NaN  <NA>  False         <NA>
2  three -1000.0    -4   True  two\nlines 
name,mag,n,good,note
#1,5.5,3,True,"a, b"
"q""u",nan,,False,
three,-1000.0,-4,True,"two
lines "

survey.csv: the column 'mag' has no unit, and its field is a quantity in 'mag'; declare the field as a plain number to read it
survey.csv: the column 'mag' holds plain cells, not times; read it as that type and make a `Time` of it
really.csv: this is an ECSV file, whose header says more than a CSV file's; read it with `format="ecsv"`
empty.csv: the file has no line of names
ragged.csv: row 1 has 2 fields, and the table has 5 columns
column 'mag', row 1: could not read 'bright' as f64
no.csv: the column 'mag' has the unit 'mag', which a CSV file cannot say; write an .ecsv file, or a plain column
File out.csv already exists. If you mean to replace it then use the argument "overwrite=True".
"#;

/// The bytes [`PLAIN`] writes, which `AstroPy` 8.0.3 reads as the same values.
const PLAIN_WRITTEN: &str = r#"name,mag,n,good,note
#1,5.5,3,True,"a, b"
"q""u",nan,,False,
three,-1000.0,-4,True,"two
lines "
"#;

/// A plain CSV file reads and writes, and a unit, a time and an ECSV header are refused.
#[test]
fn a_table_reads_and_writes_plain_csv() -> io::Result<()> {
    let (printed, written) = run("table_plain_csv", PLAIN, &[], &["out.csv"])?;
    assert_eq!(printed, PLAIN_PRINTED);
    assert_eq!(written, [PLAIN_WRITTEN.as_bytes()]);
    Ok(())
}

/// `Table.info` calls a column of names such as `12_3` text, as `AstroPy` does, where Python's
/// `int` and `float` would take them as numbers that `Table.read` then refuses.
#[test]
fn cells_with_underscores_are_text() -> io::Result<()> {
    let program = r#"
from astrobaryon.table import Table


def main() -> Raises[None, OSError | ValueError]:
    with open("names.csv", "w") as out:
        out.write("name,mixed,real,n\n12_3,1,1_0.5,4\n1_000,2_0,2.5,5\n")
    print(Table.info("names.csv"))
"#;
    let (printed, _) = run("table_csv_underscores", program, &[], &[])?;
    let columns: Vec<Vec<&str>> = printed
        .lines()
        .skip(2)
        .take(4)
        .map(|line| line.split_whitespace().collect())
        .collect();
    let expected = [
        ["name", "string"],
        ["mixed", "string"],
        ["real", "string"],
        ["n", "int64"],
    ];
    assert_eq!(columns, expected);
    Ok(())
}

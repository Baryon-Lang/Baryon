//! Plain files whose fields spaces and tabs separate, read and written by `Table` of
//! `astrobaryon.table` for columns without units (roadmap 4.2.6.31, decision 0100, rule 4).

use super::time_columns::run;
use std::io;

/// Reads the layouts that `format=` names, and prints the message for each file that does not have
/// the one asked for.
const READING: &str = r##"
from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    name: str
    mag: f64 | None


class Numbered(Struct):
    col1: str
    col2: f64


class Far(Struct):
    name: str
    mag: Quantity[u.mag]


def shown(text: str, format: str) -> Raises[None, OSError]:
    with open("table.txt", "w") as out:
        out.write(text)
    try:
        stars: DataFrame[Star] = Table.read("table.txt", format=format)
        print(stars)
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, OSError | ValueError]:
    shown("name\tmag\r\n\"M\t1\"   2\r\n\n# note \" x\n5'\t\"\"\n\t3\" 4\n", "ascii")
    shown("# A catalogue of stars\n#name   mag # x\n\n# name\tmag\nx 1\n# y 1\ny 2\n", "ascii")
    shown("# name mag\n", "ascii.commented_header")
    shown("a 1\nb 2\n", "ascii")
    shown("a 1\nb 2\n", "ascii.basic")
    shown("a 1\nb 2\n", "ascii.commented_header")
    shown("\n", "ascii.basic")
    shown("name,mag\na,2\n", "ascii")
    shown("# %ECSV 1.0\n# ---\n# datatype:\n# - {name: a, datatype: int64}\na\n1\n", "ascii")
    shown("name mag\nM 1 2\n", "ascii")
    shown("name mag\nM faint\n", "ascii")
    with open("table.txt", "w") as out:
        out.write("a 1\nb 2\n")
    numbered: DataFrame[Numbered] = Table.read("table.txt", format="ascii.no_header")
    print(numbered)
    print(Table.info("table.txt", format="ascii.no_header").struct("Numbered"))
    far: DataFrame[Far] = DataFrame({"name": Array(["a"]), "mag": Array([1.0]) * u.mag})
    try:
        Table.write(far, "far.txt", format="ascii")
    except ValueError as error:
        print(error.message)
"##;

/// What [`READING`] prints.
const READING_PRINTED: &str = r#"   name   mag
0  M\t1   2.0
1    5'  <NA>
2    3"   4.0
  name  mag
0    x  1.0
1    y  2.0
Empty DataFrame
Columns: [name, mag]
Index: []
table.txt: no line that starts with '#' has as many names as a row has fields, 2; `format="ascii.no_header"` calls them col1, col2 and so on
table.txt: the table has no column 'name'; it has a, 1
table.txt: no line that starts with '#' has as many names as a row has fields, 2; `format="ascii.no_header"` calls them col1, col2 and so on
table.txt: the file has no line of names
table.txt: commas separate the fields, not spaces; read it with `format="csv"`
table.txt: this is an ECSV file, whose header says more than a plain file's; read it with `format="ecsv"`
table.txt: row 1 has 3 fields, and the table has 2 columns
column 'mag', row 1: could not read 'faint' as f64
  col1  col2
0    a   1.0
1    b   2.0
class Numbered(Struct):
    col1: str
    col2: i64


table: DataFrame[Numbered] = Table.read("table.txt", format="ascii.no_header")
far.txt: the column 'mag' has the unit 'mag', which a plain file of text cannot say; write an .ecsv file, or a plain column
"#;

/// The layouts a table of text is read in, and what is said of the others.
#[test]
fn tables_split_by_spaces_and_tabs_are_read() -> io::Result<()> {
    let (printed, _) = run("table_spaced_read", READING, &[], &[])?;
    assert_eq!(printed, READING_PRINTED);
    Ok(())
}

/// Writes a frame in each layout and reads it back.
const WRITING: &str = r##"
from math import nan

from astrobaryon.table import Table


class Star(Struct):
    name: str
    mag: f64 | None
    n: i64
    ok: bool


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = DataFrame({
        "name": Array(["a_1", "b & c", "", "q\"t", "#x", "a\tb", " e", "f\"\tg"]),
        "mag": [1.5, 2.0, nan, None, 1e-20, 6.0, 7.0, 8.0],
        "n": Array([1, 2, 3, 4, 5, 6, 7, 8]),
        "ok": Array([True, False, True, False, True, False, True, False]),
    })
    for format in ["ascii", "ascii.basic", "ascii.commented_header"]:
        Table.write(stars, format + ".txt", format=format, columns={"name": "the\tname"})
        again: DataFrame[Star] = Table.read(
            format + ".txt", format=format, columns={"name": "the\tname"}
        )
        assert again.equals(stars)
    Table.write(stars, "ascii.no_header.txt", format="ascii.no_header")
    print(Table.info("ascii.no_header.txt", format="ascii.no_header"))
"##;

/// The rows [`WRITING`] writes. The first four are the bytes `AstroPy` 8.0.3 writes for the same
/// columns; it writes `#x` without quotes, and then skips that row when it reads the file, and
/// drops the space before `e`. It reads these rows as they are here.
const ROWS: &str = "a_1 1.5 1 True
\"b & c\" 2.0 2 False
\"\" nan 3 True
\"q\"\"t\" \"\" 4 False
\"#x\" 1e-20 5 True
\"a\tb\" 6.0 6 False
\" e\" 7.0 7 True
\"f\"\"\tg\" 8.0 8 False
";

/// A frame written in each layout has `AstroPy`'s bytes and reads back as it was.
#[test]
fn tables_split_by_spaces_are_written() -> io::Result<()> {
    let files = [
        "ascii.txt",
        "ascii.basic.txt",
        "ascii.commented_header.txt",
        "ascii.no_header.txt",
    ];
    let (printed, written) = run("table_spaced_write", WRITING, &[], &files)?;
    assert_eq!(
        printed,
        "ascii.no_header.txt: 8 rows, 4 columns\nname  type     missing\ncol1  string   1\n\
         col2  float64  1\ncol3  int64\ncol4  bool\n"
    );
    let names = "\"the\tname\" mag n ok\n";
    for (file, above) in written
        .iter()
        .zip([names, names, &format!("# {names}"), ""])
    {
        assert_eq!(String::from_utf8_lossy(file), format!("{above}{ROWS}"));
    }
    Ok(())
}

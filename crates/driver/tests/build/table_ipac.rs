//! Tables of text with columns at fixed places, IPAC's and `AstroPy`'s fixed-width forms, read and
//! written by `Table` of `astrobaryon.table` (roadmap 4.2.6.15, decision 0100, rule 4), as
//! `AstroPy` 8.0.3 reads and writes them.
//!
//! The files are those of `tests/fixtures/fixed_width`, which `generate.py` there wrote.

use super::time_columns::{fixture, run};
use std::{fs, io};

/// Reads one table in each format and writes it again, then prints what `Table.info` says.
const FORMATS: &str = r#"
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    name: str
    ra: Quantity[u.deg]
    flux: Quantity[f32, u.erg / u.Angstrom / u.s / u.cm ** 2]
    pm: Quantity[u.mas / u.yr]
    n: i64
    small: i8
    word: u16
    good: bool
    note: str | None
    count: i32 | None
    x: f64 | None


class Plain(Struct):
    name: str
    ra: f64
    flux: f32
    pm: f64
    n: i64
    small: i8
    word: u16
    good: bool
    note: str | None
    count: i32 | None
    x: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = Table.read("stars.tbl", format="ascii.ipac")
    Table.write(stars, "stars-written.tbl", format="ascii.ipac")
    Table.write(stars[0:0], "empty-written.tbl", format="ipac")
    empty: DataFrame[Star] = Table.read("empty-written.tbl", format="ipac")
    print(len(empty))
    print(stars[["name", "ra", "flux", "pm", "n"]])
    print(stars[["small", "word", "good", "note", "count", "x"]])
    bars: DataFrame[Plain] = Table.read("stars.bars", format="ascii.fixed_width")
    Table.write(bars, "bars-written", format="ascii.fixed_width")
    dashes: DataFrame[Plain] = Table.read("stars.dashes", format="ascii.fixed_width_two_line")
    Table.write(dashes, "dashes-written", format="ascii.fixed_width_two_line")
    plain: DataFrame[Plain] = Table.read("stars.plain", format="ascii.fixed_width_no_header", columns={
        "name": "col1", "ra": "col2", "flux": "col3", "pm": "col4", "n": "col5", "small": "col6",
        "word": "col7", "good": "col8", "note": "col9", "count": "col10", "x": "col11",
    })
    Table.write(plain, "plain-written", format="ascii.fixed_width_no_header")
    print(Table.info("stars.tbl", format="ascii.ipac"))
    print(Table.info("stars.bars", format="ascii.fixed_width"))
    print(Table.info("stars.plain", format="ascii.fixed_width_no_header").struct("Star"))
"#;

/// What [`FORMATS`] prints.
const FORMATS_PRINTED: &str = r#"0
         name            ra  ...        pm                    n
                        deg  ...  mas / yr                     
0        Vega  2.792347e+02  ...       1.5                    1
1  it's a "b"  1.000000e-20  ...       NaN -9223372036854775808
2    Wolf 359 -0.000000e+00  ...       inf  9223372036854775807

[3 rows x 5 columns]
   small   word   good   note  count     x
0      1      0   True      a   <NA>   1.0
1   -128  65535  False   <NA>      2  <NA>
2    127      1   True  naïve      3   2.5
stars.tbl: 3 rows, 11 columns
name   type     unit                    missing
name   string
ra     float64  deg
flux   float64  erg / (Angstrom s cm2)
pm     float64  mas / yr
n      int64
small  int64
word   int64
good   string
note   string                           1
count  int64                            1
x      float64                          1
stars.bars: 3 rows, 11 columns
name   type     missing
name   string
ra     float64
flux   float64
pm     float64
n      int64
small  int64
word   int64
good   string
note   string   1
count  int64    1
x      float64  1
class Star(Struct):
    col1: str
    col2: f64
    col3: f64
    col4: f64
    col5: i64
    col6: i64
    col7: i64
    col8: str
    col9: str | None
    col10: i64 | None
    col11: f64 | None


table: DataFrame[Star] = Table.read("stars.plain", format="ascii.fixed_width_no_header")
"#;

/// Every format gives the values and the bytes that `AstroPy` gives.
#[test]
fn tables_of_text_are_written_as_astropy_writes_them() -> io::Result<()> {
    let files = ["stars.tbl", "stars.bars", "stars.dashes", "stars.plain"];
    let paths = files.map(|name| format!("fixed_width/{name}"));
    let paths = paths.each_ref().map(String::as_str);
    let kept = [
        "stars-written.tbl",
        "bars-written",
        "dashes-written",
        "plain-written",
        "empty-written.tbl",
    ];
    let (printed, written) = run("text-formats", FORMATS, &paths, &kept)?;
    assert_eq!(printed, FORMATS_PRINTED);
    let expected = [&files[..], &["empty.tbl"]].concat();
    for (name, bytes) in expected.iter().zip(&written) {
        let expected = fs::read_to_string(fixture(&format!("fixed_width/{name}")))?;
        assert_eq!(String::from_utf8_lossy(bytes), expected, "{name}");
    }
    Ok(())
}

/// Reads a table as an archive serves it, with notes, cut types and texts for missing values.
const ARCHIVE: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    name: str | None
    ra: Quantity[u.arcmin]
    dec: Quantity[u.deg]
    K: Quantity[f32, u.mag]
    err: Quantity[u.mag]
    n: i16 | None
    when: str | None
    ratio: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = Table.read("archive.tbl", format="ipac", columns={"K": "Kmag"})
    print(stars)
    info = Table.info("archive.tbl", format="ipac")
    print(info)
    print(info.struct("Star"))
    for note in info.meta:
        print(note, "|", info.meta[note])
"#;

/// What [`ARCHIVE`] prints.
const ARCHIVE_PRINTED: &str = r#"          name       ra      dec      K   err     n        when   ratio
                 arcmin      deg    mag   mag                          
0  Véga à côté  16753.8  38.7837   0.03  0.02     7  2025-01-02  0.0015
1      b Per A   4750.2 -45.9980    NaN   NaN  <NA>        <NA>    <NA>
2         <NA>    -30.0   7.0000  10.00  0.50    12    2025-1-3     NaN
archive.tbl: 3 rows, 8 columns
name   type     unit   missing
name   string          1
ra     float64  deg
dec    float64  deg
Kmag   float64  mag    1
err    float64  mag    1
n      int64           1
when   string   y-m-d  1
ratio  float64         1
class Star(Struct):
    name: str | None
    ra: Quantity[u.deg]
    dec: Quantity[u.deg]
    Kmag: Quantity[u.mag]
    err: Quantity[u.mag]
    n: i64 | None
    when: str | None
    ratio: f64 | None


table: DataFrame[Star] = Table.read("archive.tbl", format="ipac")
fixlen | T
RowsRetrieved | 3
ORIGIN | IPAC Infrared Science Archive
SQL | SELECT name, ra FROM made_up
radius | 2.5E+00
comments | [Written for a test; the stars are made up, é is a letter of two bytes]
"#;

/// An archive's table gives `AstroPy`'s values, and its notes.
#[test]
fn an_ipac_table_reads_as_astropy_reads_it() -> io::Result<()> {
    let (printed, _) = run("text-archive", ARCHIVE, &["fixed_width/archive.tbl"], &[])?;
    assert_eq!(printed, ARCHIVE_PRINTED);
    Ok(())
}

/// Files that are not what their format says, and frames that a file would not give back.
const REFUSED: &str = r##"
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Number(Struct):
    x: f64


class Length(Struct):
    x: Quantity[u.m]


class Text(Struct):
    x: str


class Moment(Struct):
    x: Time


def attempt(text: str, format: str) -> Raises[None, OSError]:
    """Reads a file of `text` as numbers, and prints them or what is wrong."""
    Path("x.txt").write_text(text)
    try:
        rows: DataFrame[Number] = Table.read("x.txt", format=format)
        print("read", rows.x)
    except ValueError as error:
        print(error.message)


def write(text: str, name: str, format: str) -> Raises[None, OSError]:
    """Writes a frame of one `text` in a column called `name`, and prints what is wrong."""
    try:
        frame = DataFrame([Text(text.copy())])
        Table.write(frame, "y.txt", format=format, columns={"x": name}, overwrite=True)
        print("wrote", name)
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, OSError | ValueError]:
    ipac = "ascii.ipac"
    bars = "ascii.fixed_width"
    dashes = "ascii.fixed_width_two_line"
    plain = "ascii.fixed_width_no_header"
    attempt("|x  |\n 1.5\r\n\r\n 2.5\r\n", ipac)
    attempt("\\\n|  x|\n| double|\n 12 \n", ipac)
    attempt("|  x|\n|  d|\n  12\n1.5\n", ipac)
    attempt("|  x|\n  1234\n", ipac)
    attempt("|  x|  y|\n|  d|\n 12\n", ipac)
    attempt("|  x|\n|  d\n 12\n", ipac)
    attempt("|x|\n|q|\n 1\n", ipac)
    attempt("|x|\n|d|\n|m|\n 1\n", ipac)
    attempt("|x|\n|d|\n|furlongs|\n 1\n", ipac)
    attempt("|x|\n|d|\n||\n||\n||\n 1\n", ipac)
    attempt("x\n1\n", ipac)
    attempt("|x|\n|c|\n 1\n", ipac)
    attempt("|x|x|\n 1 2\n", ipac)
    attempt("# a comment\n\n x  | y\n 1.5  2\n", bars)
    attempt("| x |\n| 1 | 2\n", bars)
    attempt("| x |\n| one |\n", bars)
    attempt("", bars)
    attempt("  x y\n--- -\n1.5 2\n", dashes)
    attempt("  x y\n--- =\n1.5 2\n", dashes)
    attempt("  x y\n--- -\n1.523\n", dashes)
    attempt("  x y\n\n", dashes)
    attempt("x\n--- -\n  1 2\n", dashes)
    attempt("||\n1\n", plain)
    attempt("|1|2|\n", plain)
    write("a|b", "x", bars)
    write("a|b", "x", plain)
    write("a|b", "a|b", bars)
    write("a\nb", "x", bars)
    write("null", "x", ipac)
    write("null", "x y", ipac)
    write("", "x", ipac)
    write("", "x", dashes)
    write("#1", "x", dashes)
    write("a", "#x", dashes)
    write("a", " x", bars)
    try:
        Table.write(DataFrame([Length(1.0 * u.m)]), "u.txt", format=bars)
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Text("a")])[0:0], "u.txt", format=plain)
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Moment(Time(2460000.5, format="jd"))]), "u.txt", format=ipac)
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Text("a")]), "z.txt.bz2", format=ipac)
    except OSError as error:
        print(error.strerror)
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Text("a")]), "x.txt", format=ipac)
    except OSError as error:
        print(error.strerror)
    try:
        lengths: DataFrame[Length] = Table.read("x.txt", format=plain, columns={"x": "col1"})
        print(lengths)
    except ValueError as error:
        print(error.message)
    print(Path("z.txt.bz2").exists())
    long = "|n|\n 99999999999999999999\n"
    Path("x.txt").write_text(long.replace("|n|", "|                   n|"))
    print(Table.info("x.txt", format=ipac).types)
    Path("x.txt").write_text(long.replace("|n|", "|                   n|") + " 1.5                 \n")
    print(Table.info("x.txt", format=ipac).types)
"##;

/// What [`REFUSED`] prints.
const REFUSED_PRINTED: &str = r#"read [1.5 2.5]
read [12.]
x.txt: row 2 has something outside the columns, before 'x', which would be lost
x.txt: row 1 has something outside the columns, after 'x', which would be lost
x.txt: line 2 of the header has 1 parts, and the table has 2 columns
x.txt: a line of the header does not end in a bar: |  d
x.txt: the column 'x' has the type 'q', which IPAC has not
x.txt: the column 'x' has the unit 'm', which its field would lose; declare the field as a `Quantity`
x.txt: the column 'x' has the unit 'furlongs', which Baryon does not know; give it a meaning with `def_unit`, and declare the field as a `Quantity` in that
x.txt: the header has 5 lines between bars, and IPAC has 4
x.txt: this is not an IPAC table: it has no names between bars
x.txt: the column 'x' holds string, which a field of float64 does not read
x.txt: the table has two columns 'x'
read [1.5]
x.txt: row 1 has something outside the columns, after 'x', which would be lost
x.txt: row 1 has something outside the columns, after 'x', which would be lost
x.txt: the file is empty, and a table's first line says where its columns are
read [1.5]
x.txt: the line under the names must hold one character alone, as in `---- ---`, which says where the columns are
x.txt: row 1 has something outside the columns, before 'y', which would be lost
x.txt: the line under the names must hold one character alone, as in `---- ---`, which says where the columns are
read [1.]
x.txt: the table's first line has no column between its bars
x.txt: the table has no column 'x'; it has col1, col2
wrote x
y.txt: the column 'x' has a text with a bar, which is what separates the columns of a file without a header
y.txt: a fixed-width file cannot have a column named 'a|b'; give it another with `columns=`
y.txt: the column 'x' has a text with the character 10, which a line of a table of text cannot hold
y.txt: the column 'x' has the text 'null', which an IPAC table writes for a missing value; write an ECSV file
y.txt: an IPAC table cannot have a column named 'x y': a name is up to 40 letters, digits and underscores; give it another with `columns=`
wrote x
y.txt: row 1 would be blank in this format, and be lost; write an ECSV file
y.txt: row 1 would be a comment in this format, and be lost; write an ECSV file
y.txt: the line of names would be a comment in this format, and be lost; write an ECSV file
y.txt: a fixed-width file cannot have a column named ' x'; give it another with `columns=`
u.txt: the column 'x' has the unit 'm', which a fixed-width file has no place for; write an IPAC or ECSV file, or its numbers alone, `frame.x.value`
u.txt: a file without a header cannot hold a table of no rows
u.txt: the column 'x' holds times, which `Table` reads and writes in ECSV, FITS and VOTable files, not in ascii.ipac files
a .bz2 file is not written; end the name in .gz, or leave .bz2 out
File x.txt already exists. If you mean to replace it then use the argument "overwrite=True".
x.txt: the column 'col1' has no unit, and its field is a quantity in 'm'; declare the field as a plain number to read it
False
['string']
['float64']
"#;

/// What a table of text would lose, on the way in or out, is an error that names it.
#[test]
fn a_table_of_text_that_would_lose_something_is_refused() -> io::Result<()> {
    let (printed, _) = run("text-refused", REFUSED, &[], &[])?;
    assert_eq!(printed, REFUSED_PRINTED);
    Ok(())
}

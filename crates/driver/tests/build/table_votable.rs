//! `VOTable` files read and written by `Table` of `astrobaryon.table` (roadmap 4.2.6.6, decision
//! 0100, rule 4), as `AstroPy` 8.0.3 reads and writes them.
//!
//! The files are those of `tests/fixtures/votable`, which `generate.py` there wrote.

use super::time_columns::{fixture, run};
use std::{fs, io};

/// Reads every column of `units.vot` in its own unit and writes the table again, then units and
/// columns that `AstroPy` does not write.
const UNITS: &str = r#"
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.table import Table


class Row(Struct):
    speed: Quantity[u.km / u.s]
    motion: Quantity[u.mas / u.yr]
    flux: Quantity[f32, u.erg / u.Angstrom / u.s / u.cm ** 2]
    wave: Quantity[u.micron]
    pressure: Quantity[u.bar]
    volume: Quantity[u.l]
    angle: Quantity[u.uas]
    ratio: Quantity[u.dimensionless_unscaled]
    count: Quantity[u.ct / u.s]
    mass: Quantity[u.solMass / u.yr]
    root: Quantity[u.Jy ** (1 / 2) / u.Hz ** (1 / 2)]
    far: Quantity[u.Mpc]
    energy: Quantity[u.MeV]
    force: Quantity[u.dyn]
    tone: Quantity[u.Ms]
    bright: Quantity[u.mag / u.arcsec ** 2]
    depth: Quantity[u.dm]
    light: Quantity[u.ph / u.pix]


class Other(Struct):
    a_b: Quantity[u.electron / u.s]
    c: Quantity[u.jupiterMass]
    d: Quantity[u.percent]
    a: Quantity[u.deg_C]
    note: str | None
    good: bool | None
    whole: i16 | None


def main() -> Raises[None, OSError | ValueError]:
    rows: DataFrame[Row] = Table.read("units.vot")
    Table.write(rows, "written.vot")
    Table.write(rows[0:0], "none", format="votable")
    none: DataFrame[Row] = Table.read("none", format="votable")
    print(len(none), rows.angle[0], rows.pressure[0], rows.depth[0])
    mass = 2.0 * u.jupiterMass
    part = 3.0 * u.percent
    warm = 4.0 * u.deg_C
    others = DataFrame([
        Other(1.5 * u.electron / u.s, mass, part, warm, " <é> ", None, 7),
        Other(1e-7 * u.electron / u.s, mass, part, warm, None, True, None),
    ])
    Table.write(others, "others.vot", columns={"a_b": "a \"b\"", "a": "a__b_"})
    print(Path("others.vot").read_text())
    again: DataFrame[Other] = Table.read("others.vot", columns={"a_b": "a \"b\"", "a": "a__b_"})
    print(again)
"#;

/// What [`UNITS`] prints.
const UNITS_PRINTED: &str = r#"0 6.1 uas 4.1 bar 16.1 dm
<?xml version="1.0" encoding="utf-8"?>
<!-- Produced with Baryon's astrobaryon.table -->
<VOTABLE version="1.4" xmlns="http://www.ivoa.net/xml/VOTable/v1.3" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:schemaLocation="http://www.ivoa.net/xml/VOTable/v1.3 http://www.ivoa.net/xml/VOTable/VOTable-1.4.xsd">
 <RESOURCE type="results">
  <TABLE>
   <FIELD ID="a__b_" datatype="double" name="a &quot;b&quot;" unit="'electron'.s**-1"/>
   <FIELD ID="c" datatype="double" name="c" unit="1.8981245973360505e+27kg"/>
   <FIELD ID="d" datatype="double" name="d" unit="'percent'"/>
   <FIELD ID="a__b__2" datatype="double" name="a__b_" unit="'deg_C'"/>
   <FIELD ID="note" arraysize="5" datatype="unicodeChar" name="note"/>
   <FIELD ID="good" datatype="bit" name="good"/>
   <FIELD ID="whole" datatype="short" name="whole"/>
   <DATA>
    <TABLEDATA>
     <TR>
      <TD>1.5</TD>
      <TD>2</TD>
      <TD>3</TD>
      <TD>4</TD>
      <TD> &lt;é&gt; </TD>
      <TD/>
      <TD>7</TD>
     </TR>
     <TR>
      <TD>1e-07</TD>
      <TD>2</TD>
      <TD>3</TD>
      <TD>4</TD>
      <TD/>
      <TD>1</TD>
      <TD/>
     </TR>
    </TABLEDATA>
   </DATA>
  </TABLE>
 </RESOURCE>
</VOTABLE>

            a_b            c    d      a  note  good  whole
   electron / s  jupiterMass    %  deg_C                   
0  1.500000e+00          2.0  3.0    4.0   <é>  <NA>      7
1  1.000000e-07          2.0  3.0    4.0  <NA>  True   <NA>
"#;

/// Every unit is written as `AstroPy` writes it, byte for byte, and a unit that it cannot write is
/// written in quotes, as the standard has it, with all the digits of its number.
#[test]
fn a_votable_is_written_as_astropy_writes_it() -> io::Result<()> {
    let files = ["votable/units.vot"];
    let (printed, written) = run("votable-units", UNITS, &files, &["written.vot"])?;
    assert_eq!(printed, UNITS_PRINTED);
    // The comment on the second and third lines names the program that wrote the file.
    let expected = fs::read_to_string(fixture("votable/units.vot"))?;
    let expected: Vec<&str> = expected.lines().skip(3).collect();
    let written = String::from_utf8_lossy(&written[0]);
    let written: Vec<&str> = written.lines().skip(2).collect();
    assert_eq!(written, expected);
    Ok(())
}

/// Reads one table held as text and as bytes, and one as an archive serves it.
const FILES: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table

logg: Final = def_unit("log(cm.s**-2)", 1.0 * u.dex)


class Star(Struct):
    name: str
    plx: Quantity[u.arcsec]
    color: f32
    id: i64 | None
    good: bool | None
    byte: u8
    short: i16
    int_: i32


class Source(Struct):
    source_id: i64
    ra: Quantity[u.rad]
    color: Quantity[f32, u.mag]
    visits: i32 | None
    pm: Quantity[u.mas / u.yr]
    rate: Quantity[u.electron / u.s]
    variable: bool | None
    note: str | None
    when: str
    gravity: Quantity[logg]
    flags: i16


class Named(Struct):
    col1: i64
    col4: f64


def main() -> Raises[None, OSError | ValueError]:
    for path in ["tabledata.vot", "binary.vot", "binary2.vot"]:
        stars: DataFrame[Star] = Table.read(path, columns={"color": "B-V", "int_": "int"})
        print(stars[["name", "color", "id", "good"]])
        print(stars.plx, stars.byte, stars.short, stars.int_)
    for path in ["archive.vot", "archive.vot.gz"]:
        table: DataFrame[Source] = Table.read(path, columns={"color": "B-V", "gravity": "logg"})
        print(table[["source_id", "ra", "color", "visits"]])
        print(table[["pm", "rate", "variable", "note"]])
        print(table[["when", "gravity", "flags"]])
    # The names AstroPy gives the columns, their `ID`s.
    named: DataFrame[Named] = Table.read("archive.vot")
    print(named)
    info = Table.info("archive.vot")
    print(info)
    print(info.struct("Source"))
    for note in info.meta:
        print(note, "|", info.meta[note])
    print(Table.info("binary2.vot"))
"#;

/// What [`FILES`] prints.
const FILES_PRINTED: &str = r#"       name  color                   id   good
0  Véga <&>    0.0  4611686018427387905   True
1              inf                 <NA>  False
2    it"s 𝛼    0.1                   -5   <NA>
[ 1.3023e-001          nan -1.5000e-303] arcsec [  1 255   0] [    -1 -32768  32767] [         -1 -2147483648  2147483647]
       name  color                   id   good
0  Véga <&>    0.0  4611686018427387905   True
1              inf                 <NA>  False
2    it"s 𝛼    0.1                   -5  False
[ 1.3023e-001          nan -1.5000e-303] arcsec [  1 255   0] [    -1 -32768  32767] [         -1 -2147483648  2147483647]
       name  color                   id   good
0  Véga <&>    0.0  4611686018427387905   True
1              inf                 <NA>  False
2    it"s 𝛼    0.1                   -5   <NA>
[ 1.3023e-001          nan -1.5000e-303] arcsec [  1 255   0] [    -1 -32768  32767] [         -1 -2147483648  2147483647]
             source_id        ra  color  visits
                             rad    mag        
0  5853498713190525696  3.794171   1.82    <NA>
1                   -1       NaN    NaN       7
2                    3  0.000017    NaN       8
         pm          rate  variable     note
   mas / yr  electron / s                   
0    1500.0           2.0      True  a<b & é
1       NaN           inf      <NA>     <NA>
2      -2.0          -inf     False  one two
       when        gravity  flags
             log(cm.s**-2)       
0  14:29:42            5.0     31
1                      NaN     -3
2     1:2:3            4.5      0
             source_id        ra  color  visits
                             rad    mag        
0  5853498713190525696  3.794171   1.82    <NA>
1                   -1       NaN    NaN       7
2                    3  0.000017    NaN       8
         pm          rate  variable     note
   mas / yr  electron / s                   
0    1500.0           2.0      True  a<b & é
1       NaN           inf      <NA>     <NA>
2      -2.0          -inf     False  one two
       when        gravity  flags
             log(cm.s**-2)       
0  14:29:42            5.0     31
1                      NaN     -3
2     1:2:3            4.5      0
                  col1  col4
0  5853498713190525696   NaN
1                   -1   7.0
2                    3   8.0
archive.vot: 3 rows, 12 columns
name       type         unit            missing  description
source_id  int64
ra         float64      deg             1        Right ascension
B-V        float32      mag             2
visits     int32                        1
pm         float64      mas.yr-1        1
rate       float64      electron.s**-1
variable   bool                         1
note       string                       1
when       string       h:m:s           1
logg       float32      log(cm.s**-2)   1
pair       float64 [2]
flags      int16
class Source(Struct):
    source_id: i64
    ra: Quantity[u.deg]
    B_V: Quantity[f32, u.mag]
    visits: i32 | None
    pm: Quantity[u.mas / u.yr]
    rate: Quantity[u.electron / u.s]
    variable: bool | None
    note: str | None
    when: str | None
    # "logg": float32, which `Table` does not read yet
    # "pair": float64 [2], which `Table` does not read yet
    flags: i16


table: DataFrame[Source] = Table.read("archive.vot", columns={"B_V": "B-V"})
COOSYS GAIADR3 | epoch=J2016.0 system=ICRS
TIMESYS T | refposition=BARYCENTER timeorigin=2455197.5 timescale=TCB
ID | stars
name | near
description | Stars & more
radius | 0.5 deg
binary2.vot: 3 rows, 9 columns
name   type         unit  missing
name   string             1
pair   float64 [2]
plx    float64      mas   1
B-V    float32
id     int64              1
good   bool               1
byte   uint8
short  int16
int    int32
"#;

/// Every form of the rows gives the same table, a compressed file too, with `AstroPy`'s values.
#[test]
fn a_votable_reads_as_astropy_reads_it() -> io::Result<()> {
    let files = [
        "tabledata.vot",
        "binary.vot",
        "binary2.vot",
        "archive.vot",
        "archive.vot.gz",
    ];
    let files = files.map(|name| format!("votable/{name}"));
    let files = files.each_ref().map(String::as_str);
    let (printed, _) = run("votable-files", FILES, &files, &[])?;
    assert_eq!(printed, FILES_PRINTED);
    Ok(())
}

/// Files that are cut short, hold something else, or say more than the frame would keep.
const REFUSED: &str = r#"
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Number(Struct):
    x: f64


class Text(Struct):
    x: str


class Length(Struct):
    x: Quantity[u.m]


class Moment(Struct):
    x: Time


class Wide(Struct):
    x: u16


def field(rest: str) -> str:
    """A `FIELD` called `x`."""
    return f"<FIELD name=\"x\" {rest}/>"


def number(rows: str) -> str:
    """A table of one column of `double`s and the text of its rows."""
    return field("datatype=\"double\"") + f"<DATA><TABLEDATA>{rows}</TABLEDATA></DATA>"


def stream(fields: str, form: str, rest: str) -> str:
    """A table with its rows in a `STREAM`."""
    return f"{fields}<DATA><{form}><STREAM {rest}</STREAM></{form}></DATA>"


def attempt(table: str) -> Raises[None, OSError]:
    """Reads a file with the table `table` as numbers, and prints what is wrong with it."""
    text = "<VOTABLE><RESOURCE><TABLE>" + table + "</TABLE></RESOURCE></VOTABLE>"
    whole(text)


def whole(text: str) -> Raises[None, OSError]:
    """`attempt` for the text of a whole file."""
    Path("x.vot").write_text(text)
    try:
        rows: DataFrame[Number] = Table.read("x.vot")
        print("read", rows.x)
    except ValueError as error:
        print(error.message)


def print_info() -> Raises[None, OSError]:
    """Prints how many rows the file has, or what is wrong with it."""
    try:
        print("info:", Table.info("x.vot").rows)
    except ValueError as error:
        print("info:", error.message)


def main() -> Raises[None, OSError | ValueError]:
    double = field("datatype=\"double\"")
    attempt(number("<TR><TD>1</TD></TR>"))
    attempt(number("<TR><TD>one</TD></TR>"))
    attempt(number("<TR><TD>1</TD><TD>2</TD></TR>"))
    attempt(number("<TR/>"))
    attempt(number("<TR><TH>1</TH></TR>"))
    attempt(number("<TR>1</TR>"))
    attempt(number("\n<TR><TD>1<b/></TD></TR>"))
    attempt(number("<TR><TD>1&#0;</TD></TR>"))
    attempt(number("") + "</TABLE><TABLE>")
    attempt("")
    attempt(double)
    attempt(field("datatype=\"decimal\""))
    attempt(field("datatype=\"double\" arraysize=\"2y\""))
    attempt(field("datatype=\"double\" arraysize=\"2x3\"") + "<DATA><TABLEDATA/></DATA>")
    attempt(field("datatype=\"double\" unit=\"log(cm.s**-2)\""))
    attempt(field("datatype=\"double\" unit=\"m\""))
    attempt(double + "<DATA><FITS><STREAM/></FITS></DATA>")
    attempt(stream(double, "BINARY", "href=\"rows.bin\">"))
    attempt(stream(double, "BINARY", "encoding=\"gzip\">"))
    attempt(stream(double, "BINARY", "encoding=\"base64\">P/gAAAAA"))
    attempt(stream(double, "BINARY", "encoding=\"base64\">\nP/gA\nAAAA AAA=\n"))
    texts = field("datatype=\"char\" arraysize=\"*\"")
    attempt(stream(texts, "BINARY2", "encoding=\"base64\">AP////8="))
    whole("<VOTABLE><RESOURCE><TABLE>" + number("<TR><TD>1</TD>"))
    refused = "<INFO name=\"QUERY_STATUS\" value=\"ERROR\">no such star</INFO>"
    whole(f"<VOTABLE><RESOURCE>{refused}</RESOURCE></VOTABLE>")
    # Files cut short after a `<`, then binary tables whose rows take no bytes, then absurd sizes.
    start = f"<VOTABLE><RESOURCE><TABLE>{double}<DATA><TABLEDATA>"
    whole(start + "<TR><TD>1<")
    whole(start + "<TR><TD>1</TD></TR></TABLEDATA><")
    attempt(stream("", "BINARY", "encoding=\"base64\">AAAA"))
    print_info()
    empty = field("datatype=\"double\" arraysize=\"0\"")
    attempt(stream(empty, "BINARY2", "encoding=\"base64\">AAAA"))
    print_info()
    attempt(stream(empty, "BINARY", "encoding=\"base64\">AAAA"))
    print_info()
    attempt(field("datatype=\"double\" arraysize=\"99999999999x99999999999\""))
    attempt(field("datatype=\"doubleComplex\" arraysize=\"4611686018427387904\""))
    attempt(field("datatype=\"double\" arraysize=\"-5\""))
    data = "<VOTABLE>x</VOTABLE>".encode()
    data[9] = 255
    data.tofile("x.vot")
    print_info()
    Array([31, 139, 8, 0, 0, 0, 0, 0, 0, 3, 179]).astype(u8).tofile("cut.vot.gz")
    try:
        print(Table.info("cut.vot.gz"))
    except OSError as error:
        print(error.filename, error.strerror)
    whole("<html></html>")
    whole("x,y\n1,2\n")
    line = "<TR><TD>one\r\ntwo\rthree</TD></TR>"
    rows = number(line).replace("double", "char")
    Path("x.vot").write_text(f"<VOTABLE><RESOURCE><TABLE>{rows}</TABLE></RESOURCE></VOTABLE>")
    held: DataFrame[Text] = Table.read("x.vot")
    print(held.x[0] == "one\ntwo\nthree")
    try:
        lengths: DataFrame[Length] = Table.read("x.vot")
        print(lengths)
    except ValueError as error:
        print(error.message)
    try:
        moments: DataFrame[Moment] = Table.read("x.vot")
        print(moments)
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Wide(1)]), "wide.vot")
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Text("a\0b")]), "wide.vot")
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Text("a")]), "wide.vot.bz2", format="votable")
    except OSError as error:
        print(error.strerror)
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Text("a")]), "x.vot")
    except OSError as error:
        print(error.strerror)
    print(Path("wide.vot").exists())
"#;

/// What [`REFUSED`] prints.
const REFUSED_PRINTED: &str = r#"read [1.]
column 'x', row 1: could not read 'one' as f64
x.vot: row 1 has 2 cells, and the table has 1 columns
x.vot: row 1 has 0 cells, and the table has 1 columns
x.vot: the table's rows are not well formed: line 1, column 82
x.vot: the table's rows are not well formed: line 1, column 82
x.vot: the table's rows are not well formed: line 2, column 9
x.vot: the text of a cell cannot be read: reference to invalid character number
x.vot: the file holds 2 tables; choose one with `table_id=`: 0 to 1
x.vot: the table has no column 'x'; it has no columns
read []
x.vot: the column 'x' has the datatype 'decimal'
x.vot: a column has the arraysize '2y', which is not a size
x.vot: the column 'x' holds float64 [2x3], which a field of float64 does not read
x.vot: the column 'x' has the unit 'log(cm.s**-2)', which Baryon does not know; give it a meaning with `def_unit`, and declare the field as a `Quantity` in that
x.vot: the column 'x' has the unit 'm', which its field would lose; declare the field as a `Quantity`
x.vot: the table's rows are in FITS, which `Table` does not read in a VOTable
x.vot: the table's rows are in another file, which is not read
x.vot: the table's rows are encoded as 'gzip', not 'base64'
x.vot: row 1 is cut short
read [1.5]
x.vot: the column 'x' holds string, which a field of float64 does not read
x.vot: the table's rows are not well formed: line 1, column 92
x.vot: No table found: no such star
x.vot: the table's rows are not well formed: line 1, column 87
x.vot: this is not a VOTable: unclosed token: line 1, column 109
x.vot: the table has no column 'x'; it has no columns
info: x.vot: the table's rows hold bytes, and its columns take none
x.vot: the column 'x' holds float64 [0], which a field of float64 does not read
info: 3
x.vot: the column 'x' holds float64 [0], which a field of float64 does not read
info: x.vot: the table's rows hold bytes, and its columns take none
x.vot: a column has the arraysize '99999999999x99999999999', which is not a size
x.vot: a column has the arraysize '4611686018427387904', which is not a size
x.vot: a column has the arraysize '-5', which is not a size
info: x.vot: this is not a VOTable: 'utf-8' codec can't decode byte 0xff in position 9: invalid start byte
cut.vot.gz Compressed file ended before the end-of-stream marker was reached
x.vot: this is not a VOTable: it holds a 'html'
x.vot: this is not a VOTable: syntax error: line 1, column 0
True
x.vot: the column 'x' holds string, which a field of float64 does not read
x.vot: the column 'x' has no scale of time: it names no `TIMESYS` of the file; read it as a number or a text and make a `Time` of it
wide.vot: the column 'x' holds uint16, which a VOTable cannot hold; convert it, or write an ECSV file
wide.vot: the column 'x' has a text with the character 0, which a VOTable cannot hold; an ECSV file can
a .bz2 file is not written; end the name in .gz, or leave .bz2 out
File x.vot already exists. If you mean to replace it then use the argument "overwrite=True".
False
"#;

/// A file that is not well formed, or holds what the frame would lose, is an error that names it.
#[test]
fn a_votable_that_would_lose_something_is_refused() -> io::Result<()> {
    let (printed, _) = run("votable-refused", REFUSED, &[], &[])?;
    assert_eq!(printed, REFUSED_PRINTED);
    Ok(())
}

/// Reads columns of `f32`s into fields of `f64`s from each format.
const WIDENED: &str = r##"
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.table import Table


class Narrow(Struct):
    plain: f32
    unit: Quantity[f32, u.mas]
    gap: f32 | None


class Wide(Struct):
    plain: f64
    unit: Quantity[u.arcsec]
    gap: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    header = """# %ECSV 1.0
# ---
# datatype:
# - {name: plain, datatype: float32}
# - {name: unit, unit: mas, datatype: float32}
# - {name: gap, datatype: float32}
plain unit gap
7.099438e-07 0.1 ""
0.1 3.3 0.7
"""
    Path("narrow.ecsv").write_text(header)
    stars: DataFrame[Narrow] = Table.read("narrow.ecsv")
    for path in ["wide.fits", "wide.ecsv", "wide.vot"]:
        Table.write(stars, path)
        wide: DataFrame[Wide] = Table.read(path)
        print(path)
        for star in wide.itertuples():
            print(star.plain, star.unit.value, star.gap)
"##;

/// What [`WIDENED`] prints: what `AstroPy` gives for the same files.
const WIDENED_PRINTED: &str = r"wide.fits
7.099437766555639e-07 0.00010000000149011613 None
0.10000000149011612 0.003299999952316284 0.699999988079071
wide.ecsv
7.099437766555639e-07 0.00010000000149011613 None
0.10000000149011612 0.003299999952316284 0.699999988079071
wide.vot
7.099437766555639e-07 0.00010000000149011613 None
0.10000000149011612 0.003299999952316284 0.699999988079071
";

/// A column of `f32`s read into a field of `f64`s has the same numbers from every format: the
/// file's own, not the shortest texts that read back as them.
#[test]
fn a_column_of_f32s_widens_the_same_from_every_format() -> io::Result<()> {
    let (printed, _) = run("votable-widened", WIDENED, &[], &[])?;
    assert_eq!(printed, WIDENED_PRINTED);
    Ok(())
}

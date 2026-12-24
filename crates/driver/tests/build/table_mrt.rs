//! `Table` and the tables of the CDS and the AAS journals: `Table.read`, `Table.write` and
//! `Table.info` with `format="ascii.cds"` and `"ascii.mrt"`, the description in the file or in a
//! `ReadMe` (roadmap 4.2.6.16 and 4.2.6.17, decision 0100, rule 4).
//!
//! The files are those of `tests/fixtures/machine_readable`, which `generate.py` there wrote.

use std::io;

use super::time_columns::{fixture, run};

/// The table `AstroPy` wrote, read and written again, and a table with what `AstroPy` would lose.
const WRITTEN: &str = r##"
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    name: str
    speed: Quantity[u.km / u.s]
    flux: Quantity[u.erg / u.s / u.cm ** 2 / u.AA]
    RAdeg: Quantity[u.deg]
    n: i64
    same: i64
    small: i8
    note: str | None
    ratio: f64 | None


class Mixed(Struct):
    wide: f64
    good: bool
    mass: Quantity[u.jupiterMass]
    gap: Quantity[f32, u.electron / u.s]
    word: str
    big: u64


MIXED: Final = """# %ECSV 1.0
# ---
# datatype:
# - {name: wide, datatype: float64}
# - {name: good, datatype: bool}
# - {name: mass, unit: jupiterMass, datatype: float64}
# - {name: gap, unit: electron / s, datatype: float32}
# - {name: word, datatype: string}
# - {name: big, datatype: uint64}
wide good mass gap word big
1.5e-20 True 1.0 0.1 "a b" 18446744073709551615
-123.456 False 2.5 nan "" 0
100.0 True 1e-05 inf é 7
0.0 True -0.0 3e+10 - 7
"""


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = Table.read("stars.mrt", format="ascii.mrt")
    print(stars[["name", "speed", "RAdeg", "note", "ratio"]])
    Table.write(stars, "again.mrt", format="mrt")
    Path("mixed.ecsv").write_text(MIXED)
    rows: DataFrame[Mixed] = Table.read("mixed.ecsv")
    Table.write(rows, "mixed.mrt", format="ascii.mrt")
    print(Path("mixed.mrt").read_text())
    back: DataFrame[Mixed] = Table.read("mixed.mrt", format="ascii.mrt")
    print(back)
    print(back.wide[1], back.gap[0], back.big[0])
    Table.write(rows[rows.wide > 1000.0], "none.mrt", format="ascii.mrt")
    none: DataFrame[Mixed] = Table.read("none.mrt", format="ascii.cds")
    print(len(none))
"##;

/// What [`WRITTEN`] prints.
const WRITTEN_PRINTED: &str = r#"         name    speed       RAdeg   note  ratio
                km / s         deg              
0        Vega  -20.600  279.234735      a    1.0
1  it's a "b"    5.000    0.000000   <NA>   <NA>
2       é Per  123.456  359.500000  naïve    2.5
Title:
Authors:
Table:
================================================================================
Byte-by-byte Description of file: table.dat
--------------------------------------------------------------------------------
 Bytes Format Units  Label     Explanations
--------------------------------------------------------------------------------
 1-12  E12.6                      ---    wide    [-123.46/100.0] Description of
                            wide
14-18  A5                         ---    good    Description of good
20-27  E8.2   1.8981245973360505x10+27kg mass    Description of mass
29-33  E5.1                 electron.s-1 gap     ? Description of gap
35-37  A3                         ---    word    ? Description of word
39-58  I20                        ---    big     Description of big
--------------------------------------------------------------------------------
Notes:
--------------------------------------------------------------------------------
 1.50000e-20 True   1.0e+00 1e-01 a b 18446744073709551615
-1.23456e+02 False  2.5e+00                              0
 1.00000e+02 True   1.0e-05   inf é                      7
 0.00000e+00 True  -0.0e+00 3e+10 -                      7

           wide   good         mass           gap word                   big
                        jupiterMass  electron / s                           
0  1.500000e-20   True      1.00000  1.000000e-01  a b  18446744073709551615
1 -1.234560e+02  False      2.50000           NaN                          0
2  1.000000e+02   True      0.00001           inf    é                     7
3  0.000000e+00   True     -0.00000  3.000000e+10    -                     7
-123.456 0.1 electron / s 18446744073709551615
0
"#;

/// Each file is `AstroPy`'s bytes, or keeps what those would lose.
#[test]
fn machine_readable_tables_are_written_as_astropy_writes_them() -> io::Result<()> {
    let files = ["machine_readable/stars.mrt"];
    let (printed, written) = run("mrt-written", WRITTEN, &files, &["again.mrt"])?;
    assert_eq!(printed, WRITTEN_PRINTED);
    assert_eq!(
        written[0],
        std::fs::read(fixture("machine_readable/stars.mrt"))?
    );
    Ok(())
}

/// A table as the CDS gives it: missing values of each form, a description over two lines whose
/// second starts with a number, colons between columns, and notes.
const ARCHIVE: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    name: str
    component: str | None
    hours: Quantity[u.h]
    minutes: Quantity[u.min]
    seconds: Quantity[u.s]
    sign: str
    magnitude: Quantity[u.mag]
    visits: i64 | None
    flux: Quantity[u.W / u.m ** 2]
    metals: Quantity[u.dex]
    motion: Quantity[u.arcsec / u.yr]


def main() -> Raises[None, OSError | ValueError]:
    info = Table.info("archive.dat", format="cds")
    print(info)
    print(info.struct("Star"))
    stars: DataFrame[Star] = Table.read(
        "archive.dat",
        format="ascii.cds",
        columns={
            "name": "Name", "component": "n_Name", "hours": "RAh", "minutes": "RAm", "seconds": "RAs",
            "sign": "DE-", "magnitude": "Vmag", "visits": "Nobs", "flux": "Flux", "metals": "[Fe/H]",
            "motion": "pmRA",
        },
    )
    for star in stars.itertuples():
        print(star.name, star.component, star.hours, star.minutes, star.seconds, star.sign)
        print("   ", star.magnitude, star.visits, star.flux, star.metals, star.motion)
"#;

/// What [`ARCHIVE`] prints.
const ARCHIVE_PRINTED: &str = r#"archive.dat: 4 rows, 13 columns
name    type     unit      missing  description
Name    string                      Name, in the order 2 lists of stars give it
n_Name  string             1        [AB] Component
RAh     int64    h                  Right ascension (hours)
RAm     int64    min                Right ascension (minutes)
RAs     float64  s                  Right ascension (seconds)
DE-     string                      Sign of the declination
DEd     int64    deg                Declination (degrees)
Vmag    float64  mag       1        Magnitude in V
Nobs    int64              2        Observations
Flux    float64  10-3W/m2  1        Flux
[Fe/H]  float64  dex       1        Metallicity
pmRA    float64  mas/yr             Proper motion
l_Flux  string             2        Limit flag on Flux
class Star(Struct):
    Name: str
    n_Name: str | None
    RAh: Quantity[u.h]
    RAm: Quantity[u.min]
    RAs: Quantity[u.s]
    DE: str
    DEd: Quantity[u.deg]
    Vmag: Quantity[u.mag]
    Nobs: i64 | None
    Flux: Quantity[u.W / u.m ** 2]
    Fe_H: Quantity[u.dex]
    pmRA: Quantity[u.mas / u.yr]
    l_Flux: str | None


table: DataFrame[Star] = Table.read("archive.dat", format="cds", columns={"DE": "DE-", "Fe_H": "[Fe/H]"})
HD 1 A 5.0 h 16.0 min 41.4 s +
    0.08 mag 12 1.25e-06 W / m2 -0.13 dex 0.07552000000000002 arcsec / yr
HD 22 None 18.0 h 36.0 min 56.3 s -
    nan mag None 0.0025 W / m2 nan dex 0.20094000000000004 arcsec / yr
HD 333 B 0.0 h 0.0 min 0.0 s -
    -1.46 mag None nan W / m2 0.42 dex -0.5460100000000001 arcsec / yr
------ A 23.0 h 59.0 min 59.9 s +
    19.99 mag 999 1e-13 W / m2 0.0 dex 0.0 arcsec / yr
"#;

/// An archive's table gives `AstroPy`'s values.
#[test]
fn a_cds_table_reads_as_astropy_reads_it() -> io::Result<()> {
    let files = ["machine_readable/archive.dat"];
    let (printed, _) = run("mrt-archive", ARCHIVE, &files, &[])?;
    assert_eq!(printed, ARCHIVE_PRINTED);
    Ok(())
}

/// A catalog's tables, each with its part of the `ReadMe`, and what no `ReadMe` can describe.
const CATALOG: &str = r#"
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.table import Table


class Bright(Struct):
    name: str | None
    magnitude: Quantity[u.mag]
    Plx: Quantity[u.arcsec]


class Field(Struct):
    Name: str
    GLON: Quantity[u.deg]


def refused(path: str, format: str, readme: str) -> None:
    try:
        stars: DataFrame[Field] = Table.read(path, format=format, readme=readme)
        print(stars)
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error)


def main() -> Raises[None, OSError | ValueError]:
    print(Table.info("bright.dat", format="ascii.cds", readme="ReadMe"))
    stars: DataFrame[Bright] = Table.read(
        "bright.dat", format="ascii.cds", readme="ReadMe",
        columns={"name": "Name", "magnitude": "Vmag"},
    )
    print(stars)
    field: DataFrame[Field] = Table.read("field_1.dat.gz", format="cds", readme="ReadMe")
    print(field)
    refused("bright.dat", "ascii.cds", "ReadMe")
    refused("ReadMe", "ascii.cds", "ReadMe")
    refused("bright.dat", "ascii.cds", "bright.dat")
    refused("bright.dat", "ascii.cds", "NoSuchFile")
    refused("NoSuchFile", "ascii.cds", "ReadMe")
    refused("bright.dat", "", "ReadMe")
    refused("bright.fits", "", "ReadMe")
    refused("bright.dat", "ascii.mrt", "ReadMe")
    refused("bright.dat", "ascii.cds", "")
    # The part that names the file stops before its last line of dashes.
    start = "Byte-by-byte Description of file: "
    dashes = "--------\n"
    Path("Cut").write_text(start + "[a-c]right.dat\n" + dashes + "Bytes\n" + dashes)
    refused("bright.dat", "ascii.cds", "Cut")
    Path("Other").write_text(start + "[!a-c]*.dat *.txt Bright.dat\n" + dashes)
    refused("bright.dat", "ascii.cds", "Other")
"#;

/// What [`CATALOG`] prints: `AstroPy`'s values, then a message for each mistake.
const CATALOG_PRINTED: &str = r"bright.dat: 3 rows, 3 columns
name  type     unit  missing  description
Name  string                  Name of the star
Vmag  float64  mag   1        Magnitude in V
Plx   float64  mas            Parallax (1)
     name  magnitude      Plx
                 mag   arcsec
0    HD 1      -1.46  0.37921
1   HD 22        NaN  0.00420
2  ------       5.00  0.00011
   Name     GLON
             deg
0  HD 7  359.500
1  HD 8    0.125
bright.dat: the table has no column 'GLON'; it has Name, Vmag, Plx
ReadMe: no line `Byte-by-byte Description of file` names 'ReadMe'
bright.dat: no line `Byte-by-byte Description of file` names 'bright.dat'
OSError(kind=ErrorKind.FILE_NOT_FOUND, errno=2, strerror='No such file or directory', filename='NoSuchFile')
OSError(kind=ErrorKind.FILE_NOT_FOUND, errno=2, strerror='No such file or directory', filename='NoSuchFile')
bright.dat: `readme=` goes with the format 'ascii.cds', and no format is given
bright.fits: `readme=` goes with the format 'ascii.cds', and no format is given
bright.dat: `readme=` goes with the format 'ascii.cds', and the format given is 'ascii.mrt'
bright.dat: the file has no line `Byte-by-byte Description of file`; if a ReadMe describes the table, name it as `readme=`
Cut: the byte-by-byte description does not end in a line of dashes
Other: no line `Byte-by-byte Description of file` names 'bright.dat'
";

/// A table is read by the part of the `ReadMe` that names its file.
#[test]
fn a_cds_readme_describes_the_tables_of_its_catalog() -> io::Result<()> {
    let files = [
        "machine_readable/ReadMe",
        "machine_readable/bright.dat",
        "machine_readable/field_1.dat.gz",
    ];
    let (printed, _) = run("mrt-catalog", CATALOG, &files, &[])?;
    assert_eq!(printed, CATALOG_PRINTED);
    Ok(())
}

/// Files that are not what the format says, and frames that a file would not give back.
const REFUSED: &str = r#"
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Number(Struct):
    x: f64


class Text(Struct):
    x: str


class Root(Struct):
    x: Quantity[u.m ** 0.5]


class Moment(Struct):
    x: Time


def attempt(columns: str, rows: str) -> Raises[None, OSError]:
    """Reads a file of `rows` whose description is `columns` as numbers, and prints them or what is
    wrong."""
    ruler = "------------\n"
    text = "Byte-by-byte Description of file: x\n" + ruler + "Bytes\n" + ruler + columns + ruler
    if columns == "":
        text = ""
    Path("x.txt").write_text(text + rows)
    try:
        read: DataFrame[Number] = Table.read("x.txt", format="ascii.cds")
        print("read", read.x)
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
    x = "1-3 F3.1 --- x What\n"
    attempt(x, "1.5\r\n\r\n2.5\r\n")
    attempt(x, " 12 a\n34:5\n")
    attempt(x, "1.55\n")
    attempt("2- 4 F3.1 --- x What\n", "11.5\n")
    attempt("2- 4 F3.1 --- x What\n1 I1 --- y Flag\n", "11.5\n")
    attempt("1-3 F3.1 --- x ?=-9 What\n", "1.5\n -9\n")
    attempt("1-3 F3.1 m x What\n", "1.5\n")
    attempt("1-3 F3.1 furlong x What\n", "1.5\n")
    attempt("1-3 A3 --- x What\n", "1.5\n")
    attempt("1-3 D3.1 --- x What\n", "1.5\n")
    attempt("1-3 F3.1 --- y What\n", "1.5\n")
    attempt("3-1 F3.1 --- x What\n", "1.5\n")
    attempt("0-3 F3.1 --- x What\n", "1.5\n")
    attempt(x + x, "1.5\n")
    attempt(x, "Byte-by-byte Description of file: y\n")
    attempt(x, "1.5\n------------\n2.5\n")
    attempt("", "1.5\n")
    attempt("", "")
    Path("z.txt").write_text("Byte-by-byte Description of file: x\n--------\nBytes\n--------\n" + x)
    try:
        cut: DataFrame[Number] = Table.read("z.txt", format="mrt")
        print(len(cut))
    except ValueError as error:
        print(error.message)
    mrt = "ascii.mrt"
    write("a", "x", "ascii.cds")
    write("a", "x y", mrt)
    write("a", "", mrt)
    write("a", "B|V", mrt)
    write("", "x", mrt)
    write("-------", "x", mrt)
    write("-----", "x", mrt)
    write("Byte-by-byte description of", "x", mrt)
    write("a\nb", "x", mrt)
    try:
        Table.write(DataFrame([Root(1.0 * u.m ** 0.5)]), "u.txt", format=mrt)
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Moment(Time("2025-01-02"))]), "u.txt", format=mrt)
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Text("a")]), "u.txt.gz", format=mrt)
    except ValueError as error:
        print(error.message)
    print(Path("u.txt").exists(), Path("u.txt.gz").exists())
"#;

/// What [`REFUSED`] prints.
const REFUSED_PRINTED: &str = r#"read [1.5 2.5]
column 'x', row 2: could not read '34:' as f64
x.txt: row 1 has a number in 'x' that goes on at byte 4, which the header gives to no column
x.txt: row 1 has a number in 'x' that goes on at byte 1, which the header gives to no column
read [1.5]
read [1.5 nan]
x.txt: the column 'x' has the unit 'm', which its field would lose; declare the field as a `Quantity`
x.txt: the column 'x' has the unit 'furlong', which Baryon does not know; give it a meaning with `def_unit`, and declare the field as a `Quantity` in that
x.txt: the column 'x' holds string, which a field of float64 does not read
x.txt: this line describes no column: 1-3 D3.1 --- x What
x.txt: the table has no column 'x'; it has y
x.txt: the column 'x' has the bytes 3-1, which are no place in a line
x.txt: the column 'x' has the bytes 0-3, which are no place in a line
x.txt: the table has two columns 'x'
x.txt: the file describes several tables; make a file of one description and its rows
read [2.5]
x.txt: the file has no line `Byte-by-byte Description of file`; if a ReadMe describes the table, name it as `readme=`
x.txt: the file has no line `Byte-by-byte Description of file`; if a ReadMe describes the table, name it as `readme=`
z.txt: the byte-by-byte description does not end in a line of dashes
y.txt: `Table` writes tables of this kind with `format="ascii.mrt"`
y.txt: a machine-readable table cannot have a column named 'x y', with a space or empty; give it another with `columns=`
y.txt: a machine-readable table cannot have a column named '', with a space or empty; give it another with `columns=`
wrote B|V
y.txt: row 1 would be blank in this format, and be lost; write an ECSV file
y.txt: row 1 would be a line that divides the parts of the file in this format, and be lost; write an ECSV file
wrote x
y.txt: row 1 would be the start of another description in this format, and be lost; write an ECSV file
y.txt: the column 'x' has a text with the character 10, which a line of a table of text cannot hold
u.txt: the column 'x': the format cannot write the unit 'm(1/2)', with a power not whole
u.txt: the column 'x' holds times, which `Table` reads and writes in ECSV, FITS and VOTable files, not in ascii.mrt files
u.txt.gz: `Table` reads compressed tables of text and does not write them
False False
"#;

/// Nothing is dropped or misread without a word.
#[test]
fn a_machine_readable_table_that_would_lose_something_is_refused() -> io::Result<()> {
    let (printed, _) = run("mrt-refused", REFUSED, &[], &[])?;
    assert_eq!(printed, REFUSED_PRINTED);
    Ok(())
}

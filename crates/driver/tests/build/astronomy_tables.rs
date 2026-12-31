//! Astronomy tables in ECSV files, built and run (roadmap 4.2.6.2, 4.2.6.3 and 4.2.6.8, decision
//! 0100):
//! `Table.read` gives a frame with the values and the units `AstroPy` 8.0.3 reads, and
//! `Table.write` writes `AstroPy`'s bytes. Each thing that can be wrong with a file raises an
//! error that names the file and the column.
//!
//! The files in `tests/fixtures/ecsv_tables` were written by `generate.py` there; its `README.md`
//! says what each holds.

use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// The directory of the files `AstroPy` wrote.
fn fixtures() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/ecsv_tables"
    ))
}

/// Builds `program` as the package `name`, with copies of the fixtures `files` beside it, runs it
/// in its directory, and returns what it printed and the directory, which is removed when it is
/// dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str, files: &[&str]) -> io::Result<(Output, Scratch)> {
    let program = program.strip_prefix('\n').unwrap_or(program);
    let directory = package(name, &[("main.byn", program)])?;
    for file in files {
        fs::copy(fixtures().join(file), directory.join(file))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).current_dir(&directory).output()?;
    Ok((run, directory))
}

/// Reads a table of every kind of column, one of them by a name made when the program runs, and
/// writes it again, over a file that exists; then a table with no rows.
const EVERY_TYPE: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Row(Struct):
    name: str
    note: str | None
    double: f64
    single: f32
    whole: i64
    byte: u8
    count: i32 | None
    flag: bool
    known: bool | None
    gap: f64 | None
    color: Quantity[u.mag]
    speed: Quantity[u.km / u.s]
    faint: Quantity[f32, u.mJy]


def main() -> Raises[None, OSError | ValueError]:
    color = "-".join(["B", "V"])
    rows: DataFrame[Row] = Table.read("types.ecsv", columns={"color": color})
    Table.write(rows, "written.ecsv", columns={"color": color})
    Table.write(rows, "written.ecsv", overwrite=True, columns={"color": color})
    none: DataFrame[Row] = Table.read("empty.ecsv", format="ecsv", columns={"color": "B-V"})
    Table.write(none, "none.txt", format="ascii.ecsv", columns={"color": "B-V"})
    print(len(rows), len(none))
"#;

/// A table of every type reads and is written back as `AstroPy` writes it, byte for byte, and so
/// is one with no rows.
#[test]
fn every_type_is_written_as_astropy_writes_it() -> io::Result<()> {
    let (output, directory) = run("tables-types", EVERY_TYPE, &["types.ecsv", "empty.ecsv"])?;
    assert_eq!(stderr(&output), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "24 0\n");
    for (written, expected) in [
        ("written.ecsv", "types-written.ecsv"),
        ("none.txt", "empty.ecsv"),
    ] {
        assert_eq!(
            fs::read_to_string(directory.join(written))?,
            fs::read_to_string(fixtures().join(expected))?,
            "{written}"
        );
    }
    Ok(())
}

/// Reads twelve columns, each stored in another unit than its field's, and prints the values.
const CONVERSIONS: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Row(Struct):
    speed: Quantity[u.km / u.s]
    angle: Quantity[u.mas]
    hour: Quantity[u.deg]
    distance: Quantity[u.pc]
    wave: Quantity[u.um]
    flux: Quantity[u.Jy]
    power: Quantity[u.erg / u.s]
    mass: Quantity[u.solMass]
    time: Quantity[u.day]
    magnitude: Quantity[u.mag]
    ratio: Quantity[u.dimensionless_unscaled]
    same: Quantity[u.K]


def show(name: str, values: Array[f64, 1]) -> None:
    print(name, " ".join([f"{value}" for value in values]))


def main() -> Raises[None, OSError | ValueError]:
    rows: DataFrame[Row] = Table.read("units.ecsv")
    show("speed", rows.speed.value)
    show("angle", rows.angle.value)
    show("hour", rows.hour.value)
    show("distance", rows.distance.value)
    show("wave", rows.wave.value)
    show("flux", rows.flux.value)
    show("power", rows.power.value)
    show("mass", rows.mass.value)
    show("time", rows.time.value)
    show("magnitude", rows.magnitude.value)
    show("ratio", rows.ratio.value)
    show("same", rows.same.value)
"#;

/// A column is converted to its field's unit with the bits `AstroPy`'s `to_value` gives.
#[test]
fn units_are_converted_as_astropy_converts_them() -> io::Result<()> {
    let (output, _directory) = run("tables-units", CONVERSIONS, &["units.ecsv"])?;
    assert_eq!(stderr(&output), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        fs::read_to_string(fixtures().join("units-expected.txt"))?
    );
    Ok(())
}

/// Reads a table in which a quantity is missing, filters it, and prints it and what is left.
const GAP: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    parallax: Quantity[u.arcsec]


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = Table.read("gap.ecsv")
    print(stars)
    near = stars[stars.parallax > 2.0 * u.mas]
    print(near)
    Table.write(near, "near.ecsv")
"#;

/// A missing number in a column of quantities reads as NaN, and a filtered table is written in
/// its field's unit.
#[test]
fn a_missing_quantity_is_nan() -> io::Result<()> {
    let (output, directory) = run("tables-gap", GAP, &["gap.ecsv"])?;
    assert_eq!(stderr(&output), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "   parallax
     arcsec
0    0.0015
1       NaN
2    0.0035
   parallax
     arcsec
0    0.0035
"
    );
    assert_eq!(
        fs::read_to_string(directory.join("near.ecsv"))?,
        "# %ECSV 1.0
# ---
# datatype:
# - {name: parallax, unit: arcsec, datatype: float64}
# schema: astropy-2.0
parallax
0.0035
"
    );
    Ok(())
}

/// Reads the columns of `AstroPy`'s own objects as plain ones.
const OBJECTS: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Plain(Struct):
    turn: Quantity[u.rad]
    flux: Quantity[u.mJy]


class Seen(Struct):
    when: str


class Place(Struct):
    ra: Quantity[u.deg]


class Count(Struct):
    count: i64


def main() -> Raises[None, OSError | ValueError]:
    plain: DataFrame[Plain] = Table.read("objects.ecsv")
    print(plain)
    try:
        seen: DataFrame[Seen] = Table.read("objects.ecsv")
        print(seen)
    except ValueError as error:
        print(error.message)
    try:
        place: DataFrame[Place] = Table.read("objects.ecsv", columns={"ra": "place.ra"})
        print(place)
    except ValueError as error:
        print(error.message)
    try:
        count: DataFrame[Count] = Table.read("mask.ecsv")
        print(count)
    except ValueError as error:
        print(error.message)
"#;

/// An angle and a quantity read by their units; a time's text without its scale, a position's
/// coordinate without its frame and a column without its mask are errors, never plain values.
#[test]
fn no_scale_frame_or_mask_is_lost() -> io::Result<()> {
    let (output, _directory) = run("tables-objects", OBJECTS, &["objects.ecsv", "mask.ecsv"])?;
    assert_eq!(stderr(&output), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "       turn    flux
        rad     mJy
0  1.570796  1500.0
1  3.141593  2500.0
objects.ecsv: the column 'when' holds times; declare the field as a `Time`
objects.ecsv: the column 'place.ra' is stored as part of 'place', a SkyCoord, whose frame it \
         would lose; read that as a `SkyCoord`
mask.ecsv: the column 'count' is stored as part of 'count', a MaskedColumn, which `Table` does \
         not read yet
"
    );
    Ok(())
}

/// Tries every way a file, a format or a name can be wrong, and prints each error.
const ERRORS: &str = r##"
from os import ErrorKind

from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    a: i8
    d: Quantity[u.pc]


HEADER: Final = "# %ECSV 1.0\n# ---\n# datatype:\n"
END: Final = "# schema: astropy-2.0\na d\n"


def attempt(label: str, text: str, path: str = "bad.ecsv", format: str = "") -> None:
    try:
        with open("bad.ecsv", "w") as file:
            file.write(text)
        stars: DataFrame[Star] = Table.read(path, format=format)
        print(label, "read", stars.a, stars.d)
    except ValueError as error:
        print(label, error.message)
    except OSError as error:
        print(label, error.strerror, error.filename)


def columns(d: str, a: str = "datatype: int64") -> str:
    return HEADER + "# - {name: a, " + a + "}\n# - {name: d, " + d + "}\n" + END


def main() -> Raises[None, OSError | ValueError]:
    good = columns("unit: kpc, datatype: float64")
    attempt("spaces:", good + "\n  1   2 \n# a note\n\n-3 nan")
    attempt("plain:", "a,d\n1,2\n")
    attempt("empty:", "")
    attempt("yaml:", "# %ECSV 1.0\n# ---\n# {a: [\na d\n1 2\n")
    attempt("no list:", "# %ECSV 1.0\n# ---\n# a: 1\na d\n1 2\n")
    attempt("no unit:", columns("datatype: float64") + "1 2\n")
    attempt("other kind:", columns("unit: s, datatype: float64") + "1 2\n")
    attempt("odd unit:", columns("unit: florps, datatype: float64") + "1 2\n")
    lost = columns("unit: pc, datatype: float64", "unit: m, datatype: int8")
    attempt("lost unit:", lost + "1 2\n")
    attempt("type:", columns("unit: pc, datatype: string") + "1 2\n")
    attempt("no column:", good.replace("name: d", "name: e").replace("a d", "a e") + "1 2\n")
    attempt("names:", good.replace("a d", "d a") + "1 2\n")
    attempt("short row:", good + "1 2\n3\n")
    attempt("range:", good + "1 2\n300 2\n")
    attempt("missing:", good + "1 2\n\"\" 2\n")
    attempt("number:", good + "1 2\n2 two\n")
    attempt("quote:", good + "1 \"2\n")
    attempt("delimiter:", good.replace("# schema", "# delimiter: ';'\n# schema") + "1 2\n")
    attempt("no file:", "", "absent.ecsv")
    attempt("ending:", "", "stars.txt")
    attempt("format:", "", "bad.ecsv", "ascii.html")
    attempt("written only:", "", "bad.ecsv", "ascii.latex")
    stars = DataFrame([Star(1, 2.0 * u.pc)])
    try:
        Table.write(stars, "bad.ecsv")
    except OSError as error:
        print(error.kind == ErrorKind.FILE_EXISTS, error.strerror)
    try:
        Table.write(stars, "new.ecsv", columns={"a": "d"})
    except ValueError as error:
        print(error.message)
    try:
        Table.write(stars, "new.txt")
    except ValueError as error:
        print(error.message)
"##;

/// What [`ERRORS`] prints.
const REPORTED: &str = r#"spaces: read [ 1 -3] [2000.   nan] pc
plain: bad.ecsv: not an ECSV file, whose first line is '# %ECSV' and a version; `format="csv"` reads a CSV file
empty: bad.ecsv: not an ECSV file, whose first line is '# %ECSV' and a version; `format="csv"` reads a CSV file
yaml: bad.ecsv: the header cannot be read: line 3 of the header is not YAML this reads: it ends where a value is missing
no list: bad.ecsv: the header does not list the columns, as `datatype`
no unit: bad.ecsv: the column 'd' has no unit, and its field is a quantity in 'pc'; declare the field as a plain number to read it
other kind: bad.ecsv: the column 'd' is in 's', which does not convert to 'pc'
odd unit: bad.ecsv: the column 'd' has a unit that cannot be read: 'florps' did not parse as unit: At col 0, florps is not a valid unit.  If this is meant to be a custom unit, define it with 'u.def_unit'. To have it recognized inside a file reader or other code, enable it with 'u.add_enabled_units'. For details, see https://docs.astropy.org/en/latest/units/combining_and_defining.html
lost unit: bad.ecsv: the column 'a' has the unit 'm', which its field would lose; declare the field as a `Quantity`
type: bad.ecsv: the column 'd' holds string, which a field of float64 does not read
no column: bad.ecsv: the table has no column 'd'; it has a, e
names: bad.ecsv: the line of names above the rows does not name the header's columns, a, d
short row: bad.ecsv: row 2 has 1 fields, and the table has 2 columns
range: column 'a', row 2: could not read '300' as i8
missing: column 'a', row 2: the cell is empty, and the column's type has no None
number: column 'd', row 2: could not read 'two' as f64
quote: bad.ecsv: a quote opened in row 1 is never closed
delimiter: bad.ecsv: only a space or a comma may separate the fields of ECSV
no file: No such file or directory absent.ecsv
ending: stars.txt: the file's name does not say its format; end it in .ecsv, .csv, .fits or .vot, or give `format=`
format: bad.ecsv: `Table` has no format 'ascii.html' yet; it has 'ascii.ecsv', 'ascii', 'csv', 'fits', 'votable', 'ascii.ipac', 'ascii.cds', 'ascii.mrt', 'ascii.basic', 'ascii.commented_header', 'ascii.no_header', 'ascii.latex', 'ascii.aastex', 'ascii.fixed_width', 'ascii.fixed_width_two_line' and 'ascii.fixed_width_no_header'
written only: bad.ecsv: `Table` writes 'ascii.latex' files and does not read them
True File bad.ecsv already exists. If you mean to replace it then use the argument "overwrite=True".
new.ecsv: two columns would be named 'd'
new.txt: the file's name does not say its format; end it in .ecsv, .csv, .fits or .vot, or give `format=`
"#;

/// Each error says what is wrong and where; blank lines, notes and runs of spaces are read.
#[test]
fn a_wrong_file_is_named() -> io::Result<()> {
    let (output, directory) = run("tables-errors", ERRORS, &[])?;
    assert_eq!(stderr(&output), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), REPORTED);
    assert!(!directory.join("new.ecsv").exists());
    Ok(())
}

/// Prints what is in the file of odd names, then writes the program that reads it to `reader.byn`.
const INFO: &str = r#"
from astrobaryon.table import Table, TableInfo


def main() -> Raises[None, OSError | ValueError]:
    info: TableInfo = Table.info("catalog.ecsv")
    print(info)
    print(info.rows, info.names[1], info.types[11], info.units[1], info.missing[3])
    print(info.descriptions[6])
    for name in info.meta:
        print(name, "=", info.meta[name])
    print(f"[{Table.info("empty.ecsv", format="ascii.ecsv").struct("Row")}]")
    try:
        print(Table.info("catalog.txt"))
    except ValueError as error:
        print(error.message)
    try:
        print(Table.info("none.ecsv"))
    except OSError as error:
        print(error.strerror, error.filename)
    body = info.struct("Star").replace("\ntable:", "\ndef main() -> Raises[None, OSError | ValueError]:\n    table:")
    imports = "from astrobaryon import units as u\nfrom astrobaryon.table import Table\n"
    imports = imports + "from astrobaryon.time import Time\n\n\n"
    with open("reader.byn", "w") as file:
        file.write(imports + body + "\n    print(table)\n")
"#;

/// What [`INFO`] prints.
const INFO_PRINTED: &str = r#"catalog.ecsv: 2 rows, 12 columns
name       type     unit              missing  description
name       string                              Common name
B-V        float64  mag
B V        float64
2mass id   int64                      1
class      uint8
flux (Jy)  float32  mJy
density    float64  erg / (Hz s cm2)           Flux density, per hertz
root       float64  m(1/2) / as
share      float64  %
power      float64  1e+33 erg / s
glow       float64  msolLum
when       Time
2 B-V Time mag 1
Flux density,
per hertz
epoch = 2016.0
title = Near stars: a sample
telescope = {mirrors: [1.45, 0.5], name: Gaia}
comments = [first, second]
[class Row(Struct):
    name: str
    note: str
    double: f64
    single: f32
    whole: i64
    byte: u8
    count: i32
    flag: bool
    known: bool
    gap: f64
    B_V: Quantity[u.mag]
    speed: Quantity[u.km / u.s]
    faint: Quantity[f32, u.mJy]


table: DataFrame[Row] = Table.read("empty.ecsv", format="ascii.ecsv", columns={"B_V": "B-V"})]
catalog.txt: the file's name does not say its format; end it in .ecsv, .csv, .fits or .vot, or give `format=`
No such file or directory none.ecsv
"#;

/// The program [`INFO`] writes.
const READER: &str = r#"from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Star(Struct):
    name: str
    B_V: Quantity[u.mag]
    B_V_2: f64
    column_2mass_id: i64 | None
    class_: u8
    flux_Jy: Quantity[f32, u.mJy]
    density: Quantity[u.erg / u.Hz / u.s / u.cm ** 2]
    root: Quantity[u.m ** (1 / 2) / u.attosecond]
    share: Quantity[u.percent]
    power: Quantity[u.erg / u.s]
    glow: Quantity[u.solLum]
    when: Time


def main() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Star] = Table.read("catalog.ecsv", columns={"B_V": "B-V", "B_V_2": "B V", "column_2mass_id": "2mass id", "class_": "class", "flux_Jy": "flux (Jy)"})
    print(table)
"#;

/// `Table.info` lists a file's columns and notes, and the struct it writes compiles and reads the
/// file.
#[test]
fn the_struct_info_writes_reads_the_file() -> io::Result<()> {
    let (output, directory) = run("tables-info", INFO, &["catalog.ecsv", "empty.ecsv"])?;
    assert_eq!(stderr(&output), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), INFO_PRINTED);
    let reader = fs::read_to_string(directory.join("reader.byn"))?;
    assert_eq!(reader, READER);
    let (output, _directory) = run("tables-info-reader", &reader, &["catalog.ecsv"])?;
    assert_eq!(stderr(&output), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        concat!(
            "       name   B_V  B_V_2  ...         power    glow                    when\n",
            "              mag         ...       erg / s  solLum                        \n",
            "0  Wolf 359  2.00   2.00  ...  1.000000e+33   0.001 2024-01-01 00:00:00.000\n",
            "1  61 Cyg A  1.18   1.18  ...  2.000000e+33   0.002 2025-01-02 00:00:00.000\n",
            "\n[2 rows x 12 columns]\n",
        )
    );
    Ok(())
}

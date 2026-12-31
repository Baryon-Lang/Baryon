//! FITS tables whose columns have units, read and written by `Table` of `astrobaryon.table`
//! (roadmap 4.2.6.7, decision 0100, rule 4), as `AstroPy` 8.0.3 reads and writes them.
//!
//! The files are those of `tests/fixtures/fits_units`, which `generate.py` there wrote.

use super::time_columns::{fixture, run};
use std::{fs, io};

/// Reads every column of `units.fits` in its own unit and writes the table again.
const UNITS: &str = r#"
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
    warm: Quantity[u.deg_C]
    part: Quantity[u.percent]
    ratio: Quantity[u.dimensionless_unscaled]
    count: Quantity[u.ct / u.s]
    mass: Quantity[u.solMass / u.yr]
    root: Quantity[u.Jy ** (1 / 2) / u.Hz ** (1 / 2)]
    far: Quantity[u.Mpc]
    energy: Quantity[u.MeV]
    force: Quantity[u.dyn]
    tone: Quantity[u.Ms]
    bright: Quantity[u.mag / u.arcsec ** 2]


def main() -> Raises[None, OSError | ValueError]:
    rows: DataFrame[Row] = Table.read("units.fits")
    Table.write(rows, "written.fits")
    Table.write(rows[0:0], "none", format="fits")
    none: DataFrame[Row] = Table.read("none", format="fits")
    print(len(none), rows.angle[0], rows.pressure[0], rows.warm[1])
"#;

/// Every unit is written as `AstroPy` writes it, byte for byte, those FITS lacks included, and a
/// column in the file's own unit keeps its bits.
#[test]
fn units_in_a_fits_file_are_those_astropy_writes() -> io::Result<()> {
    let files = ["fits_units/units.fits"];
    let (printed, written) = run("fits-units", UNITS, &files, &["written.fits"])?;
    assert_eq!(printed, "0 6.1 uas 4.1 bar -2.3333333333333335 deg_C\n");
    assert_eq!(written[0], fs::read(fixture("fits_units/units.fits"))?);
    Ok(())
}

/// Reads a table into other units of the same kinds, and prints what `Table.info` finds.
const STARS: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    name: str | None
    plx: Quantity[u.arcsec]
    rate: Quantity[u.ct / u.s]
    seen: i32 | None
    id: u64
    color: f32
    good: bool


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = Table.read("stars.fits", columns={"color": "B-V"})
    print(stars.plx, stars.rate)
    print(stars[["name", "seen", "id", "color", "good"]])
    info = Table.info("stars.fits")
    print(info)
    print(info.struct("Star"))
    for note in info.meta:
        print(note, info.meta[note])
    print(Table.info("parts.fits"))
"#;

/// What [`STARS`] prints.
const STARS_PRINTED: &str = r#"[0.13023     nan 0.0015 ] arcsec [0.05              nan 0.08333333] ct / s
   name  seen                   id  color   good
0  Vega  <NA>  9223372036854775809    0.0   True
1  <NA>     8                    0    0.5  False
2  it's     9                    5    1.0   True
stars.fits: 3 rows, 10 columns
name  type         unit                 missing
name  string                            1
plx   float64      mas                  1
rate  int32        count min-1          1
seen  int16                             1
id    uint64
B-V   float32
good  bool
pair  float64 (2)
day   float64      BJD - 2457000, days
tag   string       m
class Star(Struct):
    name: str | None
    plx: Quantity[u.mas]
    rate: Quantity[u.ct / u.min]
    seen: i16 | None
    id: u64
    B_V: f32
    good: bool
    # "pair": float64 (2), which `Table` does not read yet
    # "day": float64, which `Table` does not read yet
    # "tag": string, which `Table` does not read yet


table: DataFrame[Star] = Table.read("stars.fits", columns={"B_V": "B-V"})
OBSERVER O'Neil
EXPTIME 3.5
LONG a note that does not fit in one card of eighty characters, a note that does not fit in one card of eighty characters, end
comments [one, two]
parts.fits: 2 rows, 4 columns
name       type      unit  description
far        float64   km    how far
place.ra   SkyCoord  deg
place.dec  SkyCoord  deg
when       Time      d
"#;

/// Columns are converted to their fields' units, a missing number with a unit is NaN, and
/// `Table.info` says what each column holds.
#[test]
fn a_fits_table_is_read_and_described() -> io::Result<()> {
    let files = ["fits_units/stars.fits", "fits_units/parts.fits"];
    let (printed, _) = run("fits-stars", STARS, &files, &[])?;
    assert_eq!(printed, STARS_PRINTED);
    Ok(())
}

/// Reads columns whose unit or parts a field would lose, and writes ones that FITS cannot hold.
const LOST: &str = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import Table


class Number(Struct):
    x: f64


class Text(Struct):
    x: str


class Angle(Struct):
    x: Quantity[u.deg]


class Place(Struct):
    x: SkyCoord


class Two(Struct):
    x: f64
    y: f64


class Rate(Struct):
    x: Quantity[u.electron / u.s]
    y: Quantity[u.wk]


def number(path: str, name: str) -> Raises[None, OSError]:
    try:
        read: DataFrame[Number] = Table.read(path, columns={"x": name})
        print(name, read.x)
    except ValueError as error:
        print(error.message)


def angle(path: str, name: str) -> Raises[None, OSError]:
    try:
        read: DataFrame[Angle] = Table.read(path, columns={"x": name})
        print(name, read.x)
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, OSError | ValueError]:
    number("stars.fits", "plx")
    number("stars.fits", "day")
    number("stars.fits", "pair")
    number("stars.fits", "name")
    number("stars.fits", "Plx")
    angle("stars.fits", "id")
    angle("stars.fits", "rate")
    angle("parts.fits", "place.ra")
    angle("parts.fits", "when")
    angle("image.fits", "x")
    try:
        text: DataFrame[Text] = Table.read("stars.fits", columns={"x": "tag"})
        print(text)
    except ValueError as error:
        print(error.message)
    try:
        place: DataFrame[Place] = Table.read("parts.fits", columns={"x": "place"})
        print(place.x.frame_name, place.x.ra.degree)
    except ValueError as error:
        print(error.message)
    rates = DataFrame([Rate(2.0 * u.electron / u.s, 1.0 * u.wk)])
    try:
        Table.write(rates, "rates.fits")
    except ValueError as error:
        print(error.message)
    try:
        Table.write(rates[["y"]], "rates.fits")
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Two(1.0, 2.0)]), "two.fits", columns={"x": "y"})
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Place(SkyCoord(1.0 * u.deg, 2.0 * u.deg))]), "places.fits")
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Two(1.0, 2.0)]), "stars.fits.bz2", format="fits")
    except OSError as error:
        print(error.strerror)
    except ValueError as error:
        print(error.message)
    try:
        Table.write(DataFrame([Two(1.0, 2.0)]), "stars.fits")
    except OSError as error:
        print(error.strerror)
    except ValueError as error:
        print(error.message)
"#;

/// What [`LOST`] prints.
const LOST_PRINTED: &str = r#"stars.fits: the column 'plx' has the unit 'mas', which its field would lose; declare the field as a `Quantity`
stars.fits: the column 'day' has the unit 'BJD - 2457000, days', which Baryon does not know; `fits.getdata` reads the column without its unit
stars.fits: the column 'pair' holds float64 (2), which a field of float64 does not read
stars.fits: the column 'name' holds string, which a field of float64 does not read
stars.fits: the table has no column 'Plx'; it has name, plx, rate, seen, id, B-V, good, pair, day, tag
stars.fits: the column 'id' has no unit, and its field is a quantity in 'deg'; declare the field as a plain number to read it
stars.fits: the column 'rate' is in 'count min-1', which does not convert to 'deg'
parts.fits: the column 'place.ra' is stored as part of 'place', a SkyCoord, whose frame it would lose; read that as a `SkyCoord`
parts.fits: the column 'when' holds times; declare the field as a `Time`
image.fits: No table found
stars.fits: the column 'tag' has the unit 'm', on a column with no numbers; `fits.getdata` reads the column without its unit
fk5 [1. 2.]
rates.fits: the column 'x' cannot be written to a FITS file: FITS has no unit 'electron'; an ECSV file holds any unit
rates.fits: the column 'y' cannot be written to a FITS file: FITS cannot write the unit 'wk', whose number in units that FITS has, 7, is not a power of 10; an ECSV file holds any unit
two.fits: two columns would be named 'y'
a .bz2 file is not written; end the name in .gz, or leave .bz2 out
File stars.fits already exists. If you mean to replace it then use the argument "overwrite=True".
"#;

/// A unit, a frame of reference or a scale that would be lost is an error that names the file and
/// the column, whether the file is read or written.
#[test]
fn nothing_a_fits_file_says_is_lost_in_silence() -> io::Result<()> {
    let files = ["stars.fits", "parts.fits", "image.fits"].map(|name| format!("fits_units/{name}"));
    let files = files.each_ref().map(String::as_str);
    let (printed, _) = run("fits-lost", LOST, &files, &[])?;
    assert_eq!(printed, LOST_PRINTED);
    Ok(())
}

/// Reads each table of a file of several, by number, from the end and by name.
const SEVERAL: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table


class Source(Struct):
    id: int
    wide: Quantity[u.arcmin]


def shown(path: str) -> Raises[None, OSError | ValueError]:
    first: DataFrame[Source] = Table.read(path)
    stars: DataFrame[Source] = Table.read(path, hdu=2)
    last: DataFrame[Source] = Table.read(path, hdu=-1)
    named: DataFrame[Source] = Table.read(path, hdu=" galaxies")
    print(first.id, stars.wide, last.id, last.wide, named.wide)
    wanted = "stars"
    for name in [wanted, "Galaxies"]:
        rows: DataFrame[Source] = Table.read(path, columns={"wide": "wide"}, hdu=name)
        print(name, len(rows), Table.info(path, hdu=name).units)
    print(Table.info(path).rows, Table.info(path, hdu=3).rows, Table.info(path, hdu=-2).rows)


def refused(path: str, name: str, number: int) -> Raises[None, OSError]:
    try:
        rows: DataFrame[Source] = Table.read(path, hdu=name)
        print(len(rows))
    except ValueError as error:
        print(error.message)
    try:
        rows: DataFrame[Source] = Table.read(path, hdu=number)
        print(len(rows))
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error)
    try:
        print(Table.info(path, hdu=name))
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, OSError | ValueError]:
    for path in ["several.fits", "several.fits.gz"]:
        shown(path)
        refused(path, "moons", 4)
        refused(path, "flux", 1)
        refused(path, "PRIMARY", -5)
    refused("image.fits", "stars", 0)
    refused("stars.ecsv", "stars", 1)
    with open("text.fits", "w") as file:
        file.write("hello")
    for path in ["text.fits", "long.fits"]:
        try:
            rows: DataFrame[Source] = Table.read(path, hdu="stars")
            print(len(rows))
        except OSError as error:
            print(error)
        with open("long.fits", "w") as file:
            file.write("hello " * 1000)
    try:
        rows: DataFrame[Source] = Table.read("several.fits", format="votable", hdu=1)
        print(len(rows))
    except ValueError as error:
        print(error.message)
"#;

/// What [`SEVERAL`] prints for each of the two files, whose path stands for `PATH`. `AstroPy`
/// 8.0.3 reads the same numbers.
const SEVERAL_PRINTED: &str = "\
[0 1 2] [1. 2. 3.] arcmin [10 11] [30. 15.] arcmin [30. 15.] arcmin
stars 3 ['', 'arcmin']
Galaxies 2 ['', 'deg']
3 2 3
PATH: no HDU is named 'moons'; it has 'FLUX', 'STARS', 'GALAXIES'
PATH: no HDU 4
PATH: no HDU is named 'moons'; it has 'FLUX', 'STARS', 'GALAXIES'
PATH: HDU 1 is an image, not a binary table
PATH: HDU 1 is an image, not a binary table
PATH: HDU 1 is an image, not a binary table
PATH: HDU 0 is the primary HDU, an image, not a binary table
PATH: no HDU -5
PATH: HDU 0 is the primary HDU, an image, not a binary table
";

/// What [`SEVERAL`] prints for a file with no table, and for files that are not read as FITS.
const NO_TABLE_PRINTED: &str = "\
image.fits: no HDU is named 'stars'; its HDUs have no names
image.fits: HDU 0 is the primary HDU, an image, not a binary table
image.fits: no HDU is named 'stars'; its HDUs have no names
stars.ecsv: `hdu=` chooses a table of a FITS file
stars.ecsv: `hdu=` chooses a table of a FITS file
stars.ecsv: `hdu=` chooses a table of a FITS file
text.fits: the file is too short to be FITS
long.fits: the file is cut short inside a header
several.fits: `hdu=` chooses a table of a FITS file, and the format given is 'votable'
";

/// `hdu=` chooses a table as in `AstroPy`, in a gzipped file too, and one that names no table is
/// an error (roadmap 4.2.6.23).
#[test]
fn a_table_is_chosen_by_its_hdu() -> io::Result<()> {
    let files = [
        "fits_units/several.fits",
        "fits_units/several.fits.gz",
        "fits_units/image.fits",
    ];
    let (printed, _) = run("fits-several", SEVERAL, &files, &[])?;
    let of_file = |path: &str, missing: [&str; 2]| {
        SEVERAL_PRINTED
            .replace("PATH: no HDU -5", &format!("{path}: {}", missing[1]))
            .replace("PATH: no HDU 4", &format!("{path}: {}", missing[0]))
            .replace("PATH", path)
    };
    let expected = [
        of_file(
            "several.fits",
            ["the file has no HDU 4", "the file has no HDU -5"],
        ),
        of_file(
            "several.fits.gz",
            [
                "there is no HDU 4; the file has 4",
                "there is no HDU -5; the file has 4",
            ],
        ),
        NO_TABLE_PRINTED.to_owned(),
    ];
    assert_eq!(printed, expected.concat());
    Ok(())
}

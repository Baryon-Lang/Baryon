//! Columns of times and of positions in `VOTable` files (roadmap 4.2.6.18, decision 0100, rules 4,
//! 6 and 7), as version 1.4 of the standard has them.
//!
//! `AstroPy` 8.0.3 refuses to write such columns and reads them as plain numbers. The times and
//! positions expected of an archive's file are those its `Time` and `SkyCoord` make of the same
//! numbers, scale, origin and frame.

use super::time_columns::run;
use std::io;

/// Writes a time in each format and scale and positions in each frame, and reads them back.
const WRITTEN: &str = r#"
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import Table
from astrobaryon.time import Time


class Shot(Struct):
    days: Time
    modified: Time
    year: Time
    text: Time
    spaced: Time
    place: SkyCoord
    old: SkyCoord
    galactic: SkyCoord
    flux: Quantity[u.Jy]


def main() -> Raises[None, OSError | ValueError]:
    rows: list[Shot] = []
    for at in range(2):
        far = float(3 + at) * u.pc
        rows.append(Shot(
            Time(2460311.25 + at, format="jd", scale="tdb"),
            Time(60312.123456789 + at, format="mjd", scale="tai"),
            Time(2024.5 + at, format="jyear", scale="tcb"),
            Time("2024-01-01T10:00:00.123456", scale="utc", precision=6),
            Time("2024-01-01 10:00:00", scale="tt", precision=0),
            SkyCoord(ra=10.5 * u.deg, dec=41.0 * u.deg, distance=far),
            SkyCoord(ra=10.5 * u.deg, dec=41.0 * u.deg, frame="fk4", obstime=Time("1980-01-01")),
            SkyCoord(l=120.5 * u.deg, b=-20.0 * u.deg, frame="galactic"),
            1.5 * u.Jy,
        ))
    shots = DataFrame(rows)
    Table.write(shots, "shots.vot")
    for line in Path("shots.vot").read_text().split("\n"):
        if "SYS" in line or "FIELD" in line:
            print(line.strip())
    print(Table.info("shots.vot"))
    print(Table.info("shots.vot").struct("Shot"))
    back: DataFrame[Shot] = Table.read("shots.vot")
    print(back.days.format, back.days.scale, back.days.jd == shots.days.jd)
    print(back.modified.format, back.modified.scale, back.modified.mjd == shots.modified.mjd)
    print(back.year.format, back.year.scale, back.year.jyear == shots.year.jyear)
    print(back.text.format, back.text.scale, back.text.isot)
    print(back.spaced.format, back.spaced.scale, back.spaced.precision, back.spaced.isot)
    print(back.place.ra.deg, back.place.dec.deg, back.place.distance)
    print(back.old.icrs.ra.deg == shots.old.icrs.ra.deg)
    print(back.galactic.icrs.dec.deg == shots.galactic.icrs.dec.deg)
    Table.write(back[0:0], "none.vot")
    none: DataFrame[Shot] = Table.read("none.vot")
    print(len(none), none.days.scale)
"#;

/// What [`WRITTEN`] prints.
const WRITTEN_PRINTED: &str = r#"<TIMESYS ID="days_scale" refposition="UNKNOWN" timeorigin="JD-origin" timescale="TDB"/>
<TIMESYS ID="modified_scale" refposition="UNKNOWN" timeorigin="MJD-origin" timescale="TAI"/>
<TIMESYS ID="year_scale" refposition="UNKNOWN" timescale="TCB"/>
<TIMESYS ID="text_scale" refposition="UNKNOWN" timescale="UTC"/>
<TIMESYS ID="spaced_scale" refposition="UNKNOWN" timescale="TT"/>
<COOSYS ID="place_frame" system="ICRS"/>
<COOSYS ID="old_frame" equinox="B1950.0" system="eq_FK4"/>
<TIMESYS ID="old.obstime_scale" refposition="UNKNOWN" timeorigin="MJD-origin" timescale="UTC"/>
<COOSYS ID="galactic_frame" system="galactic"/>
<FIELD ID="days" datatype="double" name="days" ref="days_scale" unit="d"/>
<FIELD ID="modified" datatype="double" name="modified" ref="modified_scale" unit="d"/>
<FIELD ID="year" datatype="double" name="year" ref="year_scale" unit="yr"/>
<FIELD ID="text" arraysize="26" datatype="char" name="text" ref="text_scale" xtype="timestamp"/>
<FIELD ID="spaced" arraysize="19" datatype="char" name="spaced" ref="spaced_scale" xtype="timestamp"/>
<FIELD ID="place.ra" datatype="double" name="place.ra" ref="place_frame" unit="deg"/>
<FIELD ID="place.dec" datatype="double" name="place.dec" ref="place_frame" unit="deg"/>
<FIELD ID="place.distance" datatype="double" name="place.distance" ref="place_frame" unit="pc"/>
<FIELD ID="old.ra" datatype="double" name="old.ra" ref="old_frame" unit="deg"/>
<FIELD ID="old.dec" datatype="double" name="old.dec" ref="old_frame" unit="deg"/>
<FIELD ID="old.obstime" datatype="double" name="old.obstime" ref="old.obstime_scale" unit="d"/>
<FIELD ID="galactic.l" datatype="double" name="galactic.l" ref="galactic_frame" unit="deg"/>
<FIELD ID="galactic.b" datatype="double" name="galactic.b" ref="galactic_frame" unit="deg"/>
<FIELD ID="flux" datatype="double" name="flux" unit="Jy"/>
shots.vot: 2 rows, 14 columns
name            type      unit
days            Time      d
modified        Time      d
year            Time      yr
text            Time
spaced          Time
place.ra        SkyCoord  deg
place.dec       SkyCoord  deg
place.distance  SkyCoord  pc
old.ra          SkyCoord  deg
old.dec         SkyCoord  deg
old.obstime     SkyCoord  d
galactic.l      SkyCoord  deg
galactic.b      SkyCoord  deg
flux            float64   Jy
class Shot(Struct):
    days: Time
    modified: Time
    year: Time
    text: Time
    spaced: Time
    place: SkyCoord
    old: SkyCoord
    galactic: SkyCoord
    flux: Quantity[u.Jy]


table: DataFrame[Shot] = Table.read("shots.vot")
jd tdb [ True  True]
mjd tai [ True  True]
jyear tcb [ True  True]
isot utc ['2024-01-01T10:00:00.123456' '2024-01-01T10:00:00.123456']
isot tt 0 ['2024-01-01T10:00:00' '2024-01-01T10:00:00']
[10.5 10.5] [41. 41.] [3. 4.] pc
[ True  True]
[ True  True]
0 tdb
"#;

/// A time or a position written to a `VOTable` is read back as it was.
#[test]
fn times_and_positions_come_back_from_a_votable() -> io::Result<()> {
    let (printed, _) = run("votable-objects-written", WRITTEN, &[], &[])?;
    assert_eq!(printed, WRITTEN_PRINTED);
    Ok(())
}

/// Reads times as archives write them, and refuses those whose scale or date it does not know.
const ARCHIVE: &str = r#"
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import Table
from astrobaryon.time import Time


class Transit(Struct):
    transit: Time
    flux: f64


class Plain(Struct):
    transit: Quantity[u.d]


class Star(Struct):
    place: SkyCoord


def archive(system: str, field: str, cell: str) -> Raises[None, OSError]:
    """Writes `x.vot`, of one row whose time is `cell`."""
    text = f"<VOTABLE version=\"1.4\"><RESOURCE><TIMESYS ID=\"t\" {system}/><TABLE>"
    text += f"<FIELD name=\"transit\" ref=\"t\" {field}/>"
    text += "<FIELD name=\"flux\" datatype=\"double\"/>"
    text += f"<DATA><TABLEDATA><TR><TD>{cell}</TD><TD>1.5</TD></TR></TABLEDATA></DATA>"
    Path("x.vot").write_text(text + "</TABLE></RESOURCE></VOTABLE>")


def time(system: str, field: str, cell: str) -> Raises[None, OSError]:
    """Prints the time of such a file, or why it has none."""
    archive(system, field, cell)
    try:
        read: DataFrame[Transit] = Table.read("x.vot")
        when = read.transit[0]
        print(when.format, when.scale, when.precision, when.jd1, when.jd2)
    except ValueError as error:
        print(error.message)


def place(system: str, prefix: str, second: str = "c") -> Raises[None, OSError]:
    """Prints the position of a file in the frame `system`, with `dec` in that of the `ID`
    `second`, or why it has none."""
    text = f"<VOTABLE version=\"1.4\"><RESOURCE>{system}<TABLE>"
    for name in prefix.split(" "):
        reference = second.copy() if name == "dec" else "c"
        text += f"<FIELD name=\"place.{name}\" datatype=\"double\" unit=\"deg\""
        text += f" ref=\"{reference}\"/>"
    text += "<DATA><TABLEDATA><TR><TD>120.5</TD><TD>-20</TD></TR></TABLEDATA></DATA>"
    Path("x.vot").write_text(text + "</TABLE></RESOURCE></VOTABLE>")
    try:
        read: DataFrame[Star] = Table.read("x.vot")
        print(read.place.icrs.ra.deg, read.place.icrs.dec.deg)
        for one in read.place:
            seen = one.obstime
            if seen is not None:
                print("seen", seen.scale, seen.jyear)
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, OSError | ValueError]:
    double = "datatype=\"double\""
    days = double + " unit=\"d\""
    gaia = "timescale=\"TCB\" timeorigin=\"2455197.5\" refposition=\"BARYCENTER\""
    archive(gaia, days, "1704.25")
    plain: DataFrame[Plain] = Table.read("x.vot")
    print(plain.transit, Table.info("x.vot"))
    time(gaia, days, "1704.25")
    time("timescale=\"TDB\" timeorigin=\"MJD-origin\"", days, "60311.25")
    time("timescale=\"TDT\" timeorigin=\"2451545.0\"", double + " unit=\"s\"", "86400.5")
    time("timescale=\"UTC\" timeorigin=\"JD-origin\"", days.replace("double", "int"), "2460311")
    time("timescale=\"TT\"", double + " unit=\"yr\"", "2024.5")
    text = "datatype=\"char\" xtype=\"timestamp\" arraysize="
    time("timescale=\"UTC\"", text + "\"*\"", "2024-01-01T10:00:00.5")
    time("timescale=\"UTC\"", text + "\"26\"", "2024-01-01T10:00:00.123456")
    time("timescale=\"UTC\"", text + "\"*\"", "")
    time("timescale=\"UTC\"", text + "\"*\"", "yesterday")
    time("timescale=\"GPS\" timeorigin=\"JD-origin\"", days, "2460311")
    time("timescale=\"TT\" timeorigin=\"then\"", days, "2460311")
    time("timescale=\"TT\"", days, "2460311")
    time("timescale=\"TT\" timeorigin=\"JD-origin\"", double + " unit=\"m\"", "1")
    time("timescale=\"TT\"", days + " arraysize=\"2\"", "1 2")
    archive("timescale=\"TT\"", days, "1")
    Path("x.vot").write_text(Path("x.vot").read_text().replace("ref=\"t\"", "ref=\"u\""))
    try:
        lost: DataFrame[Transit] = Table.read("x.vot")
        print(lost)
    except ValueError as error:
        print(error.message)
    place("<COOSYS ID=\"c\" system=\"ICRS\"/>", "ra dec")
    place("<COOSYS ID=\"c\" system=\"eq_FK5\" equinox=\"J1975\"/>", "ra dec")
    place("<COOSYS ID=\"c\" system=\"FK4\"/>", "ra dec")
    place("<COOSYS ID=\"c\" system=\"GALACTIC\"/>", "l b")
    place("<COOSYS ID=\"c\" system=\"supergalactic\"/>", "sgl sgb")
    place("<COOSYS ID=\"c\" system=\"galactic\"/>", "ra dec")
    place("<COOSYS ID=\"c\" system=\"eq_FK5\" equinox=\"nan\"/>", "ra dec")
    place("<COOSYS ID=\"c\" system=\"ecl_FK5\"/>", "ra dec")
    place("<COOSYS ID=\"c\" system=\"ICRS\" epoch=\"J2016.0\"/>", "ra dec")
    place("<COOSYS ID=\"c\" system=\"ICRS\" epoch=\"2015.5\"/>", "ra dec")
    place("<COOSYS ID=\"c\" system=\"ICRS\" epoch=\"soon\"/>", "ra dec")
    place("", "ra dec")
    place("", "x y")
    first = "<COOSYS ID=\"c\" system=\"ICRS\"/>"
    place(first + "<COOSYS ID=\"d\" system=\"eq_FK5\" equinox=\"B1950\"/>", "ra dec", "d")
    place("<COOSYS ID=\"c\" system=\"FK5\"/>"
        + "<COOSYS ID=\"d\" system=\"eq_FK5\" equinox=\"2000.0\"/>", "ra dec", "d")
    try:
        when = DataFrame([Transit(Time(1.7e9, format="unix", scale="utc"), 1.0)])
        Table.write(when, "y.vot")
    except ValueError as error:
        print(error.message)
    ecliptic = SkyCoord(1.0 * u.deg, 2.0 * u.deg, frame="barycentricmeanecliptic")
    try:
        Table.write(DataFrame([Star(ecliptic)]), "y.vot")
    except ValueError as error:
        print(error.message)
    print(Path("y.vot").exists())
"#;

/// What [`ARCHIVE`] prints.
const ARCHIVE_PRINTED: &str = r#"[1704.25] d x.vot: 1 rows, 2 columns
name     type     unit
transit  Time     d
flux     float64
jd tcb 3 2456902.0 -0.25
mjd tdb 3 2460312.0 -0.25
jd tt 3 2451546.0 5.78703703713046e-06
jd utc 3 2460311.0 0.0
jyear tt 3 2460494.0 -0.375
isot utc 3 2460311.0 -0.0833275462962963
isot utc 6 2460311.0 -0.08333190444444444
column 'transit', row 1: there is no time here, and a `Time` cannot be missing
column 'transit': Input values did not match the format class isot:
ValueError: Time yesterday does not match isot format
x.vot: the column 'transit' holds times that `Table` does not read: float64 in 'd' from 'JD-origin' in the scale 'GPS'; read it as a number or a text
x.vot: the column 'transit' holds times that `Table` does not read: float64 in 'd' from 'then' in the scale 'TT'; read it as a number or a text
x.vot: the column 'transit' holds times that `Table` does not read: float64 in 'd' in the scale 'TT'; read it as a number or a text
x.vot: the column 'transit' holds times that `Table` does not read: float64 in 'm' from 'JD-origin' in the scale 'TT'; read it as a number or a text
x.vot: the column 'transit' holds times that `Table` does not read: float64 [2] in 'd' in the scale 'TT'; read it as a number or a text
x.vot: the column 'transit' has no scale of time: it names no `TIMESYS` of the file; read it as a number or a text and make a `Time` of it
[120.5] [-20.]
[120.77658669] [-20.07092766]
[121.05316909] [-20.14245553]
[9.74364615] [42.81288848]
[175.38357452] [-9.00297106]
x.vot: the column 'place' is in the frame 'galactic', which has no 'ra'; its parts are 'l' and so on
x.vot: the column 'place' has the equinox 'nan', not a year
x.vot: the column 'place' is in the frame 'ecl_FK5', not read yet
[120.5] [-20.]
seen tt 2016.0
[120.5] [-20.]
seen tt 2015.5
x.vot: the column 'place' has the epoch 'soon', not a year
x.vot: the column 'place' has no frame: 'place.ra' names no `COOSYS` of the file; read its parts and make a `SkyCoord` of them
x.vot: the table has no column 'place'; it has place.x, place.y
x.vot: the column 'place' is in two frames: 'place.ra' in 'ICRS' and 'place.dec' in 'eq_FK5' of B1950
[120.49999341] [-19.99999395]
y.vot: the column 'transit' holds times in the format 'unix', which a VOTable does not have; make them again in days, `Time(t.mjd, format="mjd", scale=t.scale)`
y.vot: the column 'place' holds positions in the frame 'barycentricmeanecliptic', which a VOTable does not have; transform them first, with `place.icrs`
False
"#;

/// The times and frames of an archive's file are read from its `TIMESYS` and `COOSYS`, and one that
/// they do not settle is an error that names the column.
#[test]
fn an_archives_times_and_frames_are_read_or_refused() -> io::Result<()> {
    let (printed, _) = run("votable-objects-archive", ARCHIVE, &[], &[])?;
    assert_eq!(printed, ARCHIVE_PRINTED);
    Ok(())
}

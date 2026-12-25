//! Frames with columns of times, built and run (roadmap 4.2.6.4, decision 0100, rules 6 and 8):
//! what each operation on a frame does to such a column, and how `Table.read` and `Table.write`
//! keep its format, scale and precision, as `AstroPy` 8.0.3 does.
//!
//! The files are those of `tests/fixtures/ecsv_tables`, which `generate.py` there wrote.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The path of the file `name` of `tests/fixtures`.
pub(super) fn fixture(name: &str) -> PathBuf {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures")).join(name)
}

/// Builds `program` as the package `name`, with copies of the fixtures `files` beside it, runs it
/// in its directory, under Valgrind when that is there, which must find no invalid access and no
/// memory lost, and returns what it printed and the bytes of each file `kept` that it wrote.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
pub(super) fn run(
    name: &str,
    program: &str,
    files: &[&str],
    kept: &[&str],
) -> io::Result<(String, Vec<Vec<u8>>)> {
    let program = program.strip_prefix('\n').unwrap_or(program);
    let directory = package(name, &[("main.byn", program)])?;
    for file in files {
        let from = fixture(file);
        fs::copy(&from, directory.join(from.file_name().unwrap_or_default()))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let checked = Command::new("valgrind")
        .args(["--quiet", "--error-exitcode=9", "--leak-check=full"])
        .arg("--errors-for-leak-kinds=definite")
        .arg(&executable)
        .current_dir(&directory)
        .output();
    let ran = match checked {
        Ok(output) => output,
        Err(_) => Command::new(&executable).current_dir(&directory).output()?,
    };
    assert!(ran.status.success(), "{}", stderr(&ran));
    let written = kept
        .iter()
        .map(|file| fs::read(directory.join(file)))
        .collect::<io::Result<_>>()?;
    Ok((String::from_utf8_lossy(&ran.stdout).into_owned(), written))
}

/// Reads, chooses, sorts, joins, stacks and changes the rows and columns of a frame of times.
const ROWS: &str = r#"
from astrobaryon import units as u
from astrobaryon.time import Time


class Shot(Struct):
    kind: i64
    when: Time
    flux: f64 | None


def main() -> Raises[None, ValueError]:
    start = Time("2024-01-01 00:00:00", scale="tdb")
    shots = DataFrame([
        Shot(1, start + 2.0 * u.day, 1.5),
        Shot(1, start, None),
        Shot(2, Time("2024-01-02", scale="utc"), 3.5),
    ])
    print(shots)
    print(shots.when.scale, shots.when.jd, shots.when[1].iso, shots[2].when.iso)
    print(shots[shots.when > start].flux, shots[1:].when.iso, shots.tail(1).when.jd)
    print(shots.sort_values("when").when.iso)
    print(shots.sort_values("when", ascending=False).kind)
    for shot in shots.itertuples():
        print(shot.kind, shot.when.utc.iso)
    for kind, some in shots.groupby("kind"):
        print(kind, some.when.yday)
    print(shots.dropna().when.iso, shots.fillna(0.0).when.iso[1])
    print(shots.drop_duplicates(subset=["kind"]).when.iso)
    print(shots.merge(DataFrame({"kind": Array([2]), "name": Array(["b"])}), on="kind"))
    late = DataFrame({
        "kind": Array([3]),
        "when": Time(["2024-01-05"], scale="utc"),
        "flux": Array([9.5]),
    })
    print(concat([shots, late.assign(flux=Array([None, 9.5])[1:])]).when.iso)
    more = shots.copy().assign(first=start.utc)
    more.when = more.when.tt
    print(more[["first", "when"]].rename(columns={"first": "from_"}))
    none = shots[shots.when < start]
    print(len(none), none.when.scale, len(concat([none, shots])))
    print(DataFrame({"when": Time(Array([60310.25]), format="mjd")}))
"#;

/// What [`ROWS`] prints.
const ROWS_PRINTED: &str = r"   kind                    when  flux
0     1 2024-01-03 00:00:00.000   1.5
1     1 2024-01-01 00:00:00.000  <NA>
2     2 2024-01-02 00:01:09.184   3.5
tdb [2460312.5        2460310.5        2460311.50080074] 2024-01-01 00:00:00.000 2024-01-02 00:01:09.184
[1.5 3.5] ['2024-01-01 00:00:00.000' '2024-01-02 00:01:09.184'] [2460311.50080074]
['2024-01-01 00:00:00.000' '2024-01-02 00:01:09.184'
 '2024-01-03 00:00:00.000']
[1 2 1]
1 2024-01-02 23:58:50.816
1 2023-12-31 23:58:50.816
2 2024-01-02 00:00:00.000
1 ['2024:003:00:00:00.000' '2024:001:00:00:00.000']
2 ['2024:002:00:01:09.184']
['2024-01-03 00:00:00.000' '2024-01-02 00:01:09.184'] 2024-01-01 00:00:00.000
['2024-01-03 00:00:00.000' '2024-01-02 00:01:09.184']
   kind                    when  flux name
0     2 2024-01-02 00:01:09.184   3.5    b
['2024-01-03 00:00:00.000' '2024-01-01 00:00:00.000'
 '2024-01-02 00:01:09.184' '2024-01-05 00:01:09.184']
                    from_                    when
0 2023-12-31 23:58:50.816 2024-01-03 00:00:00.000
1 2023-12-31 23:58:50.816 2024-01-01 00:00:00.000
2 2023-12-31 23:58:50.816 2024-01-02 00:01:09.184
0 tdb 3
       when
0  60310.25
";

/// A column of times has one scale: a time or a frame of another scale put into it is converted
/// to it, and every way to choose rows keeps scale, format and precision.
#[test]
fn a_frame_keeps_the_scale_of_its_times() -> io::Result<()> {
    let (printed, _) = run("frame-times", ROWS, &[], &[])?;
    assert_eq!(printed, ROWS_PRINTED);
    Ok(())
}

/// Reads a column of times in each format, prints the parts of each, and writes the table again;
/// then writes and reads a table with no rows.
const FORMATS: &str = r#"
from astrobaryon.table import Table
from astrobaryon.time import Time


class Row(Struct):
    t_jd: Time
    t_mjd: Time
    t_iso: Time
    t_isot: Time
    t_unix: Time
    t_unix_tai: Time
    t_gps: Time
    t_cxcsec: Time
    t_decimalyear: Time
    t_jyear: Time
    t_byear: Time
    t_jyear_str: Time
    t_byear_str: Time
    t_yday: Time
    t_fits: Time
    t_datetime: Time


class Gap(Struct):
    count: i64 | None
    note: str | None


def show(name: str, times: Time[Array[f64, 1]]) -> None:
    print(name, times.scale, times.precision)
    for time in times:
        print(time.jd1, time.jd2)


def main() -> Raises[None, OSError | ValueError]:
    rows: DataFrame[Row] = Table.read("times.ecsv")
    Table.write(rows, "written.ecsv")
    show("t_jd", rows.t_jd)
    show("t_mjd", rows.t_mjd)
    show("t_iso", rows.t_iso)
    show("t_isot", rows.t_isot)
    show("t_unix", rows.t_unix)
    show("t_unix_tai", rows.t_unix_tai)
    show("t_gps", rows.t_gps)
    show("t_cxcsec", rows.t_cxcsec)
    show("t_decimalyear", rows.t_decimalyear)
    show("t_jyear", rows.t_jyear)
    show("t_byear", rows.t_byear)
    show("t_jyear_str", rows.t_jyear_str)
    show("t_byear_str", rows.t_byear_str)
    show("t_yday", rows.t_yday)
    show("t_fits", rows.t_fits)
    show("t_datetime", rows.t_datetime)
    Table.write(rows[0:0], "none.ecsv")
    none: DataFrame[Row] = Table.read("none.ecsv")
    assert len(none) == 0 and none.t_byear_str.scale == "tai" and none.t_fits.precision == 4
    Table.write(DataFrame([Gap(1, None), Gap(None, "two")]), "gaps.ecsv")
    gaps: DataFrame[Gap] = Table.read("gaps.ecsv")
    assert gaps.count.isna().sum() == 1 and gaps.note.isna().sum() == 1
"#;

/// Times in every format have the bits `AstroPy` reads, and are written as it writes them.
#[test]
fn times_in_a_file_keep_format_scale_and_precision() -> io::Result<()> {
    let files = ["ecsv_tables/times.ecsv"];
    let (printed, written) = run("times-formats", FORMATS, &files, &["written.ecsv"])?;
    let expected = fs::read_to_string(fixture("ecsv_tables/times-expected.txt"))?;
    assert_eq!(printed, expected);
    let original = fs::read_to_string(fixture("ecsv_tables/times.ecsv"))?;
    assert_eq!(String::from_utf8_lossy(&written[0]), original);
    Ok(())
}

/// Reads columns that hold more than a `Time` keeps, or no times, and prints each error.
const LOST: &str = r#"
from astrobaryon.table import Table
from astrobaryon.time import Time


class One(Struct):
    when: Time


class Text(Struct):
    when: str


def main() -> Raises[None, OSError | ValueError]:
    for name in ["missing", "placed", "plotted", "rotated", "day"]:
        try:
            one: DataFrame[One] = Table.read("times-lost.ecsv", columns={"when": name})
            print(name, one.when.iso)
        except ValueError as error:
            print(error.message)
    with open("times-lost.ecsv") as file:
        lost = file.read()
    with open("times-later.ecsv", "w") as file:
        file.write(lost.replace("format: plot_date", "format: datetime64"))
    try:
        one: DataFrame[One] = Table.read("times-later.ecsv", columns={"when": "plotted"})
        print(one.when.iso)
    except ValueError as error:
        print(error.message)
    try:
        text: DataFrame[Text] = Table.read("times.ecsv", columns={"when": "t_iso"})
        print(text)
    except ValueError as error:
        print(error.message)
    print(Table.info("times-lost.ecsv").struct("Lost"))
    print(Table.info("times.ecsv").fields[2])
    leap = Time(["2017-01-01 00:00:36"], format="datetime", scale="tai").utc
    try:
        Table.write(DataFrame({"when": leap}), "leap.ecsv")
    except ValueError as error:
        print(error.message)
"#;

/// What [`LOST`] prints.
const LOST_PRINTED: &str = r#"column 'missing', row 2: there is no time here, and a `Time` cannot be missing
times-lost.ecsv: the column 'placed' is stored as part of 'placed', a Time with a place on Earth, which `Table` does not read yet
plotted ['2024-01-01 00:00:00.000' '2025-01-02 00:00:00.000']
times-lost.ecsv: the column 'rotated' is stored as part of 'rotated', a Time held in 2 columns, which `Table` does not read yet
times-lost.ecsv: the column 'day' holds float64, not times; read it as that type and make a `Time` of it
times-later.ecsv: the column 'plotted' is stored as part of 'plotted', a Time in the format datetime64, which `Table` does not read yet
times.ecsv: the column 't_iso' holds times; declare the field as a `Time`
class Lost(Struct):
    # "missing": Time, which `Table` does not read yet
    # "placed": Time with a place on Earth, which `Table` does not read yet
    plotted: Time
    # "rotated": Time held in 2 columns, which `Table` does not read yet
    # "rotated._delta_ut1_utc": Time held in 2 columns, which `Table` does not read yet
    day: f64


table: DataFrame[Lost] = Table.read("times-lost.ecsv")
Time
Time 2017-01-01 00:00:00 is within a leap second but `datetime` does not support leap seconds. Use the `leap_second_strict` argument of the `Time.to_datetime()` method with value of 'raise', 'warn', or 'silent' to control how leap seconds are handled.
"#;

/// A missing time, a place on Earth, a format or an offset `Time` does not have, plain numbers,
/// and times read as text are errors that say so; none is read as something it is not.
#[test]
fn what_a_time_does_not_hold_is_named() -> io::Result<()> {
    let files = ["ecsv_tables/times.ecsv", "ecsv_tables/times-lost.ecsv"];
    let (printed, _) = run("times-lost", LOST, &files, &[])?;
    assert_eq!(printed, LOST_PRINTED);
    Ok(())
}

/// Prints a frame with times in the format `datetime`, one of them in a leap second.
const DATETIMES: &str = r#"
from astrobaryon.time import Time


class Shot(Struct):
    when: Time


def main() -> Raises[None, ValueError]:
    shots = DataFrame([
        Shot(Time("2020-01-02 03:04:05", format="datetime", scale="utc")),
        Shot(Time("2020-01-02 03:04:05.25", scale="utc")),
        Shot(Time("2016-12-31 23:59:60.5", scale="utc")),
    ])
    print(shots)
"#;

/// What [`DATETIMES`] prints.
const DATETIMES_PRINTED: &str = r"                        when
0        2020-01-02 03:04:05
1 2020-01-02 03:04:05.250000
2 2016-12-31 23:59:60.500000
";

/// A column in the format `datetime` prints as Python writes one, and a time in a leap second,
/// which no `datetime` holds, does not stop the program.
#[test]
fn a_column_of_datetimes_is_printed() -> io::Result<()> {
    let (printed, _) = run("times-datetimes", DATETIMES, &[], &[])?;
    assert_eq!(printed, DATETIMES_PRINTED);
    Ok(())
}

/// Makes times from a column of texts, orders them, and takes the first and last of each group.
/// Two of the times differ by less than one `f64` of days shows, and two are the same.
const GROUPED: &str = r#"
from astrobaryon.table import Table
from astrobaryon.time import Time


class Entry(Struct):
    kind: str
    date: str


def main() -> Raises[None, OSError | ValueError]:
    entries = DataFrame([
        Entry("b", "2024-01-03T00:00:00.000000002"), Entry("a", "2024-01-05T12:00:00"),
        Entry("b", "2024-01-03T00:00:00.000000001"), Entry("a", "2024-01-02T12:00:00"),
        Entry("b", "2024-01-03T00:00:00.000000002"), Entry("a", "2024-01-04T18:00:00"),
    ])
    times = Time(entries.date, scale="tt", precision=9)
    print(times.argsort(), times.argmin(), times.argmax())
    print(times.min().isot, times.max().isot, times.mean().isot)
    print(times.sort().isot[2:5])
    leap = Time(["2016-12-31T00:00:00", "2017-01-02T00:00:00"])
    print(leap.mean().isot, leap.tai.mean().isot, leap.mean().scale)
    shots = entries.assign(seen=times)
    print(shots.groupby("kind").agg(first=("seen", "min"), last=("seen", "max")))
    ends = shots.groupby("kind").agg(end=("seen", "last"), n=("seen", "count"), m=("seen", "size"))
    print(ends)
    found = shots.groupby("kind", sort=False).agg(one=("seen", "first"), last=("seen", "max"))
    print(found.kind, found.one.isot, found.one.scale, found.last.isot)
    none = shots[shots.kind == "c"].groupby("kind").agg(first=("seen", "min"))
    print(len(none), none.first.scale)
    try:
        Time(Array(["2024-01-03", "soon"]), format="iso")
    except ValueError as error:
        print(error.message)
    try:
        plain: DataFrame[Entry] = Table.read("log.txt")
        print(plain)
    except ValueError as error:
        print(error.message)
"#;

/// What [`GROUPED`] prints.
const GROUPED_PRINTED: &str = r"[3 2 0 4 5 1] 3 1
2024-01-02T12:00:00.000000000 2024-01-05T12:00:00.000000000 2024-01-03T15:00:00.000000001
['2024-01-03T00:00:00.000000002' '2024-01-03T00:00:00.000000002'
 '2024-01-04T18:00:00.000000000']
2016-12-31T23:59:60.500 2017-01-01T00:00:36.500 utc
  kind                         first                          last
0    a 2024-01-02T12:00:00.000000000 2024-01-05T12:00:00.000000000
1    b 2024-01-03T00:00:00.000000001 2024-01-03T00:00:00.000000002
  kind                           end  n  m
0    a 2024-01-04T18:00:00.000000000  3  3
1    b 2024-01-03T00:00:00.000000002  3  3
['b' 'a'] ['2024-01-03T00:00:00.000000002' '2024-01-05T12:00:00.000000000'] tt ['2024-01-03T00:00:00.000000002' '2024-01-05T12:00:00.000000000']
0 tt
Input values did not match the format class iso:
ValueError: Time soon does not match iso format
log.txt: the file's name does not say its format; end it in .ecsv, .csv, .fits or .vot, or give `format=`
";

/// `min`, `max`, `sort` and the reductions of `agg` choose times by all the digits they hold, as
/// `AstroPy`'s methods do.
#[test]
fn the_first_and_last_time_of_a_group_are_found() -> io::Result<()> {
    let (printed, _) = run("times-grouped", GROUPED, &[], &[])?;
    assert_eq!(printed, GROUPED_PRINTED);
    Ok(())
}

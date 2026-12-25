//! The `astrobaryon.utils.iers` module (roadmap 4.2.2.1), built and run: UT1-UTC and polar
//! motion from the release's Earth orientation table and from a `finals2000A` file, as `AstroPy`
//! 8.0.2's `IERS_A` gives them, to the last bit.
//!
//! The release's table is checked against `tests/fixtures/astropy/iers.txt`, 408 times recorded
//! by `tests/fixtures/astropy/record.py` with `AstroPy`'s `IERS_A` reading the same USNO file the
//! table was written from, among them the days around the leap seconds of 2015 and 2016 and a time
//! on a leap second. A file is checked with `tests/fixtures/iers/finals2000A-slice.all`, 41 days
//! of that file and three of its empty lines, at the times this `AstroPy` script printed:
//!
//! ```text
//! from astropy.utils import iers
//! from astropy.time import Time
//! t = iers.IERS_A.read("finals2000A-slice.all")
//! print(len(t), t.meta["predictive_mjd"])
//! for s in ["2026-11-20T12:00:00", "2026-11-30T18:30:00", "2026-12-20T23:00:00"]:
//!     tt = Time(s, scale="utc"); x, y = t.pm_xy(tt.jd1, tt.jd2)
//!     print(tt.jd1, tt.jd2, t.ut1_utc(tt.jd1, tt.jd2).value, x.value, y.value)
//! iers.conf.iers_degraded_accuracy = "ignore"
//! print(t.ut1_utc(2461425.5, 0.0).value, t.ut1_utc(2461300.5, 0.0).value)
//! ```
//!
//! `AstroPy` raises `IERSRangeError` for 2461425.5 and 2461300.5 without the setting; Baryon's
//! message is its own, since it names the table's dates and the way to a newer file.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The directory of a fixture set under `tests/fixtures`.
fn fixtures(set: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(set)
}

/// Builds `program` as the package `name` with the files `extra` beside it, runs it there, and
/// gives what it printed.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build, or does not exit with status 0.
fn run(name: &str, program: &str, extra: &[(&str, String)]) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    for (file, text) in extra {
        fs::write(directory.join(file), text)?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The numbers of a line of fields, each read as an `f64`; fields that are not numbers are
/// skipped.
fn numbers(line: &str) -> Vec<u64> {
    line.split(' ')
        .filter_map(|field| field.parse::<f64>().ok())
        .map(f64::to_bits)
        .collect()
}

/// The release's table gives the UT1-UTC and polar motion `AstroPy` recorded, bit for bit, at every
/// time of `iers.txt`.
#[test]
fn bundled_table_matches_astropy_to_the_bit() {
    let program = r##"from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, IERSRangeError | OSError | ValueError]:
    table = IERS_A.open()
    with open("cases.txt") as cases:
        for line in cases:
            if line.startswith("#"):
                continue
            fields = line.split()
            jd1 = float(fields[0])
            jd2 = float(fields[1])
            x, y = table.pm_xy(jd1, jd2)
            print(table.ut1_utc(jd1, jd2).value, x.value, y.value)
"##;
    let cases = fs::read_to_string(fixtures("astropy").join("iers.txt")).unwrap();
    let printed = run("iers-bundled", program, &[("cases.txt", cases.clone())]).unwrap();
    let cases: Vec<&str> = cases
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    assert_eq!(printed.lines().count(), cases.len());
    for (case, line) in cases.iter().zip(printed.lines()) {
        let want = numbers(case);
        let got = numbers(line);
        assert_eq!(got, want[2..], "{case}: got {line}");
    }
}

/// A `finals2000A` file read with `IERS_A.read(path)` gives `AstroPy`'s values, its predictive day
/// and its last date; a time past its end, or before its start, raises `IERSRangeError` with the
/// table's dates, until `iers_degraded_accuracy` is `"ignore"`, which gives the end values.
#[test]
fn a_finals_file_reads_as_astropy_reads_it() {
    let program = r#"from astrobaryon.utils.iers import IERS_A, IERSRangeError


def show(table: IERS_A, jd1: f64, jd2: f64):
    try:
        x, y = table.pm_xy(jd1, jd2)
        print(table.ut1_utc(jd1, jd2).value, x.value, y.value)
    except IERSRangeError as error:
        print(error.message)


def main() -> Raises[None, OSError | ValueError]:
    table = IERS_A.read("finals2000A-slice.all")
    print(len(table.mjd), table.predictive_mjd(), table.last_date())
    show(table, 2461365.0, 0.0)
    show(table, 2461375.0, 0.27083333333333337)
    show(table, 2461395.0, 0.45833333333333337)
    show(table, 2461425.5, 0.0)
    show(table, 2461300.5, 0.0)
    table.iers_degraded_accuracy = "ignore"
    show(table, 2461425.5, 0.0)
    show(table, 2461300.5, 0.0)
"#;
    let slice = fs::read_to_string(fixtures("iers").join("finals2000A-slice.all")).unwrap();
    let printed = run(
        "iers-finals-file",
        program,
        &[("finals2000A-slice.all", slice)],
    )
    .unwrap();
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(lines[0], "41 61371.0 2026-12-26");
    assert_eq!(numbers(lines[1]), numbers("-0.0774726 0.115125 0.331771"));
    assert_eq!(
        numbers(lines[2]),
        numbers("-0.09049713333333333 0.10874291666666666 0.33845325000000004")
    );
    assert_eq!(
        numbers(lines[3]),
        numbers("-0.1120588 0.09543770833333333 0.3536680833333333")
    );
    let outside = |mjd: &str| {
        format!(
            "the time MJD {mjd} is outside the Earth orientation table, which covers 2026-11-16 \
             to 2026-12-26 (finals2000A-slice.all). Read a newer finals2000A file, from \
             https://maia.usno.navy.mil/ser7/finals2000A.all, with IERS_A.read(path) or as \
             iers_file in [utils.iers.iers] of the settings file, or set \
             iers_degraded_accuracy = \"ignore\" to use the table's end values with reduced \
             accuracy."
        )
    };
    assert_eq!(lines[4], outside("61425.0"));
    assert_eq!(lines[5], outside("61300.0"));
    assert_eq!(numbers(lines[6])[0], (-0.115_238_2_f64).to_bits());
    assert_eq!(numbers(lines[7])[0], (-0.070_626_f64).to_bits());
    assert_eq!(lines.len(), 8);
}

/// `return_status=True` gives `AstroPy`'s values and status codes every six hours of a file and
/// past both its ends, where nothing is raised, and Bulletin B's code for a day long past.
#[test]
fn a_value_s_status_is_astropy_s() {
    let program = r#"from astrobaryon.utils.iers import FROM_IERS_B, IERS_A


def main() -> Raises[None, OSError | ValueError]:
    table = IERS_A.read("finals2000A-slice.all")
    for quarter in range(-2, 172):
        mjd = 61359.75 + quarter * 0.25
        ut1, status = table.ut1_utc(2400000.5, mjd, return_status=True)
        x, y, pole = table.pm_xy(2400000.5, mjd, return_status=True)
        print(mjd, ut1.value, status, x.value, y.value, pole)
    _, status = IERS_A.open().ut1_utc(2400000.5, 45000.25, return_status=True)
    print(status == FROM_IERS_B)
"#;
    let read = |file: &str| fs::read_to_string(fixtures("iers").join(file)).unwrap();
    let slice = [("finals2000A-slice.all", read("finals2000A-slice.all"))];
    let printed = run("iers-status", program, &slice).unwrap();
    assert_eq!(printed, read("statuses.txt") + "True\n");
}

/// A file whose days skip one raises `ValueError` naming the gap, and a file that does not exist
/// raises `OSError`.
#[test]
fn a_broken_finals_file_raises() {
    let program = r#"from astrobaryon.utils.iers import IERS_A


def main():
    for path in ["gap.all", "missing.all"]:
        try:
            table = IERS_A.read(path)
            print(len(table.mjd))
        except ValueError as error:
            print(error.message)
        except OSError as error:
            print(error.filename, error.strerror)
"#;
    let slice = fs::read_to_string(fixtures("iers").join("finals2000A-slice.all")).unwrap();
    let mut lines: Vec<&str> = slice.lines().collect();
    lines.remove(5);
    let gap = lines.join("\n") + "\n";
    let printed = run("iers-broken-file", program, &[("gap.all", gap)]).unwrap();
    assert_eq!(
        printed,
        "gap.all: the day after MJD 61364.0 is MJD 61366.0\n\
         missing.all No such file or directory\n"
    );
}

/// The first example of the reference page, `docs/reference/earth-orientation.md`, prints what
/// the page says, which is what `AstroPy` prints for the same steps.
#[test]
fn the_reference_example_prints_astropys_values() {
    let program = r#"from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, IERSRangeError]:
    table = IERS_A.open()
    # 2017-01-01 06:00 UTC as a two-part Julian date, six hours after a leap second.
    jd1 = 2457755.0
    jd2 = -0.25
    print(f"UT1-UTC: {table.ut1_utc(jd1, jd2):.7f}")
    x, y = table.pm_xy(jd1, jd2)
    print(f"pole: x = {x:.6f}, y = {y:.6f}")
"#;
    let printed = run("iers-reference-example", program, &[]).unwrap();
    assert_eq!(
        printed,
        "UT1-UTC: 0.5910268 s\npole: x = 0.080406 arcsec, y = 0.263204 arcsec\n"
    );
}

/// A blank UT1-UTC flag keeps its day, as a space, so the flags after it stay with theirs and
/// `predictive_mjd` gives `AstroPy`'s day, 51545.0 for these two lines; a file with no
/// prediction gives the day after its last. The blank flag used to be dropped, which moved every
/// later flag a day back and, on the last day, panicked (issue #1780).
#[test]
fn a_blank_flag_keeps_its_day() {
    let program = r#"from astrobaryon.utils.iers import IERS_A


def main() -> Raises[None, OSError | ValueError]:
    for path in ["blank-then-predicted.all", "blank.all"]:
        table = IERS_A.read(path)
        print(f"[{table.ut1_flags}]", table.predictive_mjd(), table.last_date())
"#;
    let blank = "       51544.00 I  0.100000          0.200000             0.3000000\n";
    let predicted = "       51545.00 I  0.100000          0.200000            P0.3000000\n";
    let files = [
        ("blank-then-predicted.all", format!("{blank}{predicted}")),
        ("blank.all", blank.to_owned()),
    ];
    let printed = run("iers-blank-flag", program, &files).unwrap();
    assert_eq!(printed, "[ P] 51545.0 2000-01-02\n[ ] 51545.0 2000-01-01\n");
}

/// A day or a measurement that is not finite, or is a billion or more, raises `ValueError`
/// naming the file and the text. Such a day used to be read, and `last_date` panicked (issue
/// #1781).
#[test]
fn numbers_no_day_can_have_raise() {
    let program = r#"from astrobaryon.utils.iers import IERS_A


def main() -> Raises[None, OSError]:
    for path in ["huge-day.all", "nan-day.all", "huge-ut1.all", "nan-pole.all"]:
        try:
            print(IERS_A.read(path).last_date())
        except ValueError as error:
            print(error.message)
"#;
    let line = |day: &str, x: &str, ut1: &str| {
        format!("       {day:>8} I {x:>9}          0.200000            I{ut1:>10}\n")
    };
    let files = [
        ("huge-day.all", line("1e20", "0.100000", "0.3000000")),
        ("nan-day.all", line("nan", "0.100000", "0.3000000")),
        ("huge-ut1.all", line("51544.00", "0.100000", "1e300")),
        ("nan-pole.all", line("51544.00", "nan", "0.3000000")),
    ];
    let printed = run("iers-bad-numbers", program, &files).unwrap();
    assert_eq!(
        printed,
        "huge-day.all: `1e20` is not a day or a measurement\n\
         nan-day.all: `nan` is not a day or a measurement\n\
         huge-ut1.all: `1e300` is not a day or a measurement\n\
         nan-pole.all: `nan` is not a day or a measurement\n"
    );
}

/// `IERS_B` reads an `eopc04` file as `AstroPy` does, over a leap second and past both ends, and
/// refuses a file of another format, one that skips a day and one without days (roadmap 4.2.2.6).
#[test]
fn a_file_of_final_values_reads_as_astropy_reads_it() {
    let program = r#"from astrobaryon.utils.iers import IERS_B


def refused(path: str) -> Raises[None, OSError]:
    try:
        _ = IERS_B.read(path)
    except ValueError as error:
        print(error)


def main() -> Raises[None, OSError | ValueError]:
    table = IERS_B.open("made.txt")
    times = [
        (2457198.5, 0.0), (2457200.0, 0.1), (2457203.5, 0.999), (2457204.5, 0.25),
        (2457209.0, 0.25), (2457209.5, 0.5), (2457198.0, 0.25),
    ]
    for jd1, jd2 in times:
        ut1, source = table.ut1_utc(jd1, jd2, return_status=True)
        x, y, pole = table.pm_xy(jd1, jd2, return_status=True)
        print(ut1.value, x.value, y.value, source, pole)
    refused("finals.all")
    refused("gap.txt")
    refused("heading.txt")
"#;
    let read = |name: &str| fs::read_to_string(fixtures("iers").join(name)).unwrap();
    let made = read("eopc04-made.txt");
    let keep = |wanted: fn(usize) -> bool| -> String {
        made.lines()
            .enumerate()
            .filter(|(index, _)| wanted(*index))
            .map(|(_, line)| format!("{line}\n"))
            .collect()
    };
    let printed = run(
        "iers-final",
        program,
        &[
            ("made.txt", made.clone()),
            ("finals.all", read("finals2000A-slice.all")),
            ("gap.txt", keep(|index| index != 8)),
            ("heading.txt", keep(|index| index < 6)),
        ],
    )
    .unwrap();
    let (values, errors) = printed.split_at(read("eopc04-made.expected").len());
    assert_eq!(values, read("eopc04-made.expected"));
    let errors: Vec<&str> = errors.lines().collect();
    assert_eq!(errors.len(), 3, "{errors:?}");
    assert!(errors[0].contains("could not convert") || errors[0].starts_with("finals.all"));
    assert_eq!(
        errors[1..],
        [
            "gap.txt: the day after MJD 57199.0 is MJD 57201.0",
            "heading.txt holds no Earth orientation data",
        ]
    );
}

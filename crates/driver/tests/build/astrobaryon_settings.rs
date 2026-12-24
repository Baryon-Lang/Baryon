//! `AstroBaryon`'s settings file (roadmap 4.2.13.1), built and run: where `astrobaryon.utils.iers`
//! finds it, the defaults `earth_orientation_table()` takes from it, and the error for each kind of
//! line the reader refuses, each naming the file and the line. The program runs once per case with
//! the environment it would meet, so no test reads or writes the real user folder.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// A program that prints where its default table comes from, its setting, and UT1-UTC long
/// past the release's table, or the message of the error it meets.
const PROGRAM: &str = r#"from astrobaryon.utils.iers import IERSRangeError, earth_orientation_table


def main():
    try:
        table = earth_orientation_table()
        print(table.data_path, table.iers_degraded_accuracy, table.ut1_utc(2470000.5, 0.0).value)
    except IERSRangeError as error:
        print("range", error.message[:44])
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error.filename, error.strerror)
"#;

/// Runs the built `program` in `directory` with only the environment variables `variables`,
/// and gives what it printed.
///
/// # Errors
///
/// When the program cannot be started.
///
/// # Panics
///
/// When the program does not exit with status 0.
fn printed(program: &Path, directory: &Path, variables: &[(&str, &str)]) -> io::Result<String> {
    let mut command = Command::new(program);
    command.current_dir(directory).env_clear();
    for (name, value) in variables {
        command.env(name, value);
    }
    let ran = command.output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// With no settings file the default is the release's table, which raises past its end; the
/// file named by `BARYON_ASTROBARYON_CONFIG`, or found under `XDG_CONFIG_HOME` or `HOME`, sets
/// `iers_degraded_accuracy` and `iers_file`, with comments, quotes and catalog sections around
/// them; a named file that is not there, and an `iers_file` that is not there, raise `OSError`.
#[test]
fn the_settings_file_sets_the_default_table() {
    let directory = package("astrobaryon-settings-found", &[("main.byn", PROGRAM)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let settings = "# AstroBaryon's settings\n\
                    [utils.iers.iers]\n\
                    iers_degraded_accuracy = 'ignore'  # accept the end values\n\
                    \n\
                    [coordinates]\n\
                    openngc =\n\
                    ; a catalog\n\
                    [coordinates.catalogs.bright]\n\
                    path = \"bright.csv\"\n\
                    names = name, other\n\
                    ra = ra\n\
                    dec = dec\n\
                    epoch = 2000.0\n\
                    col_starts = 0, 10\n";
    let home = directory.join("home/.config/baryon");
    let xdg = directory.join("xdg/baryon");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&xdg).unwrap();
    fs::write(home.join("astrobaryon.cfg"), settings).unwrap();
    fs::write(
        xdg.join("astrobaryon.cfg"),
        settings.replace("ignore", "warn"),
    )
    .unwrap();
    fs::write(
        directory.join("named.cfg"),
        "[utils.iers.iers]\niers_file = gone.all\n",
    )
    .unwrap();
    let home_text = directory.join("home").display().to_string();
    let xdg_text = directory.join("xdg").display().to_string();
    let none = directory.join("nobody").display().to_string();
    assert_eq!(
        printed(&program, &directory, &[("HOME", &none)]).unwrap(),
        "range the time MJD 70000.0 is outside the Earth or\n"
    );
    assert_eq!(
        printed(&program, &directory, &[("HOME", &home_text)]).unwrap(),
        "bundled ignore -0.2992836\n"
    );
    assert_eq!(
        printed(
            &program,
            &directory,
            &[("HOME", &home_text), ("XDG_CONFIG_HOME", &xdg_text)]
        )
        .unwrap(),
        "bundled warn -0.2992836\n"
    );
    assert_eq!(
        printed(
            &program,
            &directory,
            &[
                ("HOME", &home_text),
                ("BARYON_ASTROBARYON_CONFIG", "named.cfg")
            ]
        )
        .unwrap(),
        "gone.all No such file or directory\n"
    );
    assert_eq!(
        printed(
            &program,
            &directory,
            &[("BARYON_ASTROBARYON_CONFIG", "missing.cfg")]
        )
        .unwrap(),
        "missing.cfg No such file or directory\n"
    );
}

/// Each kind of line the reader refuses raises `ValueError` naming the file and the line.
#[test]
fn a_settings_file_it_does_not_understand_raises() {
    let directory = package("astrobaryon-settings-refused", &[("main.byn", PROGRAM)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let cases = [
        (
            "[utils.iers.iers]\nauto_download = False\n",
            "bad.cfg, line 2: [utils.iers.iers] has no setting `auto_download`; its settings are \
             iers_file, iers_degraded_accuracy",
        ),
        (
            "[astropy]\n",
            "bad.cfg, line 1: Baryon does not read the section [astropy]; it reads \
             [utils.iers.iers], [coordinates] and one [coordinates.catalogs.<label>] for each \
             catalog",
        ),
        (
            "iers_file = a.all\n",
            "bad.cfg, line 1: `iers_file` comes before any section",
        ),
        (
            "[utils.iers.iers]\niers_file\n",
            "bad.cfg, line 2: expected `key = value`, found `iers_file`",
        ),
        (
            "[utils.iers.iers\n",
            "bad.cfg, line 1: a section is written `[name]`",
        ),
        (
            "[coordinates.catalogs.a]\npath = a.csv\n\n[coordinates.catalogs.a]\n",
            "bad.cfg, line 4: [coordinates.catalogs.a] is written twice, first on line 1",
        ),
        (
            "[coordinates.catalogs.a]\nra = x\nra = y\n",
            "bad.cfg, line 3: `ra` is set twice in [coordinates.catalogs.a], first on line 2",
        ),
        (
            "[coordinates.catalogs.a]\nmagnitude = V\n",
            "bad.cfg, line 2: [coordinates.catalogs.a] has no setting `magnitude`; its settings \
             are path, format, names, prefix, separator, ra, dec, ra_unit, dec_unit, \
             pm_ra_cosdec, pm_dec, parallax, distance, radial_velocity, epoch, epoch_column, hdu, \
             col_names, col_starts, col_ends",
        ),
        (
            "[utils.iers.iers]\niers_degraded_accuracy = silent\n",
            "bad.cfg: iers_degraded_accuracy in [utils.iers.iers] is `silent`; it is one of \
             error, warn and ignore",
        ),
    ];
    for (text, message) in cases {
        fs::write(directory.join("bad.cfg"), text).unwrap();
        assert_eq!(
            printed(
                &program,
                &directory,
                &[("BARYON_ASTROBARYON_CONFIG", "bad.cfg")]
            )
            .unwrap(),
            format!("{message}\n"),
            "{text}"
        );
    }
}

/// Reads UT1 of one time and of many far past the release's table (card 264).
const UT1: &str = r#"from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    past = Time("2020-06-01 12:00:00").ut1
    try:
        print(past.ut1.iso, Time("2050-10-05 00:00:00").ut1.iso)
    except IERSRangeError as error:
        print("one", error.message[:44])
    try:
        print(Time(["2020-06-01 12:00:00", "2050-10-05 00:00:00"]).ut1.iso)
    except IERSRangeError as error:
        print("many", error.message[:44])
"#;

/// `t.ut1` past the end of the release's table raises `IERSRangeError`, for one time and for
/// many, and one line of the settings file has it take the table's last value instead, as
/// `AstroPy`'s setting of that name does. A time already in UT1 needs no table.
#[test]
fn ut1_past_the_table_raises_unless_the_settings_accept_it() {
    let directory = package("astrobaryon-settings-ut1", &[("main.byn", UT1)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let settings = "[utils.iers.iers]\niers_degraded_accuracy = ignore\n";
    fs::write(directory.join("ignore.cfg"), settings).unwrap();
    let none = directory.join("nobody").display().to_string();
    assert_eq!(
        printed(&program, &directory, &[("HOME", &none)]).unwrap(),
        "one the time MJD 70084.0 is outside the Earth or\n\
         many the time MJD 70084.0 is outside the Earth or\n"
    );
    let ignore = [("BARYON_ASTROBARYON_CONFIG", "ignore.cfg")];
    assert_eq!(
        printed(&program, &directory, &ignore).unwrap(),
        "2020-06-01 11:59:59.745 2050-10-04 23:59:59.701\n\
         ['2020-06-01 11:59:59.745' '2050-10-04 23:59:59.701']\n"
    );
}

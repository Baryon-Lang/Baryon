//! `SkyCoord.from_name` (decision 0080, roadmap 4.2.4.3), built and run: a name looked up in the
//! catalogs a program passes, or in those the settings file names, gives the `SkyCoord` `AstroPy`
//! gives when Sesame answers with the same position, in every fixed frame, to the last bit.
//!
//! The positions come from the `OpenNGC` extract in `data/openngc`, whose rows `AstroPy` reads
//! as Baryon does (`tests/build/openngc.rs`); `tests/fixtures/from_name/generate.py` writes what
//! `AstroPy` 8.0.2 makes of them.

use super::sky_coord::close;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// What `AstroPy` gives for each name in each frame, as `name<TAB>frame<TAB>lon<TAB>lat`.
const EXPECTED: &str = include_str!("../fixtures/from_name/expected.txt");

/// The program of [`from_name_gives_astropys_coordinates`]: every name of [`EXPECTED`] in
/// every frame, through one `Catalogs` that reads the extract once.
const PROGRAM: &str = r#"
from astrobaryon.coordinates import Catalogs, NameResolveError, SkyCoord


def angles(c: SkyCoord, frame: str) -> tuple[f64, f64]:
    if frame == "galactic":
        return (c.l.degree, c.b.degree)
    if frame == "barycentricmeanecliptic":
        return (c.lon.degree, c.lat.degree)
    return (c.ra.degree, c.dec.degree)


def main() -> Raises[None, NameResolveError | OSError | ValueError]:
    catalogs = Catalogs()
    catalogs.add_openngc("openngc.tsv")
    names = ["M31", "m 13", "Ring Nebula", "M45", "NGC 7000", "IC 434", "M 1"]
    frames = ["icrs", "galactic", "fk5", "barycentricmeanecliptic"]
    for name in names:
        for frame in frames:
            c = SkyCoord.from_name(name, catalogs, frame=frame)
            lon, lat = angles(c, frame)
            print(f"{name}\t{frame}\t{lon}\t{lat}")
"#;

/// The extract `data/openngc/generate.py` writes.
fn extract() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/openngc/openngc.tsv"
    ))
}

#[test]
fn from_name_gives_astropys_coordinates() -> io::Result<()> {
    let program = PROGRAM.strip_prefix('\n').unwrap_or(PROGRAM);
    let directory = package("from-name", &[("main.byn", program)])?;
    fs::copy(extract(), directory.join("openngc.tsv"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert!(run.status.success(), "{}", stderr(&run));
    same_or_close(&String::from_utf8_lossy(&run.stdout), EXPECTED);
    Ok(())
}

/// Checks `printed` against `expected`: exactly on Linux, where the coordinates are `AstroPy`'s to
/// the bit, and elsewhere each number within the sky tests' bound for another platform's
/// mathematics library (`sky_coord::close`), the words between them exactly.
fn same_or_close(printed: &str, expected: &str) {
    if cfg!(target_os = "linux") {
        assert_eq!(printed, expected);
        return;
    }
    assert_eq!(printed.lines().count(), expected.lines().count());
    for (got, want) in printed.lines().zip(expected.lines()) {
        close(&got.replace('\t', " "), &want.replace('\t', " "));
    }
}

/// The program of [`from_name_reads_the_settings_file`]: two names with no catalogs given,
/// then a miss, or the error that stops the lookup.
const CONFIGURED: &str = r#"
from astrobaryon.coordinates import Catalogs, NameResolveError, SkyCoord


def main():
    for name in ["M 1", "M31", "Xyzzy"]:
        try:
            c = SkyCoord.from_name(name)
            print(name, c.ra.degree, c.dec.degree)
        except NameResolveError as error:
            print(error.message)
        except ValueError as error:
            print(error.message)
        except OSError as error:
            print(error.strerror)
    try:
        catalogs = Catalogs.from_config()
        print(SkyCoord.from_name("M31", catalogs, frame="galactic").l.degree)
    except NameResolveError as error:
        print(error.message)
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error.strerror)
"#;

/// With no settings file there are no catalogs and every name is a miss; the file's catalog
/// sections are searched in order and its `openngc` last; a catalog section with no `path` is
/// a `ValueError` naming the file and the line.
#[test]
fn from_name_reads_the_settings_file() -> io::Result<()> {
    let program = CONFIGURED.strip_prefix('\n').unwrap_or(CONFIGURED);
    let directory = package("from-name-configured", &[("main.byn", program)])?;
    fs::copy(extract(), directory.join("openngc.tsv"))?;
    fs::write(directory.join("mine.csv"), "name,ra,dec\nM 1,1.0,2.0\n")?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = |variables: &[(&str, String)]| -> io::Result<String> {
        let mut command = Command::new(&executable);
        command.current_dir(&directory).env_clear();
        for (name, value) in variables {
            command.env(name, value);
        }
        let ran = command.output()?;
        assert!(ran.status.success(), "{}", stderr(&ran));
        Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
    };
    let none = "Unable to find coordinates for name 'M 1' in no catalogs\n\
                Unable to find coordinates for name 'M31' in no catalogs\n\
                Unable to find coordinates for name 'Xyzzy' in no catalogs\n\
                Unable to find coordinates for name 'M31' in no catalogs\n";
    assert_eq!(run(&[])?, none);
    let folder = directory.display();
    let settings = directory.join("astrobaryon.cfg");
    fs::write(
        &settings,
        format!(
            "[coordinates]\nopenngc = {folder}/openngc.tsv\n\n\
             [coordinates.catalogs.mine]\npath = {folder}/mine.csv\nnames = name\n\
             ra = ra\ndec = dec\n"
        ),
    )?;
    let variable = || [("BARYON_ASTROBARYON_CONFIG", settings.display().to_string())];
    let found = format!(
        "M 1 1.0 2.0\n\
         M31 10.684791666666664 41.26905555555555\n\
         Unable to find coordinates for name 'Xyzzy' in {folder}/mine.csv, {folder}/openngc.tsv\n\
         121.17440830574387\n"
    );
    same_or_close(&run(&variable())?, &found);
    fs::write(&settings, "[coordinates.catalogs.mine]\nnames = name\n")?;
    let path = settings.display();
    let unread = format!("{path}, line 1: [coordinates.catalogs.mine] sets no `path`\n");
    assert_eq!(run(&variable())?, unread.repeat(4));
    Ok(())
}

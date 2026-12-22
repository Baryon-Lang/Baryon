//! `AstroBaryon`'s frames and bodies with a JPL ephemeris file (roadmap 4.2.4.7), built and
//! run: positions at random times in 2025, with and without a distance, from ICRS into `GCRS`,
//! `CIRS`, `ITRS` and `AltAz` and back, positions at a time each into `AltAz`, and the Sun and
//! the Moon from `get_body` with the settings file's ephemeris, a named file and the built-in
//! one, and from `get_sun`, carried into `AltAz` and ICRS; then stars and those bodies through
//! the frames centred on the Sun or the Earth, FK4 and Galactocentric. The settings file's
//! `solar_system_ephemeris` names the small kernel in `tests/fixtures/jpl_ephemeris/`, and each
//! line is the same, digit for digit, as `AstroPy` 8.0.3 prints it with
//! `solar_system_ephemeris.set` naming the same file. The last line is the error for a time the
//! file does not cover.
//!
//! The program and its expected output are written by `tests/fixtures/sky_ephemeris/generate.py`.
//! Off Linux each number is checked as `sky_coord.rs` checks its own (the chief designer,
//! 2026-12-13).

use super::sky_coord::close;
use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The small kernel the settings file names.
const KERNEL: &[u8] = include_bytes!("../fixtures/jpl_ephemeris/earth_sun_2025.bsp");

/// Writes a settings file in `directory` whose `solar_system_ephemeris` is `path`; its path.
fn settings(directory: &Path, path: &Path) -> io::Result<String> {
    let file = directory.join("astrobaryon.cfg");
    fs::write(
        &file,
        format!(
            "[coordinates]\nsolar_system_ephemeris = {}\n",
            path.display()
        ),
    )?;
    Ok(file.display().to_string())
}

#[test]
fn frames_with_a_jpl_ephemeris_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_ephemeris/main.byn");
    let directory = package("sky-ephemeris", &[("main.byn", program)])?;
    let kernel = directory.join("earth_sun_2025.bsp");
    fs::write(&kernel, KERNEL)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let configured = settings(&directory, &kernel)?;
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .env("BARYON_ASTROBARYON_CONFIG", &configured)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_ephemeris/expected.txt");
    if cfg!(target_os = "linux") {
        assert_eq!(printed, expected);
    } else {
        assert_eq!(printed.lines().count(), expected.lines().count());
        for (got, want) in printed.lines().zip(expected.lines()) {
            close(got, want);
        }
    }
    // A file that is not there is the first frame's `ValueError`, with Python's message.
    let missing = directory.join("de440.bsp");
    let configured = settings(&directory, &missing)?;
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .env("BARYON_ASTROBARYON_CONFIG", &configured)
        .output()?;
    assert!(!ran.status.success());
    let message = format!(
        "[Errno 2] No such file or directory: '{}'",
        missing.display()
    );
    assert!(stderr(&ran).contains(&message), "{}", stderr(&ran));
    Ok(())
}

/// At a time the file does not cover, a coordinate made in HCRS raises `ValueError` with
/// `jplephem`'s message, and a transform into HCRS, which raises nothing, stops the program.
#[test]
fn a_time_outside_the_file_stops_a_transform() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u
from astrobaryon.coordinates import HCRS, SkyCoord
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    late = Time(\"2027-06-01\")
    here = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, distance=3.0 * u.pc)
    try:
        SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, frame=\"hcrs\", obstime=late)
    except ValueError as error:
        print(error.message)
    print(here.transform_to(HCRS(obstime=late)).ra.degree)
";
    let directory = package("sky-ephemeris-outside", &[("main.byn", program)])?;
    let kernel = directory.join("earth_sun_2025.bsp");
    fs::write(&kernel, KERNEL)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .env("BARYON_ASTROBARYON_CONFIG", settings(&directory, &kernel)?)
        .output()?;
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "segment only covers dates 2025-01-01 through 2026-01-04\n"
    );
    let report = panic_report(&ran);
    assert!(
        report.starts_with(
            "panic: assertion failed: made is not None, \"the configured \
             solar_system_ephemeris has no Sun at this obstime\""
        ),
        "{report}"
    );
    Ok(())
}

/// `docs/examples/moon_from_jpl.byn` with the small kernel as its `ephemeris.bsp` prints what
/// the same program prints in `AstroPy` 8.0.3, shown on the reference page.
#[test]
fn moon_from_jpl_example_matches_astropy() -> io::Result<()> {
    let program = include_str!("../../../../docs/examples/moon_from_jpl.byn");
    let directory = package("example-moon-from-jpl", &[("main.byn", program)])?;
    fs::write(directory.join("ephemeris.bsp"), KERNEL)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = "JPL file 274.46570413906835 -2.3962448776006435 362202.8984618599 km\n\
        built-in 274.46570400989157 -2.3962450063390137 362202.8965529722 km\n\
        apart, arcseconds: 0.0006562501375419682\n";
    if cfg!(target_os = "linux") {
        assert_eq!(printed, expected);
    } else {
        assert_eq!(printed.lines().count(), expected.lines().count());
        for (got, want) in printed.lines().zip(expected.lines()) {
            close(got, want);
        }
    }
    Ok(())
}

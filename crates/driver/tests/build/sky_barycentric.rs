//! `get_body_barycentric` and `get_body_barycentric_posvel` (roadmap 4.2.4.10), built and run
//! beside `AstroPy` 8.0.3: the eleven bodies of ERFA's series at 12 times each from 1980 to 2048
//! and four bodies of the small kernel in `tests/fixtures/jpl_ephemeris/` at 12 times each,
//! every digit the same on Linux and, elsewhere, within 1e-13 of itself or of 1, the bound
//! `sky_coord.rs` gives distances. The program and its expected output are written by
//! `tests/fixtures/sky_barycentric/generate.py`.

use super::sky_light_time::close_times;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// The small kernel, which holds the Sun, the Earth and the Moon in 2025.
const KERNEL: &[u8] = include_bytes!("../fixtures/jpl_ephemeris/earth_sun_2025.bsp");

/// Builds and runs `program` as the package `name` beside the kernel; what it prints.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    fs::write(directory.join("earth_sun_2025.bsp"), KERNEL)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Positions and velocities from both sources, in au and au a day.
#[test]
fn barycentric_positions_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_barycentric/main.byn");
    let expected = include_str!("../fixtures/sky_barycentric/expected.txt");
    let got = printed("sky-barycentric", program)?;
    if cfg!(target_os = "linux") {
        assert_eq!(got, expected);
    } else {
        assert_eq!(got.lines().count(), expected.lines().count());
        for (got, want) in got.lines().zip(expected.lines()) {
            close_times(got, want);
        }
    }
    Ok(())
}

/// The reference page's example prints what the page says, and a body, a time and a file that
/// are not there raise `ValueError`.
#[test]
fn barycentric_example_and_errors() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u
from astrobaryon.coordinates import get_body_barycentric, get_body_barycentric_posvel
from astrobaryon.time import Time


def refused(body: str, when: Time[f64], source: str) -> None:
    try:
        print(get_body_barycentric(body, when, source))
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, ValueError]:
    when = Time(\"2025-03-01 03:00:00\")
    p = get_body_barycentric(\"jupiter\", when)
    print(p)
    print(p[0].to(u.km))
    place, velocity = get_body_barycentric_posvel(\"earth\", when)
    print(velocity.to(u.km / u.s))
    refused(\"vulcan\", when, \"builtin\")
    refused(\"pluto\", when, \"builtin\")
    refused(\"mars\", when, \"earth_sun_2025.bsp\")
    refused(\"vulcan\", when, \"earth_sun_2025.bsp\")
    refused(\"sun\", Time(\"2027-06-01\"), \"earth_sun_2025.bsp\")
    refused(\"sun\", when, \"de440.bsp\")
";
    let expected = "\
[0.60512795 4.65656005 1.98127627] AU
90525852.65668224 km
[-10.45207083 -25.8702602  -11.21587446] km / s
vulcan is not a body the built-in ephemeris has: sun, moon, earth, mercury, venus, \
earth-moon-barycenter, mars, jupiter, saturn, uranus or neptune
pluto is not a body the built-in ephemeris has: sun, moon, earth, mercury, venus, \
earth-moon-barycenter, mars, jupiter, saturn, uranus or neptune
(0, 4)
vulcan's position cannot be calculated with a JPL ephemeris.
segment only covers dates 2025-01-01 through 2026-01-04
[Errno 2] No such file or directory: 'de440.bsp'
";
    assert_eq!(printed("sky-barycentric-example", program)?, expected);
    Ok(())
}

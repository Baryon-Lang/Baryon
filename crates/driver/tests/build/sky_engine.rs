//! The engine of `AstroBaryon`'s sky coordinates (roadmap 4.2.4.2), built and run against the
//! values `AstroPy` 8.0.2 recorded in `tests/fixtures/astropy/`: every transform of the fixed set
//! of frames, to the last bit on Linux.
//!
//! The engine is files of the standard library, `<std>/astrobaryon_frames*.byn`, which no
//! program can import until the public `SkyCoord` and frame classes wrap them. So each test puts
//! those files, with the time engine's arithmetic, into its package, where the program imports
//! them as its own modules, as the time engine's tests do, and copies the recorded values beside
//! the program. Each program prints `done`, or every value that differs.
//!
//! The values agree to the bit on Linux, where `AstroPy` recorded them. Elsewhere they agree to
//! within [`ANGLE_ELSEWHERE`] or [`ELSEWHERE`]: the engine's sines, cosines and arctangents come
//! from the platform's math library, as `NumPy`'s do, and macOS rounds some of them differently
//! in the last bit, so `AstroPy` itself gives other last bits there. `quad_weight.rs` checks
//! `SciPy`'s values the same way. Math that rounds alike everywhere is a separate question, not
//! this engine's.

use super::erfa::INTERNAL;
use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// The engine's files, the ephemeris and settings files it reads, and the time engine files
/// the programs use, each the name a program imports it by and the text the library holds.
const ENGINE: [(&str, &str); 10] = [
    (
        "astrobaryon_config.byn",
        include_str!("../../library/astrobaryon_config.byn"),
    ),
    (
        "astrobaryon_ephemeris.byn",
        include_str!("../../library/astrobaryon_ephemeris.byn"),
    ),
    (
        "astrobaryon_ephemeris_earth.byn",
        include_str!("../../library/astrobaryon_ephemeris_earth.byn"),
    ),
    (
        "astrobaryon_frames.byn",
        include_str!("../../library/astrobaryon_frames.byn"),
    ),
    (
        "astrobaryon_frames_bodies.byn",
        include_str!("../../library/astrobaryon_frames_bodies.byn"),
    ),
    (
        "astrobaryon_frames_dated.byn",
        include_str!("../../library/astrobaryon_frames_dated.byn"),
    ),
    (
        "astrobaryon_frames_many.byn",
        include_str!("../../library/astrobaryon_frames_many.byn"),
    ),
    (
        "astrobaryon_time_arithmetic.byn",
        include_str!("../../library/astrobaryon_time_arithmetic.byn"),
    ),
    (
        "astrobaryon_time_deltas.byn",
        include_str!("../../library/astrobaryon_time_deltas.byn"),
    ),
    (
        "astrobaryon_time_scales.byn",
        include_str!("../../library/astrobaryon_time_scales.byn"),
    ),
];

/// Builds `program` as the package `name` with the engine's files, copies the recorded files
/// `recorded` from `tests/fixtures/astropy` beside it, runs it there and checks it printed only
/// `done` on Linux, and only values within [`ANGLE_ELSEWHERE`] or [`ELSEWHERE`] of the recorded
/// ones elsewhere.
///
/// # Errors
///
/// When writing the package, copying a file, or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build or does not exit with status 0; on Linux when it prints
/// anything but `done`; elsewhere when a value it reports differs by more than its bound.
fn passes(name: &str, program: &str, recorded: &[&str]) -> io::Result<()> {
    let mut files = vec![("main.byn", program)];
    files.extend_from_slice(&ENGINE);
    files.extend_from_slice(&INTERNAL);
    let directory = package(name, &files)?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astropy");
    for file in recorded {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    if cfg!(target_os = "linux") {
        assert_eq!(printed, "done\n");
    } else {
        within_rounding(&printed);
    }
    Ok(())
}

/// How far a value may stray off Linux, relative to the value or 1, whichever is larger: about
/// 450 units in the last place, 36 nanoarcseconds of an angle of 360 degrees. That is far below
/// anything a measurement resolves, and ten times the largest difference macOS has shown, 1.1e-14
/// (the chief designer, 2026-12-13).
const ELSEWHERE: f64 = 1e-13;

/// How far an angle, in degrees, may stray off Linux: one microarcsecond, absolute (the chief
/// designer, 2026-12-13, card 169). The Moon's topocentric altitude magnifies a last-bit
/// difference in the platform's sines to 2.3e-13 relative, about 10 nanoarcseconds, so a relative
/// bound kept growing; a physical one does not, and stays far below anything a measurement
/// resolves.
const ANGLE_ELSEWHERE: f64 = 1.0 / 3_600_000_000.0;

/// Whether the value a report line names is an angle in degrees, which every program reports but
/// distances (`distance`), positions in metres (`x`, `y`, `z`), airmasses (`secz`) and a unit
/// vector's parts (`axis`).
fn is_angle(line: &str) -> bool {
    let label = line.split_once(':').map_or(line, |(label, _)| label);
    let last = label.rsplit(' ').next().unwrap_or(label);
    !matches!(last, "distance" | "x" | "y" | "z" | "secz") && !label.contains(" axis ")
}

/// Checks a program's report off Linux: every line but the last names a value as `label: got,
/// want expected`, with one or more numbers on each side, and each number is within
/// [`ANGLE_ELSEWHERE`] of the one recorded when it is an angle, and within [`ELSEWHERE`] when
/// not; the last line is `done` or the program's count of rows.
///
/// # Panics
///
/// When a line has another form or a value is further off.
fn within_rounding(printed: &str) {
    let lines: Vec<&str> = printed.lines().collect();
    let Some((last, values)) = lines.split_last() else {
        unreachable!("the program printed nothing")
    };
    assert!(*last == "done" || last.contains(" rows, "), "{printed}");
    for line in values {
        let Some((got, want)) = reported(line) else {
            unreachable!("not a reported value: {line}")
        };
        assert_eq!(got.len(), want.len(), "{line}");
        let angle = is_angle(line);
        for (got, want) in got.iter().zip(&want) {
            let bound = if angle {
                ANGLE_ELSEWHERE
            } else {
                ELSEWHERE * want.abs().max(1.0)
            };
            assert!((got - want).abs() <= bound, "{line}");
        }
    }
}

/// The numbers a line `label: got, want expected` reports, both sides, or `None` for a line of
/// another form.
fn reported(line: &str) -> Option<(Vec<f64>, Vec<f64>)> {
    let (_, values) = line.rsplit_once(": ")?;
    let (got, want) = values.split_once(", want ")?;
    let numbers = |text: &str| -> Option<Vec<f64>> {
        text.split(' ').map(|value| value.parse().ok()).collect()
    };
    Some((numbers(got)?, numbers(want)?))
}

/// ICRS to FK5 at J2000 and J2025.5, to Galactic through FK5, and to the barycentric mean
/// ecliptic, at 204 places: the poles, zero, and 200 random ones.
#[test]
fn fixed_frames_match_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/fixed_frames.byn");
    passes("sky-engine-fixed-frames", program, &["frames_fixed.txt"]).unwrap();
}

/// ICRS to GCRS and CIRS at the Earth's centre and to the true ecliptic of date, at 48 times
/// from 1990, with the release's Earth orientation table.
#[test]
fn dated_frames_match_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/dated_frames.byn");
    passes("sky-engine-dated-frames", program, &["frames_dated.txt"]).unwrap();
}

/// Four places, built from longitude, latitude and height, and ICRS to `AltAz` there at 48
/// times, with and without refraction, and the airmass.
#[test]
fn altaz_matches_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/altaz.byn");
    passes("sky-engine-altaz", program, &["frames_altaz.txt"]).unwrap();
}

/// ICRS to ITRS through CIRS at 20 times.
#[test]
fn itrs_matches_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/itrs.byn");
    passes("sky-engine-itrs", program, &["frames_itrs.txt"]).unwrap();
}

/// Separations and position angles between 156 pairs of places, three of them 1e-9, 1e-6 and
/// 1e-3 degrees apart.
#[test]
fn separations_match_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/separations.byn");
    passes("sky-engine-separations", program, &["separations.txt"]).unwrap();
}

/// The Sun and the Moon from the built-in ephemeris, seen from Mauna Kea at 48 times: GCRS
/// place and distance, and `AltAz`.
#[test]
fn sun_and_moon_match_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/sun_moon.byn");
    passes("sky-engine-sun-moon", program, &["sun_moon.txt"]).unwrap();
}

/// 60 stars with proper motion, parallax and radial velocity, moved 50 years back and 16 and
/// 25.5 years forward from J2000.0.
#[test]
fn space_motion_matches_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/space_motion.byn");
    passes("sky-engine-space-motion", program, &["space_motion.txt"]).unwrap();
}

/// FK5 at J2000 and J2025.5, Galactic through FK5, and the barycentric mean ecliptic back to
/// ICRS, and Galactic to FK5 J2025.5, at 104 places.
#[test]
fn fixed_frames_back_match_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/fixed_frames_back.byn");
    passes("sky-engine-fixed-back", program, &["frames_fixed_back.txt"]).unwrap();
}

/// GCRS, CIRS, the true ecliptic of date and `AltAz` with and without refraction back to
/// ICRS, at 38 times from 1990.
#[test]
fn dated_frames_back_match_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/dated_frames_back.byn");
    passes("sky-engine-dated-back", program, &["frames_dated_back.txt"]).unwrap();
}

/// A catalog of 100 stars through the array forms: Galactic with and without proper motion,
/// proper motion without a radial velocity with and without a distance, and longitudes just
/// outside 0 to 360, each also checked against the scalar functions.
#[test]
fn catalog_paths_match_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/catalog_frames.byn");
    passes("sky-engine-catalog", program, &["frames_catalog.txt"]).unwrap();
}

/// `AltAz` at 48 times whose `Time` carries the observatory's location, through the one-epoch
/// array form.
#[test]
fn located_altaz_matches_astropy_to_the_bit() {
    let program = include_str!("../fixtures/sky_engine/altaz_located.byn");
    passes(
        "sky-engine-altaz-located",
        program,
        &["frames_altaz_located.txt"],
    )
    .unwrap();
}

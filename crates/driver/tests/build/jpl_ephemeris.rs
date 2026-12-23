//! `AstroBaryon`'s reader of JPL ephemeris files (roadmap 4.2.4.7), built and run against the
//! values `jplephem` 2.24 and `AstroPy` 8.0.3 recorded in `tests/fixtures/jpl_ephemeris/` for the
//! small kernel there, `earth_sun_2025.bsp`: every segment, every body and the Earth's values
//! for ERFA's astrometry routines, to the last bit.
//!
//! The reader is two files of the standard library, `<std>/astrobaryon_ephemeris*.byn`, which no
//! program can import until the public `solar_system_ephemeris` wraps them. So each test puts
//! them into its package, where the program imports them as its own modules, as the sky
//! engine's tests do, and copies the kernel and the recorded values beside the program. Each
//! program prints `done`, or every value that differs, except the errors test, whose whole
//! output is checked.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The reader's files, each the name a program imports it by and the text the library holds.
const READER: [(&str, &str); 2] = [
    (
        "astrobaryon_ephemeris.byn",
        include_str!("../../library/astrobaryon_ephemeris.byn"),
    ),
    (
        "astrobaryon_ephemeris_many.byn",
        include_str!("../../library/astrobaryon_ephemeris_many.byn"),
    ),
];

/// The directory of the kernel, the recorded values and the programs.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/jpl_ephemeris")
}

/// Builds `program` as the package `name` with the reader's files, copies the kernel and the
/// recorded files `recorded` beside it, runs it there and gives what it printed.
///
/// # Errors
///
/// When writing the package, copying a file, or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build or does not exit with status 0.
fn run(
    name: &str,
    program: &str,
    recorded: &[&str],
    extra: &[(&str, Vec<u8>)],
) -> io::Result<String> {
    let mut files = vec![("main.byn", program)];
    files.extend_from_slice(&READER);
    let directory = package(name, &files)?;
    for file in recorded.iter().chain(&["earth_sun_2025.bsp"]) {
        fs::copy(fixtures().join(file), directory.join(file))?;
    }
    for (file, bytes) in extra {
        fs::write(directory.join(file), bytes)?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Every segment of the kernel at 175 times split four ways, at the span's ends and interval
/// edges, one day past the end, which `jplephem` extrapolates, and `OutOfRangeError`'s message
/// outside.
#[test]
fn segments_match_jplephem_to_the_bit() {
    let program = include_str!("../fixtures/jpl_ephemeris/segments.byn");
    let printed = run("jpl-ephemeris-segments", program, &["segments.txt"], &[]).unwrap();
    assert_eq!(printed, "done\n");
}

/// The Sun, the Earth, the Moon and the Earth-Moon barycentre at 62 times, one at a time and as
/// arrays, as `AstroPy`'s `get_body_barycentric_posvel` gives them set to the same file.
#[test]
fn bodies_match_astropy_to_the_bit() {
    let program = include_str!("../fixtures/jpl_ephemeris/bodies.byn");
    let printed = run("jpl-ephemeris-bodies", program, &["bodies.txt"], &[]).unwrap();
    assert_eq!(printed, "done\n");
}

/// The Earth's barycentric and heliocentric values in au at 62 times, one at a time and as
/// arrays, as `AstroPy`'s `prepare_earth_position_vel` passes them to ERFA.
#[test]
fn earth_values_for_erfa_match_astropy_to_the_bit() {
    let program = include_str!("../fixtures/jpl_ephemeris/earth_pv.byn");
    let printed = run("jpl-ephemeris-earth-pv", program, &["earth_pv.txt"], &[]).unwrap();
    assert_eq!(printed, "done\n");
}

/// The kernel with `bytes` written over it from byte `at`.
fn patched(kernel: &[u8], at: usize, bytes: &[u8]) -> Vec<u8> {
    let mut copy = kernel.to_vec();
    copy[at..at + bytes.len()].copy_from_slice(bytes);
    copy
}

/// Files made from `kernel` that are not SPK files, are damaged, are big-endian or hold a
/// segment type the reader cannot evaluate, each with the name `errors.byn` reads it by.
fn broken_files(kernel: &[u8]) -> Vec<(&'static str, Vec<u8>)> {
    // The first summary: two floats, then target, center, frame, type, start and end address.
    let summary = 1024 + 24;
    let end = kernel[summary + 36..summary + 40]
        .iter()
        .rev()
        .fold(0, |value, &byte| value << 8 | usize::from(byte));
    let rsize = (end - 2) * 8;
    vec![
        ("short.bsp", kernel[..100].to_vec()),
        (
            "text.bsp",
            b"Hello world, this is not an ephemeris.\n".repeat(30),
        ),
        ("damaged.bsp", patched(kernel, 699 + 9, b"\r")),
        ("big.bsp", patched(kernel, 88, b"BIG-IEEE")),
        ("format.bsp", patched(kernel, 88, b"VAX-GFLT")),
        (
            "trailer.bsp",
            patched(kernel, rsize, &40.0_f64.to_le_bytes()),
        ),
        (
            "type3.bsp",
            patched(kernel, summary + 40 + 28, &3_u32.to_le_bytes()),
        ),
        // Floats no whole number or time can be, which once stopped the program (1.9.1428).
        (
            "count.bsp",
            patched(kernel, 1024 + 16, &f64::INFINITY.to_le_bytes()),
        ),
        ("next.bsp", patched(kernel, 1024, &1e30_f64.to_le_bytes())),
        (
            "span.bsp",
            patched(kernel, summary, &f64::NAN.to_le_bytes()),
        ),
        ("size.bsp", patched(kernel, rsize, &f64::NAN.to_le_bytes())),
        (
            "records.bsp",
            patched(kernel, rsize + 8, &1e30_f64.to_le_bytes()),
        ),
        (
            "interval.bsp",
            patched(kernel, rsize - 8, &f64::INFINITY.to_le_bytes()),
        ),
    ]
}

/// The files of `broken_files`, bodies the kernel does not hold and times that fall in no
/// interval: each error's whole message.
#[test]
fn broken_files_and_missing_bodies_raise_errors() {
    let kernel = fs::read(fixtures().join("earth_sun_2025.bsp")).unwrap();
    let extra = broken_files(&kernel);
    let program = include_str!("../fixtures/jpl_ephemeris/errors.byn");
    let printed = run("jpl-ephemeris-errors", program, &[], &extra).unwrap();
    let mut outside = String::new();
    for time in ["nan", "inf", "-inf", "1e+300"] {
        for asked in [time.to_owned(), format!("2460800.5 + {time}")] {
            outside += &asked;
            outside += ": OutOfRangeError: segment only covers dates 2025-01-01 through \
                        2026-01-04\n";
        }
    }
    let expected = "missing.bsp: OSError: No such file or directory\n\
         short.bsp: OSError: the file holds 100 elements of 1 bytes after the offset, fewer \
         than the 1024 asked for\n\
         text.bsp: ValueError: file starts with 'HELLO WO', not \"NAIF/DAF\" or \"DAF/\"\n\
         damaged.bsp: ValueError: this SPK file has been damaged\n\
         big.bsp: ValueError: big.bsp is a big-endian SPK file, which AstroBaryon cannot read \
         yet\n\
         format.bsp: ValueError: unknown format 'VAX-GFLT'\n\
         trailer.bsp: ValueError: trailer.bsp: segment BARYON TEST 0-3 has a broken trailer\n\
         type3.bsp: read\n\
         count.bsp: ValueError: count.bsp: summary record 2 has a broken count of segments\n\
         next.bsp: ValueError: next.bsp: summary record 2 points to no record\n\
         span.bsp: ValueError: span.bsp: segment BARYON TEST 0-3 has a broken span of time\n\
         size.bsp: ValueError: size.bsp: segment BARYON TEST 0-3 has a broken trailer\n\
         records.bsp: ValueError: records.bsp: segment BARYON TEST 0-3 has a broken trailer\n\
         interval.bsp: ValueError: interval.bsp: segment BARYON TEST 0-3 has a broken trailer\n\
         type3.bsp sun: ValueError: AstroBaryon has not yet learned how to compute positions \
         and velocities from an ephemeris segment with data type 3\n\
         type3.bsp earth: posvel\n\
         earth_sun_2025.bsp mars: KeyError: (0, 4)\n\
         earth_sun_2025.bsp vulcan: KeyError: Vulcan's position cannot be calculated with a JPL \
         ephemeris.\n";
    assert_eq!(printed, format!("{expected}{outside}"));
}

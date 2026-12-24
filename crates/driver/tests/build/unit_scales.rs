//! `AstroPy`'s unit equivalencies set by a scale or a constant (roadmap 4.2.18.4):
//! `u.beam_angular_area`, `u.pixel_scale`, `u.plate_scale`, `u.zero_point_flux`,
//! `u.thermodynamic_temperature`, `u.magnetic_flux_field`, `u.doppler_redshift`, `u.logarithmic`
//! and `u.molar_mass_amu`. And quantities converted beside a call.
//!
//! The program and the output it must print are written by
//! `tests/fixtures/unit_scales/generate.py` from `AstroPy` 8.0.3, and every digit is compared where
//! the C library's maths functions are glibc's, as `AstroPy`'s were.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// How far a number may stray from `AstroPy`'s, as a part of it, on a platform whose `expm1` is
/// not glibc's: the bound the chief designer approved for the platform's last-bit differences in
/// its maths functions (2026-12-13).
const PLATFORM_BOUND: f64 = 1e-14;

/// Whether the word `got` is `want`, or both are numbers no further apart than
/// [`PLATFORM_BOUND`].
fn agrees(got: &str, want: &str) -> bool {
    got == want
        || match (got.parse::<f64>(), want.parse::<f64>()) {
            (Ok(one), Ok(other)) => (one - other).abs() <= PLATFORM_BOUND * other.abs(),
            _ => false,
        }
}

/// Values and arrays converted each way through each equivalency, in the units of its pairs and in
/// others, print what `AstroPy` prints, and units no pair joins raise its message.
#[test]
fn scales_and_constants_convert_as_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_scales/main.byn");
    let expected = include_str!("../fixtures/unit_scales/expected.txt");
    if cfg!(target_os = "linux") {
        return prints("unit-scales", program, expected);
    }
    let directory = package("unit-scales", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed.lines().count(), expected.lines().count());
    for (got, want) in printed.lines().zip(expected.lines()) {
        assert_eq!(got.split(' ').count(), want.split(' ').count(), "{want}");
        for (one, other) in got.split(' ').zip(want.split(' ')) {
            assert!(agrees(one, other), "{got}\nAstroPy: {want}");
        }
    }
    Ok(())
}

/// The example of the reference page, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_scales_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-units.md");
    let section = page
        .split("### Scales of a telescope")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("unit-scales-page", program, shown)
}

/// Sums whose right operand is in another unit, each beside a call, so that the operand is computed
/// before the array expression that reads it. Every factor is applied once (issue #2800).
const BESIDE_A_CALL: &str = "\
from astrobaryon import units as u


def heights() -> Quantity[Array[f64, 1], u.m]:
    return Array([1.0, 2.0]) * u.m


def second() -> Quantity[u.s]:
    return 1.0 * u.s


def main():
    one = 3.0 * u.km
    many = Array([3.0, 3.0]) * u.km
    print((heights() + 3.0 * u.km) / second())
    print((heights() - one * 2.0) / second())
    print((heights() + many * 1.0) / second())
    print((heights() + -many) / second())
    print((heights() + many) / second())
    print((one + heights()) / second())
    print(heights() < many * 1.0, second())
    print((heights() * (many * 2.0)) / second())
";

#[test]
fn an_operand_computed_before_a_call_is_converted_once() {
    let expected = "\
[3001. 3002.] m / s
[-5999. -5998.] m / s
[3001. 3002.] m / s
[-2999. -2998.] m / s
[3001. 3002.] m / s
[3.001 3.002] km / s
[ True  True] 1.0 s
[ 6. 12.] km m / s
";
    prints("unit_beside_a_call", BESIDE_A_CALL, expected).unwrap();
}

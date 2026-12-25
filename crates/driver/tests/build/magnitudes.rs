//! Magnitudes, dex and decibels with their reference, `20.0 * u.ABmag` (decision 0119, roadmap
//! 4.2.3.5), against `AstroPy` 8.0.3.
//!
//! `tests/fixtures/magnitudes/generate.py` writes the program and the output it must print from
//! `AstroPy`, with the correctly rounded functions Baryon has in place of the C library's, so
//! every digit is compared on every platform.

use super::examples::prints;
use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::io;

/// Each of the fixture's 140 lines, an expression valid in both languages, prints what `AstroPy`
/// prints: made, converted, added, scaled, compared, reduced and written as text.
#[test]
fn magnitudes_print_what_astropy_prints() -> io::Result<()> {
    prints(
        "magnitudes",
        include_str!("../fixtures/magnitudes/main.byn"),
        include_str!("../fixtures/magnitudes/expected.txt"),
    )
}

/// AB magnitudes become ST ones and back, and fluxes per frequency magnitudes per wavelength,
/// through `u.spectral_density`; and maggies through a zero point, with `AstroPy`'s numbers.
#[test]
fn magnitudes_convert_through_equivalencies() -> io::Result<()> {
    prints(
        "magnitudes-through",
        include_str!("../fixtures/magnitudes/through.byn"),
        include_str!("../fixtures/magnitudes/through.txt"),
    )
}

/// `AstroPy`'s own table of magnitudes and gravities, and a table of the CDS with `[cm/s2]`, are
/// read, written and read again with what they count from; a format that cannot say it, and a
/// field that counts from something else, are errors.
#[test]
fn magnitudes_keep_their_reference_in_files() -> io::Result<()> {
    let (output, _) = run(
        "magnitudes-tables",
        include_str!("../fixtures/magnitudes/tables.byn"),
        &["magnitudes/qtable.ecsv", "magnitudes/gravity.mrt"],
        &[],
    )?;
    assert_eq!(output, include_str!("../fixtures/magnitudes/tables.txt"));
    Ok(())
}

/// What would need a unit no value has, a factor the compiler does not know, or a conversion
/// between a flux and its logarithm that nobody wrote is reported once, with what to write.
#[test]
fn what_magnitudes_cannot_do_is_reported() -> io::Result<()> {
    let program = include_str!("../fixtures/magnitudes/refused.byn");
    let directory = package("magnitudes-refused", &[("main.byn", program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output).trim_end(),
        include_str!("../fixtures/magnitudes/refused.expected").trim_end()
    );
    Ok(())
}

/// A magnitude is a parameter's, a constant's and a field's unit, and converts on its own to
/// another reference of its kind, by an addition. `u.Magnitude[u.ABmag]` names the same type.
#[test]
fn magnitudes_are_types_and_constants() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u

ZERO: Final = 25.0 * u.ABmag
HALF: Final = 0.5 * ZERO


class Star(Struct):
    name: str
    brightness: Quantity[u.ABmag]


def flux(magnitude: Quantity[u.ABmag]) -> Quantity[u.uJy]:
    return magnitude.to(u.uJy)


def zero_point(seen: Quantity[u.mag(u.ct / u.s)], known: u.Magnitude[u.ABmag]) -> Quantity[u.mag(u.AB * u.s / u.ct)]:
    return known - seen


def main():
    print(ZERO, HALF)
    star = Star(\"Vega\", 11.1 * u.mag(u.Jy))
    print(star.name, round(star.brightness, 6))
    print(round(flux(star.brightness), 3))
    print(zero_point(-2.5 * u.mag(u.ct / u.s), 20.0 * u.ABmag))
    total = 0.0 * u.ABmag
    total += 1500.0 * u.mmag
    print(total)
    print(1.0 * u.dex + 20.0 * u.ABmag, 1.0 * u.dex - 20.0 * u.ABmag, 1.0 * u.mag - 2.0 * u.dB(u.W))
    many = Array([20.0, 21.0]) * u.ABmag
    many[0] = 11.1 * u.mag(u.Jy)
    many += 0.5 * u.mag
    for one in many:
        print(round(one, 6))
    try:
        print(star.brightness.to(u.STmag, equivalencies=u.spectral()))
    except u.UnitConversionError as error:
        print(error)
    try:
        print(u.ABmag.to_string(\"fits\"))
    except ValueError as error:
        print(error)
";
    let expected = "\
25.0 mag(AB) 12.5 mag(AB(1/2))
Vega 20.0 mag(AB)
36.308 uJy
22.5 mag(AB s / ct)
1.5 mag(AB)
17.5 mag(AB) -22.5 mag(1 / AB) -6.0 dB(1 / W)
20.5 mag(AB)
21.5 mag(AB)
'AB' (spectral flux density) and 'ST' (power density/spectral flux density wav) are not convertible
FITS cannot write the unit 'mag(AB)', a logarithm with its reference
";
    prints("magnitudes-typed", program, expected)
}

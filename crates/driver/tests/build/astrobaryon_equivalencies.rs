//! `AstroPy`'s unit equivalencies (roadmap 4.2.3.4), built and run against the conversions
//! `AstroPy` 8.0.3 gives through each of them.
//!
//! The equivalencies are three files of the standard library, which no program can import
//! until the public `astrobaryon.units` names them, so the test puts those same files into its
//! package, where the program imports them as its own modules, as the cosmology core's tests
//! do. `tests/fixtures/astrobaryon_equivalencies/record.py` wrote the program and the
//! physical-type table; its `README.md` says how.

use super::erfa::passes_with;
use super::examples::prints;
use std::io;

/// The equivalencies' files, each the name a program imports it by and the text the library
/// holds.
const EQUIVALENCIES: [(&str, &str); 3] = [
    (
        "astrobaryon_units_equivalencies.byn",
        include_str!("../../library/astrobaryon_units_equivalencies.byn"),
    ),
    (
        "astrobaryon_units_equivalency_kinds.byn",
        include_str!("../../library/astrobaryon_units_equivalency_kinds.byn"),
    ),
    (
        "astrobaryon_units_physical.byn",
        include_str!("../../library/astrobaryon_units_physical.byn"),
    ),
];

/// Every conversion through `spectral`, `parallax`, `temperature`, `temperature_energy`,
/// `mass_energy`, `dimensionless_angles`, the three Doppler conventions from a rest frequency,
/// wavelength and energy, `spectral_density` at a wavelength and a frequency, and
/// `brightness_temperature` with and without a beam gives `AstroPy`'s value, to the bit where
/// the maths library is glibc's and elsewhere within 1e-14 of it, and units no pair joins raise
/// `AstroPy`'s message.
#[test]
fn equivalencies_match_astropy() {
    let program = include_str!("../fixtures/astrobaryon_equivalencies/equivalencies.byn");
    passes_with("astrobaryon-equivalencies", program, &EQUIVALENCIES).unwrap();
}

/// `q.to(unit, equivalencies=e)` and `q.to_value(...)` through every public equivalency of
/// `astrobaryon.units` give `AstroPy`'s value for single values and arrays, to the bit where
/// the maths library is glibc's and elsewhere within 1e-14 of it, and units no pair joins
/// raise `AstroPy`'s message (decision 0094).
#[test]
fn conversions_through_the_public_names_match_astropy() {
    let program = include_str!("../fixtures/astrobaryon_equivalencies/public.byn");
    passes_with("astrobaryon-equivalencies-public", program, &[]).unwrap();
}

/// A unit in degrees Celsius is named by its physical type in the message for units no pair
/// joins, as `AstroPy` 8.0.3 names it, reading `deg_C` as kelvins: a temperature, a heat capacity
/// and a temperature gradient (issue #1782).
#[test]
fn degrees_celsius_have_a_physical_type() -> io::Result<()> {
    prints(
        "astrobaryon-celsius-type",
        r"from astrobaryon import units as u


def main():
    both = u.temperature() + u.temperature_energy()
    try:
        print((100.0 * u.deg_C).to(u.eV, equivalencies=both))
    except u.UnitConversionError as error:
        print(error.message)
    try:
        print((1.0 * (u.J / u.deg_C)).to(u.eV, equivalencies=both))
    except u.UnitConversionError as error:
        print(error.message)
    try:
        print((1.0 * (u.deg_C / u.m)).to(u.eV, equivalencies=both))
    except u.UnitConversionError as error:
        print(error.message)
",
        "'deg_C' (temperature) and 'eV' (energy/torque/work) are not convertible\n\
         'J / deg_C' (entropy/heat capacity) and 'eV' (energy/torque/work) are not convertible\n\
         'deg_C / m' (temperature gradient) and 'eV' (energy/torque/work) are not convertible\n",
    )
}

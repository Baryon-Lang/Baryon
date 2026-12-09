//! The engine of `AstroBaryon`'s `Time` (roadmap 4.2.2.2), built and run against `AstroPy` 8.0.2:
//! two-part arithmetic, reading and writing ISO, ISOT, JD and MJD, and changing between every
//! pair of time scales, each value `AstroPy`'s to the last bit where the maths library is glibc's,
//! as where the values were recorded ([`super::erfa::passes_with`]).
//!
//! The engine is four files of the standard library, `<std>/astrobaryon_time_*.byn`, which no
//! program can import until the public `Time` wraps them (decision 0084). So each test puts
//! those same files into its package, where the program imports them as its own modules, as the
//! cosmology core's tests do. `tests/fixtures/astrobaryon_time/record.py` wrote the programs;
//! the `README.md` beside it says how.

use super::erfa::passes_with;

/// The engine's files, each the name a program imports it by and the text the library holds.
const ENGINE: [(&str, &str); 4] = [
    (
        "astrobaryon_time_arithmetic.byn",
        include_str!("../../library/astrobaryon_time_arithmetic.byn"),
    ),
    (
        "astrobaryon_time_deltas.byn",
        include_str!("../../library/astrobaryon_time_deltas.byn"),
    ),
    (
        "astrobaryon_time_formats.byn",
        include_str!("../../library/astrobaryon_time_formats.byn"),
    ),
    (
        "astrobaryon_time_scales.byn",
        include_str!("../../library/astrobaryon_time_scales.byn"),
    ),
];

/// ISO and ISOT text, in the fast parser's fixed widths and the slow parser's looser ones, JD
/// and MJD numbers, and `day_frac` with a factor, a divisor and ties, as `AstroPy` reads them;
/// and text `AstroPy` refuses, with its messages.
#[test]
fn reading_dates_matches_astropy() {
    let program = include_str!("../fixtures/astrobaryon_time/parsing.byn");
    passes_with("astrobaryon-time-parsing", program, &ENGINE).unwrap();
}

/// ISO and ISOT text at every precision from 0 to 9, leap seconds included, and JD and MJD.
#[test]
fn writing_dates_matches_astropy() {
    let program = include_str!("../fixtures/astrobaryon_time/printing.byn");
    passes_with("astrobaryon-time-printing", program, &ENGINE).unwrap();
}

/// Every one of the 42 ordered pairs of the seven scales, at a random date and place, with a
/// random UT1 − UTC.
#[test]
fn changing_scales_matches_astropy() {
    let program = include_str!("../fixtures/astrobaryon_time/scales.byn");
    passes_with("astrobaryon-time-scales", program, &ENGINE).unwrap();
}

/// Differences in days and seconds, `Time + TimeDelta` and `Time - TimeDelta` in every scale but
/// UT1, across leap seconds, `Time - Time` between scales, and a difference's change of scale.
#[test]
fn time_differences_match_astropy() {
    let program = include_str!("../fixtures/astrobaryon_time/deltas.byn");
    passes_with("astrobaryon-time-deltas", program, &ENGINE).unwrap();
}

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

use super::erfa::{INTERNAL, passes_with};
use super::examples::prints;
use std::io;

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

/// [`ENGINE`] with the stand-ins for the files of `erfa` it uses.
fn engine() -> Vec<(&'static str, &'static str)> {
    [&ENGINE[..], &INTERNAL].concat()
}

/// ISO and ISOT text, in the fast parser's fixed widths and the slow parser's looser ones, JD
/// and MJD numbers, and `day_frac` with a factor, a divisor and ties, as `AstroPy` reads them;
/// and text `AstroPy` refuses, with its messages.
#[test]
fn reading_dates_matches_astropy() {
    let program = include_str!("../fixtures/astrobaryon_time/parsing.byn");
    passes_with("astrobaryon-time-parsing", program, &engine()).unwrap();
}

/// ISO and ISOT text at every precision from 0 to 9, leap seconds included, and JD and MJD.
#[test]
fn writing_dates_matches_astropy() {
    let program = include_str!("../fixtures/astrobaryon_time/printing.byn");
    passes_with("astrobaryon-time-printing", program, &engine()).unwrap();
}

/// Every one of the 42 ordered pairs of the seven scales, at a random date and place, with a
/// random UT1 − UTC.
#[test]
fn changing_scales_matches_astropy() {
    let program = include_str!("../fixtures/astrobaryon_time/scales.byn");
    passes_with("astrobaryon-time-scales", program, &engine()).unwrap();
}

/// Differences in days and seconds, `Time + TimeDelta` and `Time - TimeDelta` in every scale but
/// UT1, across leap seconds, `Time - Time` between scales, and a difference's change of scale.
#[test]
fn time_differences_match_astropy() {
    let program = include_str!("../fixtures/astrobaryon_time/deltas.byn");
    passes_with("astrobaryon-time-deltas", program, &engine()).unwrap();
}

/// `convert_many`, which converts its dates in parallel, gives each date the bits `convert`
/// gives it alone; and it refuses an array holding a date `erfa` refuses with the `ErfaError`
/// `AstroPy` 8.0.2 raises for the same array, `Time(np.array([2451545.0, -1e9, -2e9]),
/// format="jd", scale="utc").tai`.
#[test]
fn converting_many_dates_matches_one_at_a_time() {
    let program = r#"from erfa import ErfaError, fairhead
from astrobaryon_time_scales import convert, convert_many


def main() -> Raises[None, ErfaError]:
    n = 1000
    jd1: Array[f64, 1] = Array.zeros(n)
    jd2: Array[f64, 1] = Array.zeros(n)
    dut1: Array[f64, 1] = Array.zeros(n)
    for i in range(n):
        jd1[i] = 2400000.5
        jd2[i] = 40000.0 + 30.0 * i
    tdb1, tdb2 = convert_many(jd1, jd2, "utc", "tdb", dut1, 1.0, 5000.0, 1000.0)
    table = fairhead()
    for i in range(n):
        a, b = convert(table, jd1[i], jd2[i], "utc", "tdb", 0.0, 1.0, 5000.0, 1000.0)
        if a != tdb1[i] or b != tdb2[i]:
            print(f"date {i}: want {a} {b} got {tdb1[i]} {tdb2[i]}")
    jd2[1] = -1e9
    jd2[2] = -2e9
    want = 'ERFA function "utctai" yielded 1 of "unacceptable date"'
    try:
        convert_many(jd1, jd2, "utc", "tai", dut1, 0.0, 0.0, 0.0)
        print("no error")
    except ErfaError as error:
        if error.message != want:
            print(f"want {want} got {error.message}")
    print("done")
"#;
    passes_with("astrobaryon-time-many", program, &engine()).unwrap();
}

/// The format `plot_date`, read and written in four scales, through a leap second, before 1970, one
/// time and many, has `AstroPy`'s bits and text.
#[test]
fn plot_dates_match_astropy() -> io::Result<()> {
    prints(
        "astrobaryon-plot-dates",
        include_str!("../fixtures/astrobaryon_time/plot_dates.byn"),
        include_str!("../fixtures/astrobaryon_time/plot_dates.txt"),
    )
}

/// `astrobaryon.time`'s `Time` and `TimeDelta`, as a program imports them: times from ISO, ISOT,
/// JD and MJD read back in every format, every scale to every other, times moved by intervals
/// of every scale and format, taken from one another and compared, intervals added, scaled
/// and changed in scale, and the errors `AstroPy` 8.0.2 raises, with its messages.
#[test]
fn time_and_time_delta_match_astropy() {
    let program = include_str!("../fixtures/astrobaryon_time/public.byn");
    passes_with("astrobaryon-time-public", program, &[]).unwrap();
}

/// `astrobaryon.time`'s other formats (roadmap 4.2.2.3), as a program imports them: times in
/// every scale read back as Unix time, `unix_tai`, GPS time, `cxcsec`, decimal, Julian and
/// Besselian years and their text, day-of-year, FITS and `datetime` text; times built from a
/// number or text in each of those formats, named or guessed, with and without a scale; and the
/// errors `AstroPy` 8.0.3 raises, with its messages.
#[test]
fn other_time_formats_match_astropy() {
    let program = include_str!("../fixtures/astrobaryon_time/formats.byn");
    passes_with("astrobaryon-time-formats", program, &[]).unwrap();
}

/// `Time[Array[f64, 1]]`, the public array form, gives each time the bits a one-time `Time`
/// gives, in every scale and format, and raises `AstroPy`'s messages for what it refuses.
#[test]
fn many_times_match_single_times_to_the_bit() {
    let program = include_str!("../fixtures/astrobaryon_time/many.byn");
    passes_with("astrobaryon-time-public-many", program, &[]).unwrap();
}

/// The formats of roadmap 4.2.2.3 on `Time[Array[f64, 1]]`: every number and text format read
/// and written for many times gives each the bits one time gets, guessing over the whole
/// array as `AstroPy` guesses.
#[test]
fn many_times_in_every_format_match_single_times() {
    let program = include_str!("../fixtures/astrobaryon_time/many_formats.byn");
    passes_with("astrobaryon-time-many-formats", program, &[]).unwrap();
}

/// Values at the edge of what a `Time` holds raise `AstroPy` 8.0.3's messages, where each used to
/// panic: text with letters past ASCII before its last dot (issue #1776), a decimal year no date
/// reaches (issue #1777), and one time of many that ERFA refuses in UT1 (issue #1778). The
/// messages that list the allowed scales leave out `local`, which Baryon has not (issue #1784).
#[test]
fn times_at_the_edges_raise_astropy_s_errors() {
    let program = include_str!("../fixtures/astrobaryon_time/edges.byn");
    passes_with("astrobaryon-time-edges", program, &[]).unwrap();
}

/// A date past `erfa`'s leap seconds, or before UTC began, warns in every operation that warns
/// in `AstroPy` 8.0.3, with its text: one warning for each `erfa` routine, which counts the
/// dates of an array.
#[test]
fn dubious_dates_warn_as_astropy_does() {
    let program = include_str!("../fixtures/astrobaryon_time/warnings.byn");
    passes_with("astrobaryon-time-warnings", program, &[]).unwrap();
}

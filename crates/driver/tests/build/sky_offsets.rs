//! `AstroPy`'s `SkyOffsetFrame` and the `SkyCoord` methods that use it, `skyoffset_frame`,
//! `spherical_offsets_to`, `spherical_offsets_by` and `directional_offset_by` (roadmap 4.2.18.3),
//! of `docs/reference/sky-offsets.md`, reached through `astrobaryon.coordinates` as a user's
//! program reaches them.
//!
//! The program and the output it must print are written by
//! `tests/fixtures/sky_offsets/generate.py` from `AstroPy` 8.0.3, and every digit is compared.

use super::examples::prints;
use std::io;

/// Positions into and out of the offset frames of origins in eight frames, one and many, with and
/// without distances, print what `AstroPy` prints.
#[test]
fn offsets_from_a_position_match_astropy() -> io::Result<()> {
    prints(
        "sky-offsets",
        include_str!("../fixtures/sky_offsets/main.byn"),
        include_str!("../fixtures/sky_offsets/expected.txt"),
    )
}

/// The errors, and offsets from origins whose frames have an equinox, a time or a place, which
/// `AstroPy` forgets.
#[test]
fn refused_offsets_say_why_and_origins_keep_their_frames() -> io::Result<()> {
    prints(
        "sky-offsets-refused",
        include_str!("../fixtures/sky_offsets/refused.byn"),
        include_str!("../fixtures/sky_offsets/refused.expected"),
    )
}

/// Offsets, directions and distances of many positions, among them both poles, one without a
/// distance and one paired with itself, and sidereal times of many times, hold the bits each gives
/// alone (roadmap 4.2.18.72).
#[test]
fn many_positions_and_times_give_the_bits_of_one() -> io::Result<()> {
    let program = r#"from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, ValueError | OSError | IERSRangeError]:
    count = 211
    place = Array.arange(f64(count))
    ra = (place * 77.7) % 360.0
    dec = place * (180.0 / 210.0) - 90.0
    turn = place * 3.3 - 350.0
    far = (place * 0.9) % 181.0
    distance = 1.0 + (place * 13.0) % 97.0
    distance[7] = float("nan")
    one = SkyCoord(ra=101.287155 * u.deg, dec=-16.716116 * u.deg, distance=2.64 * u.pc)
    held = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, distance=distance * u.pc)
    strays = 0
    for stars in [held.copy(), held.galactic.icrs]:
        moved = stars.directional_offset_by(turn * u.deg, far * u.deg)
        toward, back = one.position_angle(stars), stars.position_angle(one)
        across = stars.position_angle(stars[::-1])
        apart, between = stars.separation_3d(one), stars.separation_3d(stars[::-1])
        for k in range(count):
            star, other = stars[k], stars[count - 1 - k]
            alone = star.directional_offset_by(turn[k] * u.deg, far[k] * u.deg)
            strays += int(moved.ra.degree[k] != alone.ra.degree)
            strays += int(moved.dec.degree[k] != alone.dec.degree)
            strays += int(toward.value[k] != one.position_angle(star).value)
            strays += int(back.value[k] != star.position_angle(one).value)
            strays += int(across.value[k] != star.position_angle(other).value)
            if k != 7:
                strays += int(apart.value[k] != star.separation_3d(one).value)
            if k != 7 and k != count - 8:
                strays += int(between.value[k] != star.separation_3d(other).value)
    print("positions", strays)
    times = Time(2445000.5 + 60.77 * place, format="jd", scale="utc")
    strays = 0
    for model in ["IAU1982", "IAU2000", "IAU2006"]:
        many = times.sidereal_time("mean", -70.7 * u.deg, model)
        for k in range(count):
            single = times[k].sidereal_time("mean", -70.7 * u.deg, model)
            strays += int(many.hour[k] != single.hour)
    turned = times.earth_rotation_angle(-70.7 * u.deg)
    for k in range(count):
        strays += int(turned.hour[k] != times[k].earth_rotation_angle(-70.7 * u.deg).hour)
    print("times", strays, len(times))
"#;
    prints("sky-many-as-one", program, "positions 0\ntimes 0 211\n")
}

/// The example of the reference page, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_offsets_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-offsets.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("sky-offsets-page", program, shown)
}

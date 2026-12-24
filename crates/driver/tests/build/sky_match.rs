//! Catalog matching for `SkyCoord` arrays (roadmap 4.2.4.5), `match_to_catalog_sky` and
//! `search_around_sky` with their module-level forms, checked against `AstroPy` 8.0.3: every
//! index, angle and distance, and every error message, to the bit. The program and its expected
//! output are written by `tests/fixtures/sky_match/generate.py`, through the public
//! `astrobaryon.coordinates` module, as a user's program reaches it.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Positions matched to a catalog and searched for close pairs, across frames, with and
/// without distances, print what `AstroPy` prints for the same calls.
#[test]
fn catalog_matches_and_searches_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_match/main.byn");
    let directory = package("sky_match", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_match/expected.txt");
    assert_eq!(printed, expected);
    Ok(())
}

/// The worked example `docs/examples/cross_match.byn` prints what the same program prints in
/// `AstroPy` 8.0.3, given in `docs/reference/sky-matching.md`.
#[test]
fn cross_match_example_matches_astropy() -> io::Result<()> {
    let program = include_str!("../../../../docs/examples/cross_match.byn");
    let directory = package("example-cross-match", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = "0 0 0.06701116235373916 matched\n\
        1 1 0.2663449258909679 matched\n\
        2 2 1.0960179711826825 matched\n\
        3 4 0.21798830731073113 matched\n\
        4 3 26.834620609000307 no match\n\
        pair 0 0 0.06701116231849417\n\
        pair 1 1 0.2663449259016638\n\
        pair 2 2 1.0960179711882565\n\
        pair 3 4 0.21798830731251825\n";
    assert_eq!(printed, expected);
    Ok(())
}

/// Pairs within limits from a small one to nearly the whole sky are those whose angle is within them, each
/// with the angle the two positions alone have, in rising order (roadmap 4.2.14.14): in a scattered
/// set, in one with many positions in each place, and close to a pole.
#[test]
fn close_pairs_are_all_those_within_the_limit() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord, search_around_3d, search_around_sky
from random import Philox


def places(rng: InOut[Philox], count: int, kind: int) -> tuple[Array[f64, 1], Array[f64, 1]]:
    lon, lat = Array.zeros(count), Array.zeros(count)
    for k in range(count):
        lon[k], lat[k] = 360.0 * rng.uniform(), 180.0 * rng.uniform() - 90.0
        if kind == 1:
            lon[k], lat[k] = float(int(lon[k] / 30.0) * 30), float(int(lat[k] / 30.0) * 30)
        elif kind == 2:
            lat[k] = 89.9 + lat[k] / 3600.0
    return (lon, lat)


def main() -> Raises[None, ValueError]:
    rng = Philox(7)
    total = 0
    for kind in range(3):
        a, b = places(rng, 60, kind)
        c, d = places(rng, 70, kind)
        first = SkyCoord(a * u.deg, b * u.deg)
        second = SkyCoord(c * u.deg, d * u.deg)
        for limit in [0.05, 7.0, 95.0, 179.5]:
            ones, twos, apart, away = search_around_sky(first, second, limit * u.deg)
            at = 0
            for i in range(60):
                alone = SkyCoord(a[i] * u.deg, b[i] * u.deg)
                angles = alone.separation(second).degree
                for j in range(70):
                    if angles[j] <= limit:
                        assert ones[at] == i and twos[at] == j and apart.degree[at] == angles[j]
                        at += 1
            assert at == len(ones)
            total += at
        far = Array.fill(60, 10.0)
        near = Array.fill(70, 11.0)
        one = SkyCoord(a * u.deg, b * u.deg, distance=far * u.pc)
        two = SkyCoord(c * u.deg, d * u.deg, distance=near * u.pc)
        ones, twos, apart, away = search_around_3d(one, two, 5.0 * u.pc)
        assert len(ones) > 0 and away.value.max() <= 5.0 and away.value.min() >= 1.0 - 1.0e-9
    print(total > 13000)
";
    let directory = package("sky-close-pairs", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "True\n");
    Ok(())
}

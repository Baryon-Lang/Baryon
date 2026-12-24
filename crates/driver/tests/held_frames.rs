//! The error for a frame class of `astrobaryon.coordinates` given a position, as `AstroPy`'s
//! frame objects may hold one (roadmap 4.2.18.37): the `SkyCoord` line that its note writes. The
//! rendered diagnostics are compared in full, and the lines they write are checked as a program.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `text` as a one-file package and returns every diagnostic, rendered and joined by blank
/// lines. An empty string means the package is clean.
fn check(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Frames given a position by keyword and in order, one through its module, one that no
/// `SkyCoord` is made in yet and one given lengths; the last line has frames alone, which pass.
#[test]
fn a_frame_given_a_position_shows_the_sky_coord() {
    let program = r#"
from astrobaryon import coordinates as coord
from astrobaryon import units as u
from astrobaryon.coordinates import FK5, ICRS, ITRS, LSR, AltAz, Angle, EarthLocation, Galactic
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    t = Time("2025-01-15 08:00:00")
    site = EarthLocation.from_geodetic(-70.7 * u.deg, -30.2 * u.deg, 2715.0 * u.m)
    print(ICRS(ra=10.0 * u.deg, dec=41.0 * u.deg))
    print(FK5(10.0 * u.deg, 41.0 * u.deg, equinox="J1975"))
    print(Galactic(Angle("121d"), Angle("-21d")))
    print(coord.AltAz(10.0 * u.deg, 45.0 * u.deg, 3.0 * u.km, obstime=t, location=site))
    print(ITRS(1.0 * u.km, 2.0 * u.km, 3.0 * u.km, obstime=t))
    print(LSR(ra=1.0 * u.deg, dec=2.0 * u.deg))
    print(ICRS(x=1.0 * u.pc, y=2.0 * u.pc, z=3.0 * u.pc))
    print(ICRS(), FK5("J1975"), AltAz(t, site))
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r#"error: `ICRS` is a frame, which holds no position of its own
  --> main.byn:11:11
   |
11 |     print(ICRS(ra=10.0 * u.deg, dec=41.0 * u.deg))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a position given to a frame
   = note: a `SkyCoord` holds a position: write `SkyCoord(ra=10.0 * u.deg, dec=41.0 * u.deg, frame="icrs")`

error: `FK5` is a frame, which holds no position of its own
  --> main.byn:12:11
   |
12 |     print(FK5(10.0 * u.deg, 41.0 * u.deg, equinox="J1975"))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a position given to a frame
   = note: a `SkyCoord` holds a position: write `SkyCoord(10.0 * u.deg, 41.0 * u.deg, frame="fk5", equinox="J1975")`

error: `Galactic` is a frame, which holds no position of its own
  --> main.byn:13:11
   |
13 |     print(Galactic(Angle("121d"), Angle("-21d")))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a position given to a frame
   = note: a `SkyCoord` holds a position: write `SkyCoord(Angle("121d"), Angle("-21d"), frame="galactic")`

error: `coord.AltAz` is a frame, which holds no position of its own
  --> main.byn:14:11
   |
14 |     print(coord.AltAz(10.0 * u.deg, 45.0 * u.deg, 3.0 * u.km, obstime=t, location=site))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a position given to a frame
   = note: a `SkyCoord` holds a position: write `coord.SkyCoord(10.0 * u.deg, 45.0 * u.deg, distance=3.0 * u.km, frame=coord.AltAz(obstime=t, location=site))`

error: `ITRS` is a frame, which holds no position of its own
  --> main.byn:15:11
   |
15 |     print(ITRS(1.0 * u.km, 2.0 * u.km, 3.0 * u.km, obstime=t))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a position given to a frame
   = note: a `SkyCoord` holds a position: write `SkyCoord(x=1.0 * u.km, y=2.0 * u.km, z=3.0 * u.km, frame=ITRS(obstime=t))`

error: `LSR` is a frame, which holds no position of its own
  --> main.byn:16:11
   |
16 |     print(LSR(ra=1.0 * u.deg, dec=2.0 * u.deg))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a position given to a frame
   = note: a `SkyCoord` holds a position, but cannot be made in `LSR` yet: make it in a frame such as ICRS and use `transform_to(LSR(...))`

error: `ICRS` is a frame, which holds no position of its own
  --> main.byn:17:11
   |
17 |     print(ICRS(x=1.0 * u.pc, y=2.0 * u.pc, z=3.0 * u.pc))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a position given to a frame
   = note: a `SkyCoord` holds a position, but takes `x`, `y` and `z` only in `ITRS`, `TEME` and `Galactocentric`: give it two angles and a `distance` in `ICRS`"#
    );
}

/// The lines the errors above write are programs that check.
#[test]
fn the_lines_shown_check() {
    let program = r#"
from astrobaryon import coordinates as coord
from astrobaryon import units as u
from astrobaryon.coordinates import ITRS, AltAz, Angle, EarthLocation, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    t = Time("2025-01-15 08:00:00")
    site = EarthLocation.from_geodetic(-70.7 * u.deg, -30.2 * u.deg, 2715.0 * u.m)
    print(SkyCoord(ra=10.0 * u.deg, dec=41.0 * u.deg, frame="icrs"))
    print(SkyCoord(10.0 * u.deg, 41.0 * u.deg, frame="fk5", equinox="J1975"))
    print(SkyCoord(Angle("121d"), Angle("-21d"), frame="galactic"))
    print(coord.SkyCoord(10.0 * u.deg, 45.0 * u.deg, distance=3.0 * u.km, frame=coord.AltAz(obstime=t, location=site)))
    print(SkyCoord(x=1.0 * u.km, y=2.0 * u.km, z=3.0 * u.km, frame=ITRS(obstime=t)))
"#;
    assert_eq!(check(program), "");
}

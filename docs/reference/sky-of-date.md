# Apparent places and satellites

The Earth's axis moves, so the right ascension and declination of a star on a given night are not
those of a catalog. `TETE` is AstroPy's frame of the sky as the Earth's equator and equinox of the
moment measure it: the apparent places that almanacs and JPL Horizons print. `TEME` is its frame
for satellites, the one their published orbits come in. `SkyCoord` makes a position in either, and
in every other frame of a time, from the angles or the x, y and z a program has there (roadmap
4.2.18.8 and 4.2.18.9).

```python
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, EarthLocation, ITRS, SkyCoord, TEME, TETE
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    when = Time("2025-03-01 03:00:00")
    site = EarthLocation(lat=-29.257 * u.deg, lon=-70.73 * u.deg, height=2400.0 * u.m)
    sirius = SkyCoord(ra=101.287155 * u.deg, dec=-16.716116 * u.deg)
    apparent = sirius.transform_to(TETE(obstime=when, location=site))
    print(apparent.ra.hour, apparent.dec.degree)

    satellite = SkyCoord(
        x=-4200.0 * u.km, y=4430.0 * u.km, z=-3070.0 * u.km, frame=TEME(obstime=when),
    )
    ground = satellite.transform_to(ITRS(obstime=when)).earth_location
    height = ground.height.to(u.km).value
    print(f"{ground.lon.degree:.4f} {ground.lat.degree:.4f} {height:.3f}")
    seen = satellite.transform_to(AltAz(obstime=when, location=site))
    print(f"{seen.az.degree:.4f} {seen.alt.degree:.4f} {seen.distance.to(u.km).value:.3f}")
```

```text
6.771437564667933 -16.744621428776124
-70.7028 -26.8426 459.189
0.4725 57.4984 534.446
```

The first line is where Sirius stood in that night's almanac. The next is the point of the Earth
below the satellite and its height in kilometres, and the last where the telescope sees it: its
azimuth, altitude and distance.

## The apparent place: `TETE`

- **`TETE(obstime=t)`** is the sky from the Earth's centre, with right ascension counted from the
  true equinox and declination from the true equator of `t`: precession, nutation, the aberration
  of light and its bending by the Sun are all in it. **`TETE(obstime=t, location=site)`** is the
  same from a place on the Earth, which moves the Moon by up to a degree and the stars by a third
  of an arcsecond.
- **`c.ra`** and **`c.dec`** are the apparent right ascension and declination. `CIRS` shares its
  equator but counts right ascension from another origin, so the two differ in `ra` alone.
- **`table=`** is an Earth orientation table read once, as `AltAz` takes it.
- A coordinate that came through an `AltAz` or `HADec` is seen from their place when the `TETE`
  is given none, as AstroPy's is.

## A satellite's frame: `TEME`

**`TEME(obstime=t)`** has the true equator of `t` and x toward its mean equinox, the frame of the
positions the SGP4 theory computes from a two-line element set. It is seen from the Earth's centre
and holds a position as `x`, `y` and `z`. Working out an orbit from its elements is not part of
AstroBaryon, nor of AstroPy: the numbers come from a program that does it.

## A position made in a frame of a time

| Call | Gives |
| --- | --- |
| `SkyCoord(ra=a, dec=b, frame=TETE(obstime=t))`, `GCRS`, `CIRS` | The position at a right ascension and declination of date, such as an almanac prints |
| `SkyCoord(x=a, y=b, z=c, frame=TEME(obstime=t))`, `ITRS` | A satellite, or a point fixed to the Earth |
| `SkyCoord(x=a, y=b, z=c, frame=Galactocentric())` | A star's place in the Galaxy |
| `c.earth_location` | The `EarthLocation` of a position in `ITRS`: the ground below a satellite, and its height |

Angles are quantities in any unit of angle, lengths in any unit of length, and `distance=` places
angles in space. Arrays make many positions, and a frame of many times pairs time `i` with position
`i`: an orbit becomes a ground track in one line. A latitude past ±90°, a negative distance, arrays
of two lengths and a count of times other than the count of positions are each a `ValueError`.

## For AstroPy users

| AstroPy | Baryon |
| --- | --- |
| `TETE()`, `TEME()` with no time, at J2000 | `obstime` is required |
| `TEME(CartesianRepresentation(x, y, z), obstime=t)` holds data itself | `SkyCoord(x=x, y=y, z=z, frame=TEME(obstime=t))` |
| `SkyCoord(x, y, z, frame=frame, representation_type="cartesian")` | `SkyCoord(x=x, y=y, z=z, frame=frame)` |
| `CIRS(obstime=t, location=site)`, `ITRS(..., location=site)`, `GCRS(..., obsgeoloc=p)` | Not taken; `TETE` takes a place |
| Velocities in `TEME`, `TETE` and `ITRS` | Positions only |
| `with erfa_astrom.set(ErfaAstromInterpolator(...))` | Not for these two frames: into them it does not compile, and from them it raises `ValueError` |

A path between `TETE` or `TEME` and a frame at another time or place takes fewer steps than
AstroPy's, which goes to the Earth-fixed frame of the target's time and place and back out of it.
The two round differently, by less than a microarcsecond for a star and some microarcseconds for a
satellite. Every other number is AstroPy 8.0.3's to the last bit on Linux.

## How it is checked

`crates/driver/tests/build/sky_apparent.rs` compares 1,278 lines with AstroPy 8.0.3's: positions
at random times from 2000 to 2026, with and without a distance, into both frames from the Earth's
centre and from four observatories, on into every other frame of a time and back; positions made
in each frame from angles or from x, y and z; and arrays at one time and at a time each.

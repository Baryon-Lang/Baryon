# Positions on the sky

The `astrobaryon.coordinates` module's `SkyCoord` is AstroPy's, for the AstroBaryon prototype
(roadmap 4.2.4.2): a position on the sky in ICRS, FK5, Galactic or barycentric mean ecliptic
coordinates, with an optional distance, proper motion and radial velocity, transformed between
those frames, compared with another position and moved through time. Every result matches
AstroPy 8 to the last bit on Linux: the build test compares a program's whole output with what
AstroPy prints for the same calls.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import FK5, SkyCoord
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    m31 = SkyCoord(ra=10.684708 * u.deg, dec=41.26875 * u.deg, distance=770.0 * u.kpc)
    galactic = m31.galactic
    print(galactic.l.degree, galactic.b.degree)   # 121.17432879499273 -21.57330878942908
    print(galactic.distance)                      # 769999.9999999994 pc
    precessed = m31.transform_to(FK5(equinox="J2025.5"))
    print(precessed.ra.to_string(unit="hourangle", sep=":"))   # 0:44:08.39265635
    vega = SkyCoord("18h36m56.33635s", "+38d47m01.2802s")
    print(m31.separation(vega).degree)            # 66.52614011394844
    print(m31.position_angle(vega).degree)        # 301.8344161323316
    barnard = SkyCoord(
        ra=269.4520769 * u.deg, dec=4.6933649 * u.deg, distance=1.8282 * u.pc,
        pm_ra_cosdec=-801.551 * u.mas / u.yr, pm_dec=10362.394 * u.mas / u.yr,
        radial_velocity=-110.11 * u.km / u.s, obstime=Time("2016-01-01 12:00:00", scale="tdb"),
    )
    later = barnard.apply_space_motion(Time("2026-01-01 12:00:00", scale="tdb"))
    print(later.ra.degree, later.dec.degree)      # 269.44984110281456 4.722171011409906
```

## Making a position

- **`SkyCoord(ra=..., dec=..., frame="icrs")`** takes the longitude and the latitude as
  quantities of angle, with the names AstroPy gives them in each frame: `ra` and `dec` in ICRS
  and FK5, `l` and `b` in `"galactic"`, `lon` and `lat` in `"barycentricmeanecliptic"`. An
  angle in any unit, `30.0 * u.arcmin` too, is converted to degrees, as AstroPy converts it.
- **`distance=`** is a quantity of length, `pm_ra_cosdec=` and `pm_dec=` (or `pm_l_cosb=` and
  `pm_b=`, `pm_lon_coslat=` and `pm_lat=`) a proper motion in any unit of angle per time, and
  `radial_velocity=` a speed. Each is optional; a proper motion needs both its components.
- **`equinox=`** sets the equinox of FK5 and of the ecliptic as a Julian epoch, `"J2025.5"`,
  J2000 unless given. **`obstime=`** is the `Time` the position was observed at, which
  [`apply_space_motion`](#moving-a-position) starts from.
- **`SkyCoord(lon, lat)`** with two `Angle`s, or with two texts that `Angle` reads,
  `SkyCoord("0h42m44.3s", "+41d16m09s")`, takes the same `frame`, `distance`, `equinox` and
  `obstime` after them.

A latitude past ±90°, an unknown frame or equinox, a missing longitude or latitude and half a
proper motion are `ValueError`s, with AstroPy's message where AstroPy has one:
`Coordinate frame name "fk4x" is not a known coordinate frame (['icrs', 'fk5', 'galactic',
'barycentricmeanecliptic'])`.

## Reading a position

- **`ra` and `dec`**, **`l` and `b`**, **`lon` and `lat`** are the position's longitude, a
  `Longitude`, and latitude, a `Latitude` ([Angles](angles-and-locations.md#angles)). Only the
  pair of the coordinate's own frame exists; another one panics with AstroPy's message,
  `'SkyCoord' object has no attribute 'ra'`.
- **`distance`** is the distance in parsecs, NaN parsecs for a position without one;
  **`has_distance`** says which.
- **`pm_ra_cosdec`**, **`pm_dec`**, **`pm_l_cosb`**, **`pm_b`** in mas/yr and
  **`radial_velocity`** in km/s are the velocity as it was given. A transformed position has
  none: AstroPy's transformed velocity is not built yet, so reading one panics.
- **`frame_name`** is AstroPy's name of the frame, `"icrs"`, and **`equinox`** a `Time` in TT.

## Transforming a position

`coordinate.transform_to(frame)` gives the position in another frame, the frame named by an
object, `ICRS()`, `FK5(equinox="J1975")`, `Galactic()`, `BarycentricMeanEcliptic()`, or by
AstroPy's name of it, `"galactic"`. The properties `icrs`, `fk5`, `galactic` and
`barycentricmeanecliptic` are the same transforms. A frame given without an equinox takes the
coordinate's own, as AstroPy does: `SkyCoord(..., equinox="J1990").fk5` stays at J1990.

Each transform takes AstroPy's path of rotations, in AstroPy's order: Galactic coordinates go
through FK5 at J2000, FK5 at one equinox goes to another through ICRS, and a position with a
distance is rotated as a vector of that length, so every rounding falls where AstroPy's does.
The result keeps the distance, the `obstime` and the equinox, and holds its angles in radians,
as AstroPy's transformed positions do; `ra.degree` converts them as AstroPy's would.

## Comparing two positions

- **`a.separation(b)`** is the angle between them, an `Angle` in degrees, by Vincenty's
  formula, as AstroPy's `separation` computes it.
- **`a.position_angle(b)`** is the direction from `a` to `b`, east of north, from 0 to 360°, an
  `Angle` in radians, as AstroPy's.

Both bring `b` into `a`'s frame first, at `a`'s equinox.

## Moving a position

`coordinate.apply_space_motion(new_obstime)` moves an ICRS position by its proper motion, and
by its radial velocity and distance when it has them, from its `obstime` to `new_obstime`,
through ERFA's `pmsafe` in TDB, as AstroPy does. A coordinate without an `obstime` raises
AstroPy's `ValueError`, `This object has no associated `obstime`. apply_space_motion() must
receive an obstime`, and one without a proper motion `SkyCoord requires velocity data to
evolve the position.`

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.coordinates import SkyCoord, ICRS, FK5, Galactic, BarycentricMeanEcliptic` | `from astrobaryon.coordinates import SkyCoord, ICRS, FK5, Galactic, BarycentricMeanEcliptic` | None |
| `SkyCoord(ra=10.68 * u.deg, dec=41.27 * u.deg, distance=770 * u.kpc)` | The same | The distance is held in parsecs; see [Validation](#validation) |
| `SkyCoord(l=..., b=..., frame="galactic")`, `SkyCoord(..., frame=FK5(equinox="J1975"))` | `SkyCoord(l=..., b=..., frame="galactic")`, `SkyCoord(..., frame="fk5", equinox="J1975")` | The frame is named by text; its equinox is a keyword |
| `SkyCoord("0h42m44.3s", "+41d16m09s")`, `SkyCoord(Angle(...), Angle(...))` | The same | None |
| `SkyCoord(10.68, 41.27, unit="deg")`, `SkyCoord("00 42 44.3 +41 16 09", unit=(u.hourangle, u.deg))` | `SkyCoord(ra=10.68 * u.deg, dec=41.27 * u.deg)`, `SkyCoord(Angle("00 42 44.3", "hourangle"), Angle("+41 16 09", "deg"))` | Numbers need their unit; one text for both angles is not read |
| `c.ra`, `c.dec`, `c.l`, `c.b`, `c.distance`, `c.pm_ra_cosdec`, `c.radial_velocity` | The same | The distance prints in parsecs |
| `c.transform_to(FK5(equinox="J2025.5"))`, `c.galactic`, `c.icrs` | The same | None, to the last bit |
| `c.separation(d)`, `c.position_angle(d)` | The same | None, to the last bit |
| `c.apply_space_motion(new_obstime=t)` | `c.apply_space_motion(t)` | ICRS positions; `dt=` is not taken |
| `SkyCoord([...], [...])`, `AltAz`, `GCRS`, `get_body`, `SkyCoord.from_name` | Not built | Arrays go through the engine's `_many` functions meanwhile |

## Validation

`tests/build/sky_coord.rs` runs a program that `tests/fixtures/sky_coord/generate.py` writes
with AstroPy 8.0.2 and a fixed seed, and compares its whole output with what AstroPy prints for
the same calls, digit for digit: six positions built in each of seven frames (ICRS, FK5 at
J2000, J2025.5 and J1975, Galactic, and the ecliptic at J2000 and J2030), with and without a
distance, each transformed to all seven; the frame properties and a chain of transforms;
separations and position angles within a frame and across frames; positions from sexagesimal
text and `Angle`s; eight space motions with and without a distance and a radial velocity, 50
years back and 25 forward; and the errors. That is 354 lines.

That check holds on Linux, where Baryon and NumPy call the same maths library, glibc, for
`sin`, `cos` and `atan2`. On a CPU with AVX-512, NumPy 2.5 uses its own `arctan2`, which
differs from glibc's in the last bit for about one value in thirteen; the fixture is recorded
with that code turned off, as `generate.py` says. On macOS, Apple's maths library can round a
last bit differently, so there an angle may differ from AstroPy's by up to one microarcsecond
and any other number by 1e-13 of itself or of 1, whichever is larger (the chief designer,
2026-12-13).

A distance is held in parsecs, where AstroPy keeps the unit it was given. A transform rotates
the position as a vector of that length, so with a distance in another unit the result can
differ from AstroPy's in the last bits: in the example above, AstroPy gives `galactic.b` as
-21.573308789429095 for 770 kpc and -21.57330878942908, as Baryon does, for 770,000 pc.

## Cost

A transform is one to three 3×3 rotations, AstroPy's steps, and one conversion each way between
angles and a vector; FK5 at an equinox other than J2000, and the ecliptic, first compute the
precession matrix, which costs more than the rotations. A `SkyCoord` is one position, a copy
type that allocates nothing. Many positions go through the engine's `_many` functions in
`astrobaryon_frames`, in parallel, until `SkyCoord` holds arrays.

## Not built yet

- Arrays of positions in one `SkyCoord`, which wait for the rule `Time` follows
  ([decision 0084](../decisions/0084-one-time-or-many.md)).
- The dated frames, `GCRS`, `CIRS`, `ITRS` and `AltAz`, with refraction and airmass, and the
  Sun and Moon from `get_body`: the engine computes them and the next part of roadmap 4.2.4.2
  wraps them.
- Velocities carried through a transform, and `apply_space_motion` outside ICRS or with `dt=`.
- A distance kept in the unit it was given, and a frame passed as an object to `SkyCoord(...)`.
- `SkyCoord.from_name` (roadmap 4.2.4.3).

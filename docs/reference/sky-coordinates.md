# Positions on the sky

The `astrobaryon.coordinates` module's `SkyCoord` is AstroPy's, for the AstroBaryon prototype
(roadmap 4.2.4.2): a position on the sky in ICRS, FK5, FK4, Galactic, Supergalactic or
barycentric ecliptic coordinates ([more frames](sky-frames.md),
roadmap 4.2.4.9), with an optional distance, proper motion and radial velocity, transformed between
those frames, into the sky seen from the Earth's centre at a time (GCRS and CIRS), into axes
that turn with the Earth (ITRS) and into azimuth and altitude at a place and time, compared with
another position and moved through time; `get_body` and `get_sun` give the Sun, the Moon and
the planets. Every result matches AstroPy 8 to the last bit on
Linux: the build test compares a program's whole output with what AstroPy prints for the same
calls.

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
  quantities of angle, with the names AstroPy gives them in each frame: `ra` and `dec` in ICRS,
  FK5, FK4 and FK4NoETerms, `l` and `b` in `"galactic"`, `sgl` and `sgb` in
  `"supergalactic"`, `lon` and `lat` in the two barycentric ecliptics. An
  angle in any unit, `30.0 * u.arcmin` too, is converted to degrees, as AstroPy converts it.
  A name the frame does not use, such as `ra=` with `frame="galactic"`, raises AstroPy's
  `ValueError`, `Unrecognized keyword argument(s) 'ra', 'dec'`.
- **`SkyCoord(120.0 * u.deg, 10.0 * u.deg, frame="galactic")`** takes the two in order in any
  frame, one position or many, without their names; a distance may come third, and the rest by
  keyword. One in order and the other by name is a compile error, where AstroPy raises.
- **`distance=`** is a quantity of length, `pm_ra_cosdec=` and `pm_dec=` (or `pm_l_cosb=` and
  `pm_b=`, `pm_lon_coslat=` and `pm_lat=`, `pm_sgl_cossgb=` and `pm_sgb=`) a proper motion in
  any unit of angle per time, and `radial_velocity=` a speed. Each is optional; a proper
  motion needs both its components. A negative distance raises `ValueError`, as in AstroPy; a
  distance of zero is a distance.
- **`equinox=`** sets the equinox of FK5, FK4 and the ecliptics as a Julian epoch,
  `"J2025.5"`, or a Besselian one, `"B1975"`: B1950 in FK4 and FK4NoETerms unless given, J2000
  in the rest. **`obstime=`** is the `Time` the position was observed at, which
  [`apply_space_motion`](#moving-a-position) starts from.
- **`SkyCoord(lon, lat)`** with two `Angle`s, or with two texts that `Angle` reads,
  `SkyCoord("0h42m44.3s", "+41d16m09s")`, takes the same `frame`, `distance`, `equinox` and
  `obstime` after them. A longitude's text may end in `E` or `W` and a latitude's in `N` or `S`.
- **The angles of another position** make one too: a `Longitude` and a `Latitude`, in order,
  `SkyCoord(c.ra, c.dec)`, or by the keywords above, `SkyCoord(ra=c.ra, dec=c.dec)` and
  `SkyCoord(l=c.l, b=c.b, frame="galactic")`. Both angles are of the same kind: a `Longitude` does
  not go with a quantity or an `Angle`. A `Latitude` where the longitude belongs does not build,
  where AstroPy raises `TypeError`.

A latitude past ±90°, an unknown frame or equinox, a missing longitude or latitude and half a
proper motion are `ValueError`s, with AstroPy's message where AstroPy has one:
`Coordinate frame name "fk4x" is not a known coordinate frame (['barycentricmeanecliptic',
'barycentrictrueecliptic', 'fk4', 'fk4noeterms', 'fk5', 'galactic', 'galactocentric',
'geocentricmeanecliptic', 'geocentrictrueecliptic', 'hcrs', 'heliocentricmeanecliptic',
'heliocentrictrueecliptic', 'icrs', 'precessedgeocentric', 'supergalactic'])`.
AstroPy's message lists all its frames; this one lists the frames a position can be sent to by
name here, all of which it can be made in but Galactocentric.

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

## More frames

FK4 and FK4NoETerms, Supergalactic and the barycentric true ecliptic, the frames centred on
the Sun or the Earth, HCRS, the heliocentric and geocentric ecliptics and `PrecessedGeocentric`,
and Galactocentric, x, y and z from the centre of the Milky Way (roadmap 4.2.4.9), work as the
frames above do, by class, by name and as properties.
[More sky frames](sky-frames.md) explains them, the path AstroPy takes through them and the
attributes it gives each frame.

## Seeing a position from the ground

```python
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, EarthLocation, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)
    frame = AltAz(obstime=Time("2025-03-01 03:00:00"), location=site)
    sirius = SkyCoord(ra=101.287155 * u.deg, dec=-16.716116 * u.deg).transform_to(frame)
    print(sirius.az.degree, sirius.alt.degree)   # 286.11247089528126 58.240702030230516
    print(sirius.secz)                           # 1.1761014034940356
    print(sirius.icrs.ra.degree)                 # 101.28715500001297
```

- **`AltAz(obstime=t, location=site)`** is AstroPy's frame of azimuth, north through east, and
  altitude above the horizon, seen from an `EarthLocation` at a `Time`. With `pressure=` above
  zero, `1013.25 * u.hPa`, the altitude includes refraction for the air's `temperature=`
  (°C), `relative_humidity=` (0 to 1) and the light's wavelength `obswl=`, AstroPy's defaults
  0 °C, 0 and 1 µm; a pressure of zero, the default, leaves refraction out, as in AstroPy.
- **UT1 − UTC and the pole's position** come from the default Earth orientation table,
  `earth_orientation_table()` ([Earth orientation data](earth-orientation.md)), which a frame
  reads when it is made. A program that makes many frames reads the table once and passes it,
  `AltAz(obstime=t, location=site, table=table)` with `table = IERS_A.open()`, as
  `Time.to_scale` takes one. A time outside the table is an `IERSRangeError`.
- **`coordinate.transform_to(frame)`** gives the position in the frame, from any frame, as
  AstroPy's `icrs_to_observed`: through ICRS, then light deflection by the Sun, aberration,
  the Earth's orientation and refraction. A position with a distance is first seen from the
  observer's place, its parallax, and the result's `distance` is the distance from there. A
  position in one `AltAz` frame goes to another through ICRS, as AstroPy merges the two,
  and one moved into the frame it is already in stays as it is.
- **`az`**, a `Longitude`, and **`alt`**, a `Latitude`, read the result, and **`secz`** is the
  secant of the zenith angle, the airmass of a flat atmosphere: 1 at the zenith, growing
  toward the horizon, negative below it. `icrs`, `galactic` and `transform_to` take it back.
- `separation` and `position_angle` bring the other position into the same `AltAz` frame.

## The sky from the Earth's centre: GCRS and CIRS

```python
from astrobaryon import units as u
from astrobaryon.coordinates import CIRS, GCRS, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    when = Time("2025-03-01 03:00:00")
    sirius = SkyCoord(ra=101.287155 * u.deg, dec=-16.716116 * u.deg)
    seen = sirius.transform_to(GCRS(obstime=when))
    print(seen.ra.degree, seen.dec.degree)       # 101.29021167494668 -16.719451002613017
    turned = seen.transform_to(CIRS(obstime=when, table=IERS_A.open()))
    print(turned.ra.degree, turned.dec.degree)   # 101.24872531625292 -16.744609617155145
```

- **`GCRS(obstime=t)`** is AstroPy's Geocentric Celestial Reference System: the sky seen from
  the Earth's centre at `t`, light deflection by the Sun and aberration included, on the ICRS
  axes. It needs no Earth orientation table. Every dated frame takes the Earth's place from
  the JPL file the settings file names, if it names one, and raises `ValueError` when that file
  cannot be read or does not cover `t` ([JPL ephemeris files](jpl-ephemeris.md)).
- **`CIRS(obstime=t)`** is the same sky turned onto the celestial intermediate pole and origin
  of `t`, AstroPy's Celestial Intermediate Reference System. It reads the default Earth
  orientation table, or the one passed, `CIRS(obstime=t, table=table)`, as `AltAz` does.
- **`ra`** and **`dec`** read a position in either, and `transform_to`, `icrs` and the other
  frames take it on. Each step is the one AstroPy 8 takes: from ICRS through ERFA's `atciqz`
  with the frame's observation parameters, the parallax first for a position with a distance;
  from GCRS to CIRS the position at the CIRS time, turned by the matrix `c2i06a`; from CIRS to
  `AltAz` the position at the `AltAz` frame's place, then ERFA's `atioq`; and through ICRS for
  every other pair, GCRS to `AltAz` among them. A position moved into the frame it is in stays
  as it is.
- **A frame takes what the program leaves out from the coordinate**, as AstroPy's
  `transform_to` merges them. A position that went through an `AltAz` frame keeps that
  frame's place and air: a `CIRS` frame it moves into is at that place, as
  `CIRS(obstime=t, location=site)` is in AstroPy, and an `AltAz` frame given no `pressure=`,
  `temperature=`, `relative_humidity=` or `obswl=` takes the value the first frame was given.
  So `up.transform_to(CIRS(obstime=t))` gives the topocentric CIRS, as in AstroPy.

## Axes that turn with the Earth: ITRS

```python
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, EarthLocation, ITRS, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    table = IERS_A.open()
    when = Time("2025-03-01 03:00:00")
    sirius = SkyCoord(ra=101.287155 * u.deg, dec=-16.716116 * u.deg)
    fixed = sirius.transform_to(ITRS(obstime=when, table=table))
    x, y, z = fixed.unit_vector
    print(x, y)   # -0.20897558726115983 -0.9345176420457412
    print(z)      # -0.2881075851728334
    site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)
    seen = fixed.transform_to(AltAz(obstime=when, location=site, table=table))
    print(seen.az.degree, seen.alt.degree)   # 286.1124708952696 58.24070203024745
```

- **`ITRS(obstime=t)`** is AstroPy's International Terrestrial Reference System: axes fixed to
  the Earth at `t`, x toward longitude 0 on the equator, y toward 90° east and z toward the
  north pole. It reads the default Earth orientation table, or the one passed with `table=`.
- **`x`**, **`y`** and **`z`** read a position with a distance there, in parsecs, as AstroPy's
  do. A direction has no distance, so reading its `x`, `y` or `z` stops the program with a
  message that names `unit_vector` (card 178). AstroPy gives a direction's as dimensionless
  quantities, but a property gives one type, so **`unit_vector`** gives them instead, as plain
  numbers `(x, y, z)`, the same bits; for a position with a distance it gives x, y and z over
  their length.
- A position goes to and from ITRS through the CIRS at its time, turned by the Earth's
  rotation angle and the pole's position, AstroPy's `cirs_to_itrs`. Between ITRS and `AltAz`
  AstroPy turns the vector straight onto the horizon, with its own refraction formula when the
  pressure is above zero, so the result differs from the path through ICRS by the aberration
  and light deflection that path adds: `fixed.transform_to(frame)` and
  `sirius.transform_to(frame)` give different altitudes, as in AstroPy. A position that went
  through an `AltAz` frame moves into the ITRS at that frame's place, the topocentric ITRS.
- AstroPy keeps a turned position as the vector the turn made, and a later step that reads it
  as a vector takes those bits; it keeps the angles instead when the coordinate carries an
  attribute the new frame lacks. AstroBaryon follows both rules, so every step rounds where
  AstroPy's does.

## The Sun, the Moon and the planets

`get_body(body, time)` is where the Sun, the Moon or a planet is seen from the Earth's centre at
`time`, and `get_body(body, time, location)` where it is seen from a place on the Earth, each a
`SkyCoord` in the GCRS at `time` with its distance in au, as AstroPy's `get_body` gives it with
its built-in ephemeris, or in km from a JPL file ([JPL ephemeris files](jpl-ephemeris.md)).
`get_sun(time)` is AstroPy's quicker Sun.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, EarthLocation, get_body, get_sun
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    table = IERS_A.open()
    when = Time("2025-03-01 03:00:00")
    site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)
    moon = get_body("moon", when, site, table)
    print(moon.ra.degree, moon.dec.degree)   # 355.26114341858784 -1.4546352493089831
    print(moon.distance.to(u.km))            # 366460.04636163637 km
    seen = moon.transform_to(AltAz(obstime=when, location=site, table=table))
    print(seen.az.degree, seen.alt.degree)   # 240.31598222776307 -39.46117134410771
    sun = get_sun(when)
    print(sun.ra.degree, sun.dec.degree)     # 341.92791428171444 -7.659126993987168
    mars = get_body("mars", when)
    print(mars.distance.to(u.au))            # 0.8632043436817276 AU
```

- **`body`** is `"sun"`, `"moon"`, `"earth"`, `"mercury"`, `"venus"`,
  `"earth-moon-barycenter"`, `"mars"`, `"jupiter"`, `"saturn"`, `"uranus"` or `"neptune"`, in
  any case, as AstroPy names them; any other raises `ValueError`. The positions come from
  ERFA's `epv00`, `moon98` and `plan94`, the ephemeris AstroPy calls `"builtin"`, unless the
  settings file names a JPL file, or `ephemeris=` names one for the call
  ([JPL ephemeris files](jpl-ephemeris.md)); a file also has `"pluto"`.
- `get_body` finds where the light seen at `time` left the body, repeating until the light
  travel time changes by less than 10 ns, then adds light deflection and aberration for the
  observer. With `location` the GCRS frame carries the place's GCRS position and velocity,
  AstroPy's `obsgeoloc` and `obsgeovel`, so the Moon is up to a degree from where the Earth's
  centre sees it, and a later `transform_to(GCRS(obstime=t))` keeps that observer, as AstroPy's
  attribute merging does. The form with `location` reads the default Earth orientation table,
  or the one passed after it.
- `get_sun` turns the Earth's heliocentric position around and adds the aberration of the
  Earth's velocity, with no light travel time or deflection: from 2000 to 2026 it is up to
  0.013″ from `get_body("sun", time)`.
- A body's distance is held in au, as AstroPy holds it, so every transform keeps AstroPy's
  bits; `distance` gives it in parsecs, and `.to(u.au)` or `.to(u.km)` back.

### Where a body is, from the barycentre

`get_body_barycentric(body, time)` is where a body is at `time`, not where it is seen: its x, y
and z from the solar system's centre of mass, along the ICRS axes, with no light travel time
and no observer. `get_body_barycentric_posvel(body, time)` gives that and the velocity.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import get_body_barycentric, get_body_barycentric_posvel
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    when = Time("2025-03-01 03:00:00")
    p = get_body_barycentric("jupiter", when)
    print(p)              # [0.60512795 4.65656005 1.98127627] AU
    print(p[0].to(u.km))  # 90525852.65668224 km
    place, velocity = get_body_barycentric_posvel("earth", when)
    print(velocity.to(u.km / u.s))  # [-10.45207083 -25.8702602  -11.21587446] km / s
```

- **Always au, and au a day**, from ERFA's series and from a JPL file. AstroPy gives km and km
  a day when the numbers come from a file; a Baryon quantity's unit is fixed when the program is
  compiled, so `.to(u.km)` asks for km. A ported program that reads `.value` from a file's
  position must add it: au and km differ by a factor of 150 million.
- The answer is an array of three with a unit, where AstroPy gives a `CartesianRepresentation`:
  `p[0]`, `p[1]` and `p[2]` are its `p.x`, `p.y` and `p.z`.
- `body` and `ephemeris=` are `get_body`'s, and the errors too: `ValueError` for a body the
  source does not have, a time a file does not cover and a file that cannot be read. Only one
  time is taken.

## Many positions in one `SkyCoord`

A `SkyCoord` holds one position or many: give it arrays where one position takes numbers. How
to make, read and transform many positions is on its own page,
[Many positions on the sky](sky-coordinate-arrays.md).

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
evolve the position.` The moved coordinate holds the proper motion and the radial velocity
at `new_obstime`, as `pmsafe` gives them, so a second move starts from them, as in AstroPy.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.coordinates import SkyCoord, ICRS, FK5, Galactic, BarycentricMeanEcliptic` | `from astrobaryon.coordinates import SkyCoord, ICRS, FK5, Galactic, BarycentricMeanEcliptic` | None |
| `FK4(equinox="B1975", obstime=t)`, `FK4NoETerms()`, `Supergalactic()`, `BarycentricTrueEcliptic(equinox=...)` | The same | None, to the last bit |
| `SkyCoord(ra=10.68 * u.deg, dec=41.27 * u.deg, distance=770 * u.kpc)` | The same | The distance is held in parsecs; see [Validation](#validation) |
| `SkyCoord(l=..., b=..., frame="galactic")`, `SkyCoord(..., frame=FK5(equinox="J1975"))` | `SkyCoord(l=..., b=..., frame="galactic")`, `SkyCoord(..., frame="fk5", equinox="J1975")` | The frame is named by text; its equinox is a keyword |
| `SkyCoord("0h42m44.3s", "+41d16m09s")`, `SkyCoord(Angle(...), Angle(...))` | The same | None |
| `SkyCoord(c.ra, c.dec)`, `SkyCoord(ra=c.ra, dec=c.dec)` | The same | A `Longitude` goes with a `Latitude` only: AstroPy also takes `SkyCoord(c.ra, 5 * u.deg)`. An `Angle` is given in order, without a keyword |
| `SkyCoord(10.68, 41.27, unit="deg")`, `SkyCoord("00 42 44.3 +41 16 09", unit=(u.hourangle, u.deg))` | `SkyCoord(ra=10.68 * u.deg, dec=41.27 * u.deg)`, `SkyCoord(Angle("00 42 44.3", "hourangle"), Angle("+41 16 09", "deg"))` | Numbers need their unit; one text for both angles is not read |
| `c.ra`, `c.dec`, `c.l`, `c.b`, `c.distance`, `c.pm_ra_cosdec`, `c.radial_velocity` | The same | The distance prints in parsecs |
| `print(c)`, `print(c.ra)` | Prints the struct's own fields | Not AstroPy's `<SkyCoord (ICRS): (ra, dec) in deg (10.68, 41.27)>` or `10d40m48s` yet (idea I.94): print `c.ra.degree` and `c.dec.degree` |
| `c.separation(d).arcsecond`, `.arcminute` | `c.separation(d).degree * 3600.0`, `* 60.0` | An `Angle` has `degree`, `hour` and `radian` only (idea I.94) |
| `c.transform_to(FK5(equinox="J2025.5"))`, `c.galactic`, `c.icrs` | The same | None, to the last bit |
| `c.separation(d)`, `c.position_angle(d)` | The same | None, to the last bit |
| `c.apply_space_motion(new_obstime=t)` | `c.apply_space_motion(t)` | ICRS positions; `dt=` is not taken; a moved position moved again can differ from AstroPy's in its last bits |
| `AltAz(obstime=t, location=site, pressure=..., temperature=..., relative_humidity=..., obswl=...)` | The same, and `table=` | The Earth orientation table is read when the frame is made, or passed once; `obstime` and `location` are required |
| `c.transform_to(frame)`, `c.altaz.az`, `c.alt`, `c.secz` | `c.transform_to(frame)`, `c.az`, `c.alt`, `c.secz` | None, to the last bit |
| `SkyCoord(az=..., alt=..., frame=frame)` | Not built | Make the position in ICRS and transform it |
| `GCRS(obstime=t)`, `CIRS(obstime=t)` | The same, and `table=` for `CIRS` | `obstime` is required; `GCRS`'s `obsgeoloc` and `obsgeovel` and `CIRS`'s `location` are not taken, though a `CIRS` frame takes the place of an `AltAz` frame the coordinate came through |
| `c.transform_to(GCRS(obstime=t)).ra`, `c.transform_to(CIRS(obstime=t)).dec` | The same | None, to the last bit |
| `ITRS(obstime=t)`, `c.x`, `c.y`, `c.z` | The same, and `table=` | `obstime` is required and `location` is not taken; `x`, `y` and `z` are parsecs and stop the program for a direction, whose components `unit_vector` gives as plain numbers; `earth_location` is not built |
| `get_body(body, time, location, ephemeris=...)`, `get_sun(time)` | The same, and `table=` after `location` | `ephemeris` is `"builtin"` or a file's path, with the settings file's file as the default ([JPL ephemeris files](jpl-ephemeris.md)), and `location` is required to be an `EarthLocation` or left out; `time.location` is not read |
| `get_body_barycentric(body, time, ephemeris)`, `get_body_barycentric_posvel(...)` | The same | Always au and au a day, where AstroPy gives km and km a day from a JPL file; an array of three, `p[0]` for `p.x`; one time |
| `with erfa_astrom.set(ErfaAstromInterpolator(300 * u.s)):` | `c.transform_to(frame, erfa_astrom=ErfaAstromInterpolator(300 * u.s))` | Named by the call, not set for a block ([Faster transforms at many times](sky-interpolation.md)) |
| `SkyCoord.from_name(name)`, `frame=` | `SkyCoord.from_name(name, catalogs)`, `frame=` | Offline, from the program's catalogs or the settings file's ([Star catalogs](catalogs.md#a-skycoord-from-a-name)); AstroPy's to the bit for the same position |
| `SkyCoord(ra=ras * u.deg, dec=decs * u.deg)`, `c.transform_to(frame)`, `c.ra` | The same | A frame of many times pairs time `i` with position `i`, without broadcasting; arrays of length 1 are not broadcast; `c[i]` is `c.at(i)` and `list(c)` is `c.each()`; `len(c)`, slices, `separation`, `x`, `y` and `z` of many are not built |
| `SkyCoord([...], [...])` | `SkyCoord(Angle(ras, "hourangle"), Angle(decs, "deg"))`, `ras` and `decs` arrays of numbers | Lists of texts are not read |

## Side by side with AstroPy

The worked example is [`night_sky.byn`](../examples/night_sky.byn): the Moon and the bright
planets over Cerro Pachón one night, each with its azimuth, altitude with refraction and
distance, the Sun's altitude, and the Moon's declination from the observatory and from the
Earth's centre. The same program in AstroPy 8.0.2:

```python
from astropy import units as u
from astropy.coordinates import AltAz, EarthLocation, get_body, get_sun
from astropy.time import Time

pachon = EarthLocation.from_geodetic(-70.73669 * u.deg, -30.24075 * u.deg, 2722.0 * u.m)
when = Time("2025-03-02 00:30:00")
sky = AltAz(obstime=when, location=pachon, pressure=744.0 * u.hPa, temperature=12.0 * u.deg_C)
sun = get_sun(when).transform_to(sky)
print("sun altitude:", sun.alt.degree)
for name in ["moon", "venus", "mars", "jupiter", "saturn"]:
    body = get_body(name, when, pachon)
    seen = body.transform_to(sky)
    print(name, seen.az.degree, seen.alt.degree, body.distance.to(u.au))
here = get_body("moon", when, pachon)
centre = get_body("moon", when)
print("moon's declination here and from the Earth's centre:", here.dec.degree,
      centre.dec.degree)
```

The AstroBaryon program reads the same, with `astrobaryon` for `astropy`, `main()` around it,
and the Earth orientation table opened once and passed to `AltAz` and `get_body`, where
AstroPy reads its own. It prints every line AstroPy prints, digit for digit:

```text
sun altitude: -16.257925228825904
moon 274.46570400989157 -2.2684002655988293 0.002421176817946328 AU
venus 279.3904521977325 -4.860328812146332 0.337223628240022 AU
mars 13.222932937470535 32.7284436055261 0.8704430207532232 AU
jupiter 331.380682113006 32.258733008982695 4.993687875303008 AU
saturn 257.8807132231579 -9.55385834932736 10.58888363436444 AU
moon's declination here and from the Earth's centre: 4.924240497816083 4.4199113633279055
```

## Validation

`tests/build/sky_coord.rs` runs a program that `tests/fixtures/sky_coord/generate.py` writes
with AstroPy 8.0.2 and a fixed seed, and compares its whole output with what AstroPy prints for
the same calls, digit for digit: six positions built in each of seven frames (ICRS, FK5 at
J2000, J2025.5 and J1975, Galactic, and the ecliptic at J2000 and J2030), with and without a
distance, each transformed to all seven; the frame properties and a chain of transforms;
separations and position angles within a frame and across frames; positions from sexagesimal
text and `Angle`s; eight space motions with and without a distance and a radial velocity, 50
years back and 25 forward; and the errors. That is 354 lines.

`tests/build/sky_altaz.rs` does the same for `AltAz` with `tests/fixtures/sky_altaz/generate.py`
and the Earth orientation table the release carries: twelve positions at four observatories at
random times from 2000 to 2026, with and without refraction and a distance, into `AltAz` and
back to ICRS and on to Galactic coordinates, with their airmass; Galactic and FK5 positions
into `AltAz` and from one `AltAz` frame to another at another place and time; and separations
and position angles in `AltAz` and across frames, and a position moved into its own frame.
That is 96 lines, every digit AstroPy's.

`tests/build/sky_dated.rs` does the same for `GCRS` and `CIRS` with
`tests/fixtures/sky_dated/generate.py`: twelve positions at random times, with and without a
distance, from ICRS into both and back, between the two at the same time and at others, and on
to Galactic coordinates; nine positions from CIRS and GCRS into `AltAz` at three observatories,
with and without refraction, and back into CIRS and GCRS at the same and other times, into a
second `AltAz` frame that takes the first one's air, and through a CIRS frame at the `AltAz`
frame's place; Galactic positions into both; and separations and position angles in CIRS. That
is 285 lines, every digit AstroPy's.

`tests/build/sky_itrs.rs` does the same for `ITRS` with `tests/fixtures/sky_itrs/generate.py`:
ten positions at random times, with and without a distance, from ICRS, GCRS and CIRS into
`ITRS` and back and from one `ITRS` time to another; and nine positions from `ITRS` into
`AltAz` at three observatories, with and without refraction, back into the `ITRS` at the
frame's place and on to ICRS, with `x`, `y`, `z` and `unit_vector`. That is 172 lines, every
digit AstroPy's.

`tests/build/sky_bodies.rs` does the same for `get_body` and `get_sun` with
`tests/fixtures/sky_bodies/generate.py`: the Sun, the Moon and the eight `plan94` bodies at 22
random times, seen from the Earth's centre and from three observatories, and the Sun by
`get_sun` at six of the times, each moved into ICRS, CIRS, `AltAz` with and without
refraction, a GCRS at another time and `ITRS`. That is 224 lines, every digit AstroPy's.

`tests/build/sky_barycentric.rs` does the same for `get_body_barycentric` and
`get_body_barycentric_posvel` with `tests/fixtures/sky_barycentric/generate.py`: the eleven
bodies of ERFA's series at 12 random times each and four of a small JPL file at 12, beside
AstroPy's after its own `.to(u.au)`. That is 360 lines, every digit AstroPy's.

That check holds on Linux, where Baryon and NumPy call the same maths library, glibc, for
`sin`, `cos` and `atan2`. On a CPU with AVX-512, NumPy 2.5 uses its own `arctan2`, which
differs from glibc's in the last bit for about one value in thirteen; the fixture is recorded
with that code turned off, as `generate.py` says. On macOS, Apple's maths library can round a
last bit differently, so there an angle may differ from AstroPy's by up to one microarcsecond
and any other number by 1e-13 of itself or of 1, whichever is larger (the chief designer,
2026-12-13).

A distance given to `SkyCoord` is held in parsecs, where AstroPy keeps the unit it was given. A
transform rotates the position as a vector of that length, so with a distance in another unit the
result can differ from AstroPy's in the last bits: in the example above, AstroPy gives `galactic.b`
as -21.573308789429095 for 770 kpc and -21.57330878942908, as Baryon does, for 770,000 pc.

A right ascension given in hours, as in `SkyCoord("10h00m02s", "+02d00m10s")`, is held in degrees,
where AstroPy keeps the hours and turns them into radians in one step. A separation, position angle
or transform can then differ from AstroPy's in the last bits of each angle: for two such positions
31.6 arcseconds apart, `separation` differs by 7e-11 arcseconds. The same positions given in degrees
match to the last bit.

A position with a distance keeps the vector a rotation gives it, as AstroPy's frame keeps its
Cartesian data, and the next transform starts from that vector rather than from the angles read
back from it, which round it. One that also has a proper motion or a radial velocity, but not both,
goes back to angles after each rotation, as AstroPy's does, until a step through FK4 or a dated
frame. So a chain of transforms, ICRS to FK5 at J1975 and then to the galactic frame, gives
AstroPy's bits, as one transform does.

Two last bits of AstroPy's are not copied, because they come from turning angles into a vector and
back once more than the transform needs. AstroPy does so when it reads the angles of a transformed
position that has a velocity and no distance, and when it takes a position with a distance and a
velocity into `GCRS`, `CIRS`, `ITRS` or `AltAz`. There an angle can differ by about 1e-13 degrees.

Matching positions to a catalog is on its own page, [Matching catalogs](sky-matching.md).

## Cost

Measured on a 2.3 GHz Xeon with `baryon build --release`, making a frame given a table costs
about 0.04 ms for `GCRS`, 0.08 ms for `AltAz` and 0.14 ms for `CIRS` or `ITRS`: the time in TT,
UT1 and TDB, the Earth's position and velocity, and ERFA's `apcs` or `apco`. AstroPy 8.0.2
makes the frame and moves one position into it in 0.7 ms for GCRS, 1.1 ms for CIRS, 1.3 ms for
`AltAz` and 1.7 ms for ITRS on the same machine. Reading the default table instead of passing
one adds about 10 ms, so a frame made in a loop should be given the table. A transform into a
frame already made is about 0.3 to 0.4 µs.

`get_body` costs about 0.3 ms, against AstroPy's 3 to 4 ms, and `get_sun` 0.07 ms, against
0.4 ms: most of either is ERFA's `epv00`, which the light travel time iteration calls several
times.

A transform between the fixed frames is one to three 3×3 rotations, AstroPy's steps, and one
conversion each way between angles and a vector; FK5 at an equinox other than J2000, and the
ecliptic, first compute the precession matrix, which costs more than the rotations. A `SkyCoord` is
one position, a copy type that allocates nothing; one in a dated frame carries the frame, about
600 bytes. A `SkyCoord` of many positions holds nine arrays of 8 bytes per position, and every
transform makes new ones. For 1,000,000 directions on 4 cores, making the `SkyCoord` takes
0.05 s, into the galactic frame 0.09 s and into `AltAz` 0.13 s, against AstroPy's 0.02, 0.15
and 0.25 s on the same machine; on one core 0.06, 0.21 and 0.32 s. Making them costs more than
AstroPy's because the latitudes are checked and the longitudes wrapped element by element.

Many positions in a dated frame go through `coordinates_dated_many`, which runs the
one-position transform on every element in a `prange` loop, so each element gets exactly the
bits a one-position `SkyCoord` gets, at any thread count. For 1,000,000 directions on 4 cores,
ICRS into `GCRS` takes 0.05 s, `CIRS` 0.05 s, `ITRS` 0.07 s and `AltAz` with refraction 0.08 s;
AstroPy's `transform_to` of one array takes 0.11, 0.12, 0.16 and 0.25 s on the same machine,
so the arrays run 2.2 to 3.1 times faster. On one core they take 0.14, 0.14, 0.22 and 0.26 s,
a little slower than AstroPy's: about 60 percent of the time is the platform's arctangents,
sines and cosines, which both call alike to keep the same bits, and the rest is the work Baryon
does around them for each position. The time falls about in step with the cores used.

Positions with a time each, as a time series holds them, go through `coordinates_dated_times`:
the rows are grouped by their exact time, one frame is made per distinct time, the frames in
parallel, and each row runs the one-position transform with its group's frame, so it gets the
bits it would get alone. For 1,000,000 rows at 2,000 distinct times, 500 rows a time, on 4
cores, ICRS into `GCRS` takes 0.11 s, `CIRS` 0.18 s, `ITRS` 0.21 s and `AltAz` with refraction
0.17 s. AstroPy, given the same times as one array, makes the frame's parameters again for every
row: 40, 60, 73 and 59 s on the same machine, measured on 100,000 rows. Most of what remains is
ERFA's `nut00a` and `epv00` for each frame, `epv00` copying its tables on every call until the
compiler can hold them as constants (roadmap 2.10).

When every row has a different time, as an event list's do, no frame is shared, and an exact
transform into `AltAz` takes 4.3 to 5.0 s for 200,000 rows on 4 cores. `erfa_astrom=` brings that
to about 0.1 s for a stated loss of accuracy: see
[Faster transforms at many times](sky-interpolation.md).

## Not built yet

- A frame of many times broadcast against positions of another count; `obstime` taken from
  the positions when a frame is given none; `len`, slices, `separation`, `position_angle`,
  `SkyCoord.from_name` and `get_body` for many positions; velocities of many positions carried
  through a transform.
- A position made directly in a dated frame.
- `get_body`, `get_body_barycentric` and `get_body_barycentric_posvel` for an array of times.
- `GCRS(obsgeoloc=..., obsgeovel=...)`, `CIRS(location=...)`, `ITRS(location=...)`,
  `earth_location`, and a dated frame's `obstime` taken from the coordinate's when the frame is
  given none.
- An `ITRS` position at a place moved into a GCRS at another time steps through a CIRS at that
  place and time, which needs UT1: the GCRS frame reads no Earth orientation table, so the step
  takes UT1 as UTC and the pole at rest there, where AstroPy reads its table. At the Earth's
  centre, the default, the two agree to the bit.
- A dated frame's time in a scale other than UTC is converted to UTC first, where AstroPy
  converts it to TT directly; the two can differ in the last bits. Two frames at one time
  written in two scales are two frames, where AstroPy finds them the same.
- Velocities carried through a transform, and `apply_space_motion` outside ICRS or with `dt=`.
- A distance kept in the unit it was given, beyond the au or km of a body from
  `get_body` or `get_sun`, and a frame passed as an object to `SkyCoord(...)`.
- `SkyCoord.from_name(name, parse=True)`, names that are coordinates.
- AstroPy's other frames: Galactic LSR, TEME and the rest.

# The Sun, the Moon and the planets

The `astrobaryon.coordinates` module places the Sun, the Moon and the planets, as they are seen
and as they are, with AstroPy's functions and AstroPy's results
([Positions on the sky](sky-coordinates.md#validation) says how they were checked). This page is
about `get_body`, `get_sun` (roadmap 4.2.4.2) and `get_body_barycentric` (roadmap 4.2.4.10).

## Where a body is seen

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
- `get_body` finds where the light seen at `time` left the body, repeating until the light travel
  time changes by less than 10 ns, then adds light deflection and aberration for the observer. With
  `location` the GCRS frame carries the place's GCRS position and velocity, AstroPy's `obsgeoloc`
  and `obsgeovel`, so the Moon is up to a degree from where the Earth's centre sees it, and a later
  `transform_to(GCRS(obstime=t))` or `precessedgeocentric` keeps that observer, as AstroPy's
  attribute merging does. The form with `location` reads the default Earth orientation table, or the
  one passed after it.
- `get_sun` turns the Earth's heliocentric position around and adds the aberration of the
  Earth's velocity, with no light travel time or deflection: from 2000 to 2026 it is up to
  0.013″ from `get_body("sun", time)`.
- A body's distance is held in au, as AstroPy holds it, so every transform keeps AstroPy's
  bits; `distance` gives it in parsecs, and `.to(u.au)` or `.to(u.km)` back.

## At many times

`get_body("moon", times, site)` and `get_sun(times)` with a `Time` of many give one `SkyCoord` with
a position for each time, in the GCRS at that time, each with the bits one time gives. It goes into
the frame of the same times, as a night's plan needs:

```python
times = Time("2026-03-14 01:00:00") + Array.linspace(-6.0, 6.0, 25) * u.hour
frame = AltAz(obstime=times, location=site)
moon = get_body("moon", times, site).transform_to(frame)
dark = get_sun(times).transform_to(frame).alt < -18.0 * u.deg
```

The orientation table is read once and the times run in parallel. Positions seen from a place go
into `AltAz` and the frames of the same times, and to ICRS; into the GCRS at other times they stop
the program with a message, as the frame would need the place's motion at each time.

## Where a body is, from the barycentre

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

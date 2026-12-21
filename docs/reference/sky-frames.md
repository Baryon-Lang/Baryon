# More sky frames

Roadmap 4.2.4.9 adds ten of AstroPy's frames to [`SkyCoord`](sky-coordinates.md), each with
`transform_to` by object or by name, a property of the same name, and the same steps for many
positions: four fixed frames here, and six frames centred on the Sun or the Earth
[below](#frames-centred-on-the-sun-or-the-earth).

- **`FK4(equinox="B1950", obstime=None)`**, the fourth Fundamental Katalog, whose positions
  carry the E-terms of aberration, the part of the annual aberration the Earth's elliptical
  orbit makes, which stays the same for a star year after year. FK4 turns slowly against FK5,
  so the step between them depends on the time of observation, `obstime`, which defaults to
  the equinox. **`FK4NoETerms`** is the same frame with the E-terms taken out.
- **`Supergalactic()`**, with `sgl` and `sgb`, the plane of the Local Supercluster, from
  Galactic coordinates (Lahav et al. 2000).
- **`BarycentricTrueEcliptic(equinox="J2000")`**, the ecliptic and equinox of date with
  nutation, beside `BarycentricMeanEcliptic`, which leaves nutation out.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import BarycentricTrueEcliptic, FK4, SkyCoord
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    m31 = SkyCoord(ra=10.684708 * u.deg, dec=41.26875 * u.deg)
    old = m31.fk4
    print(f"{old.ra.degree:.10f} {old.dec.degree:.10f}")
    seen = FK4(equinox="B1975", obstime=Time("1980-01-01"))
    later = m31.transform_to(seen)
    print(f"{later.ra.degree:.10f} {later.dec.degree:.10f}")
    print(f"{m31.supergalactic.sgl.degree:.10f}")
    true = m31.transform_to(BarycentricTrueEcliptic(equinox="J2025.5"))
    print(f"{true.lon.degree:.10f} {true.lat.degree:.10f}")
    catalog = SkyCoord(ra=10.0 * u.deg, dec=40.0 * u.deg, frame="fk4")
    print(f"{catalog.icrs.ra.degree:.10f} {catalog.icrs.dec.degree:.10f}")
```

It prints AstroPy 8.0.3's values, here to ten decimal places; the tests below check every
bit:

```text
10.0003960263 40.9949254226
10.3419505688 41.1319509087
336.1929717507
28.2043276171 33.3504210337
10.6828002422 40.2738269233
```

A transform takes AstroPy's path through its graph, and gives each frame on the way the
attributes AstroPy gives it. FK4 reaches ICRS through FK4NoETerms and FK5; Galactic and
FK4NoETerms meet directly; Supergalactic hangs from Galactic. A frame in the middle takes the
target's equinox when the target has one, else the coordinate's, and FK4NoETerms there takes
the `obstime` the coordinate carries, else the FK4 frame's equinox. The E-terms are taken out on
the unit vector and put back by AstroPy's ten rounds of iteration, the distance kept. Three of
AstroPy's choices carry over, and can surprise:

- A frame made without an equinox takes the coordinate's when the coordinate was given one:
  `SkyCoord(..., frame="fk5", equinox="J1975.5").fk4` is FK4 at J1975.5, not B1950.
- A transform into FK4 sets the coordinate's equinox and `obstime`, so `m31.fk4.fk5` is FK5
  at B1950, and later transforms into FK4NoETerms use the `obstime` the first one set.
- FK4's `obstime` defaults to the equinox the frame was made with, not the one it takes from
  the coordinate.

## Frames centred on the Sun or the Earth

Six frames have a time of observation, `obstime`, J2000 TT unless given, and all but HCRS an
equinox, J2000 unless given. A frame given neither takes the coordinate's when the coordinate
carries one, as AstroPy's `SkyCoord` merges them:

- **`HCRS(obstime=None)`**, ICRS's axes with the origin at the Sun's centre, with `ra` and
  `dec`. **`HeliocentricMeanEcliptic`** and **`HeliocentricTrueEcliptic`**`(equinox, obstime)`
  are the same turned onto the ecliptic of the equinox, with `lon` and `lat`, the true one with
  nutation. The Sun's place is AstroPy's built-in ephemeris, ERFA's `epv00`.
- **`GeocentricMeanEcliptic`** and **`GeocentricTrueEcliptic`**`(equinox, obstime)`, the GCRS at
  `obstime`, seen from the Earth's centre, turned onto the ecliptic, with `lon` and `lat`.
- **`PrecessedGeocentric(equinox, obstime)`**, the GCRS turned onto the mean equator of the
  equinox, with `ra` and `dec`.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import GeocentricTrueEcliptic, HCRS, SkyCoord
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    when = Time("2025-03-01 03:00:00")
    sirius = SkyCoord(ra=101.287155 * u.deg, dec=-16.716116 * u.deg, distance=2.64 * u.pc)
    centred = sirius.transform_to(HCRS(obstime=when))
    print(f"{centred.ra.degree:.10f} {centred.dec.degree:.10f} {centred.distance.value:.10f} pc")
    print(f"{sirius.heliocentricmeanecliptic.lon.degree:.10f}")
    seen = sirius.transform_to(GeocentricTrueEcliptic(equinox="J2025", obstime=when))
    print(f"{seen.lon.degree:.10f} {seen.lat.degree:.10f}")
    print(f"{sirius.precessedgeocentric.ra.degree:.10f}")
    print(f"{seen.icrs.ra.degree:.10f} {seen.icrs.distance.value:.10f} pc")
```

It prints AstroPy 8.0.3's values, here to ten decimal places; the tests below check every
bit:

```text
101.2871543266 -16.7161157016 2.6400000142 pc
104.0816676854
104.4341671467 -39.6052160864
101.2931847994
101.2871550000 2.6400000000 pc
```

The heliocentric frames move the origin, so only a position with a distance can reach or leave
them; a direction stops the program with `a direction cannot move to or from the Sun's
centre: give it a distance`, where AstroPy raises `UnitsError`. GCRS and the geocentric frames
reach HCRS directly, as AstroPy's do, so a direction can go that way. The steps are
AstroPy's: ICRS to a heliocentric frame turns the vector and then adds the barycentre's offset
from the Sun, turned too; two frames of one heliocentric kind combine their two steps through
ICRS into one before touching the position; a geocentric frame is the GCRS at its time,
turned. Along a path, the frames between take the target's time of observation and, when it
has one, its equinox, so a coordinate in FK4 sent to a geocentric ecliptic goes through FK5 at
that ecliptic's equinox, and one leaving a geocentric frame for a frame at another time goes
through the GCRS at that time. A position with a distance travels as its cartesian vector,
which a transform keeps as AstroPy's frames do, so a chain of transforms rounds where
AstroPy's rounds.

## Validation

`tests/build/sky_frames.rs` runs a program that `tests/fixtures/sky_frames/generate.py` writes
with AstroPy 8.0.3 and a fixed seed, and compares its whole output with what AstroPy prints for
the same calls, digit for digit, on Linux, and within one microarcsecond elsewhere: four
positions, with and without a
distance, made in nine frames (ICRS, FK5 at J1975.5, Galactic, Supergalactic, the true ecliptic
at J2010, FK4 at B1950, at B1975 and with an `obstime`, and FK4NoETerms at B1925) and each
transformed to twelve; transforms by name, the frame properties and chains of them; arrays
through FK4 at one time of observation and at one per position; positions with a proper motion
through the E-terms; and the errors. That is 599 lines.

`tests/build/sky_solar.rs` does the same for the frames centred on the Sun or the Earth with
`tests/fixtures/sky_solar/generate.py`: four positions, with and without a distance, made in
nine frames (ICRS, FK5, FK4 with an `obstime`, HCRS, both heliocentric and both geocentric
ecliptics and `PrecessedGeocentric`) and each transformed to eighteen, among them GCRS, CIRS
and `AltAz`; transforms by name, the properties, and chains that carry the equinox and the time
of observation between frames; the Sun from `get_sun`, held in au (in the frames centred on
the Sun only its distance is checked to be under 1e-15 pc, since its direction there is rounding
noise); and arrays. That is 541 lines, and a test that a direction stops at a move of origin.

## Not built yet

- Velocities carried through FK4's E-terms or into the frames centred on the Sun or the Earth,
  as through every other transform.
- These six frames at many times at once, as `GCRS` can be: positions that carry different
  times of observation stop the program on the way into one.
- `obsgeoloc` and `obsgeovel` of `PrecessedGeocentric`, which stay at the Earth's centre.
- From ITRS into FK4 given another `obstime`, AstroPy steps through the CIRS at that time, which
  needs the Earth orientation table; here the step goes through the CIRS at the ITRS time, so
  the result can differ from AstroPy's in its last bits, about 10⁻¹³ degrees.
- AstroPy's other frames: Galactocentric comes next in roadmap 4.2.4.9; Galactic LSR, TEME and
  the rest after.

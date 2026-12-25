# More sky frames

Roadmap 4.2.4.9 adds eleven of AstroPy's frames to [`SkyCoord`](sky-coordinates.md), each
with `transform_to` by object or by name, a property of the same name, and the same steps for
many positions: four fixed frames here, six frames centred on the Sun or the Earth
[below](#frames-centred-on-the-sun-or-the-earth), and
[Galactocentric](#the-galactocentric-frame). Roadmap 4.2.18.15 adds three
[at rest among the stars](#at-rest-among-the-stars). `print` writes a frame as AstroPy does,
`<FK4 Frame (equinox=B1975.000, obstime=B1975.000)>` ([the text](printing-sky-values.md)), and
`frame.equinox` and `frame.obstime` are its equinox and its time, each a `Time`, with AstroPy's
default for one not given: `HCRS().obstime` is J2000. The `location` of an `AltAz`, `HADec` or
`TETE` frame is an `EarthLocation`.

- **`FK4(equinox="B1950", obstime=None)`**, the fourth Fundamental Katalog, whose positions
  carry the E-terms of aberration, the part of the annual aberration the Earth's elliptical
  orbit makes, which stays the same for a star year after year. FK4 turns slowly against FK5,
  so the step between them depends on the time of observation, `obstime`, which defaults to
  the equinox: a `Time`, or an epoch in text, `FK4(obstime="J1992.21")`. **`FK4NoETerms`** is the
  same frame with the E-terms taken out.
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
- An `equinox` that is no finite date, `"Jnan"` or `"Binf"`, raises `ValueError`, `Equinox
  'Jnan' is not a finite date`, in every frame that takes one, as `Time` refuses such a date.
  AstroPy takes it and gives a position of NaN.
- FK4's `obstime` defaults to the equinox the frame was made with, not the one it takes from
  the coordinate.

## Frames centred on the Sun or the Earth

Six frames have a time of observation, `obstime`, J2000 TT unless given, and all but HCRS an
equinox, J2000 unless given. A frame given neither takes the coordinate's when the coordinate
carries one, as AstroPy's `SkyCoord` merges them:

- **`HCRS(obstime=None)`**, ICRS's axes with the origin at the Sun's centre, with `ra` and
  `dec`. **`HeliocentricMeanEcliptic`** and **`HeliocentricTrueEcliptic`**`(equinox, obstime)`
  are the same turned onto the ecliptic of the equinox, with `lon` and `lat`, the true one with
  nutation. The Sun's place is AstroPy's built-in ephemeris, ERFA's `epv00`, or the
  [JPL file](jpl-ephemeris.md) the settings file names.
- **`HeliocentricEclipticIAU76(obstime=None)`**, the ecliptic of J2000 seen from the Sun, by the
  obliquity of the IAU 1976 system, the axes in which JPL Horizons and the Minor Planet Center
  give orbits. It has no equinox to choose.
- **`GeocentricMeanEcliptic`** and **`GeocentricTrueEcliptic`**`(equinox, obstime)`, the GCRS at
  `obstime`, seen from the Earth's centre, turned onto the ecliptic, with `lon` and `lat`.
- **`PrecessedGeocentric(equinox, obstime)`**, the GCRS turned onto the mean equator of the
  equinox, with `ra` and `dec`. A position [`get_body`](sky-bodies.md) found from a place keeps
  that observer, as it does into GCRS.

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
them; a direction stops the program with `a direction cannot move to or from the Sun's centre:
give it a distance`, where AstroPy raises `UnitsError`. GCRS and the geocentric frames reach
HCRS directly, as AstroPy's do, so a direction can go that way. The steps are AstroPy's: ICRS
to a heliocentric frame turns the vector and then adds the barycentre's offset from the Sun,
turned too; two frames of one heliocentric kind combine their two steps through ICRS into one
before touching the position; a geocentric frame is the GCRS at its time, turned. Along a path,
the frames between take the target's time of observation and, when it has one, its equinox, so
a coordinate in FK4 sent to a geocentric ecliptic goes through FK5 at that ecliptic's equinox,
one leaving a geocentric frame for a frame at another time goes through the GCRS at that time,
and one leaving ITRS goes through the CIRS at that time. A position with a distance travels as
its cartesian vector, which a transform keeps as AstroPy's frames do, so a chain of transforms
rounds where AstroPy's rounds.

## The Galactocentric frame

**`Galactocentric(galcen_coord, galcen_distance, z_sun, roll)`** gives x, y and z from the
centre of the Milky Way: x from the Sun's side toward the centre and beyond, y toward Galactic
longitude 90° and z toward the north Galactic pole. Its attributes say where the centre is and
where the Sun sits:

- `galcen_coord`, the centre's place on the sky, any `SkyCoord`, taken in ICRS; by default
  right ascension 266.4051° and declination −28.936175° (Reid and Brunthaler 2004).
- `galcen_distance`, the Sun's distance from the centre, in kpc; by default 8.122 kpc (GRAVITY
  2018).
- `z_sun`, the Sun's height above the Galactic plane, in pc; by default 20.8 pc (Bennett and
  Bovy 2019).
- `roll`, an extra turn about the x axis, in degrees; by default 0°.

The defaults are AstroPy 8's, its `"v4.0"` parameter set. AstroPy's Galactocentric frame holds
its defaults as if they were given, so a transform into one, by class, by name or by the
`galactocentric` property, always takes the frame's attributes and never ones a coordinate
carries from another Galactocentric frame; the property of a coordinate already in a
Galactocentric frame is the coordinate itself. A position there is read as `x`, `y` and `z`,
in parsecs, for one position and for many.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import Galactocentric, SkyCoord


def main() -> Raises[None, ValueError]:
    sirius = SkyCoord(ra=101.287155 * u.deg, dec=-16.716116 * u.deg, distance=2.64 * u.pc)
    centred = sirius.galactocentric
    print(f"{centred.x.value:.10f} {centred.y.value:.10f} {centred.z.value:.10f} pc")
    frame = Galactocentric(galcen_distance=8.0 * u.kpc, z_sun=25.0 * u.pc)
    there = sirius.transform_to(frame)
    print(f"{there.x.value:.10f} {there.y.value:.10f} {there.z.value:.10f}")
    back = centred.icrs
    print(f"{back.ra.degree:.10f} {back.dec.degree:.10f} {back.distance.value:.10f} pc")
```

It prints AstroPy 8.0.3's values, here to ten decimal places; the tests below check every
bit:

```text
-8123.7455697448 -1.9147097452 20.3965388349 pc
-8001.7333683202 -1.9147097452 24.5975385223
101.2871550000 -16.7161160000 2.6400000000 pc
```

The steps are AstroPy's `get_matrix_vectors`: the ICRS axes turned to point x at the centre,
rolled to put z on the Galactic pole, and tilted by the Sun's height, then the Sun's offset
from the centre taken away; the way out turns back and adds the offset turned back; and between
two Galactocentric frames the two steps through ICRS become one matrix and one offset. The
frame moves the origin, so only a position with a distance can reach or leave it: a direction
stops the program with `a direction cannot move to or from the Galactic centre: give it a
distance`, where AstroPy raises `ConvertError`. A `galcen_distance` below `z_sun`, zero
included, has no tilt, so x and z are NaN and y is not, as in AstroPy.

## At rest among the stars

The Sun moves through the stars around it at about 20 km/s. Radio astronomers give the velocity of
a cloud with that taken out, in the *local standard of rest*, the frame in which the stars near the
Sun are at rest on average. AstroPy has a frame for each value of the Sun's velocity in use:

- **`LSRK()`**, the kinematic standard of radio astronomy: 20 km/s toward right ascension 18h and
  declination 30° of 1900 (Gordon 1975).
- **`LSRD()`**, the dynamical one: (9, 12, 7) km/s along the Galactic axes (Delhaye 1965).
- **`LSR()`**, the value of Schönrich et al. (2010): (11.1, 12.24, 7.25) km/s.
- **`GalacticLSR()`**, the same value with Galactic axes, so its angles are `l` and `b`.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import LSRK, SkyCoord


def main() -> Raises[None, ValueError]:
    star = SkyCoord(ra=269.452 * u.deg, dec=4.693 * u.deg, distance=1.828 * u.pc,
                    pm_ra_cosdec=-801.551 * u.mas / u.yr, pm_dec=10362.394 * u.mas / u.yr,
                    radial_velocity=-110.11 * u.km / u.s)
    rest = star.transform_to(LSRK())
    print(f"{rest.radial_velocity.value:.6f} {rest.pm_dec.value:.6f}")
    print(f"{star.galactic.pm_l_cosb.value:.6f} {star.galactic.pm_b.value:.6f}")
```

```text
-92.036064 11349.209728
8886.644339 5389.735226
```

The axes and origin of the first three are those of ICRS, and `GalacticLSR`'s are those of
`Galactic`, so a position keeps its angles and only its velocity changes. `star.lsrk`, `star.lsrd`,
`star.lsr` and `star.galacticlsr` are the same four, as properties. That takes all of a velocity: a
proper motion, a radial velocity and the distance that makes the first a speed. Give zeros for a
motion you leave out on purpose, `pm_ra_cosdec=0 * u.mas / u.yr`. A direction, or a proper motion or
a radial velocity alone, stops the program, where AstroPy raises `TypeError`. AstroPy's
`LSR(v_bary=...)`, another velocity of the Sun, is not built. A position with a distance and no
velocity goes in and comes out as it is.

## Validation

`tests/build/sky_frames.rs` runs a program that `tests/fixtures/sky_frames/generate.py` writes with
AstroPy 8.0.3 and a fixed seed, and compares its whole output with what AstroPy prints for the same
calls, digit for digit: four positions, with and without a distance, made in nine frames (ICRS, FK5
at J1975.5, Galactic, Supergalactic, the true ecliptic at J2010, FK4 at B1950, at B1975 and with an
`obstime`, and FK4NoETerms at B1925) and each transformed to twelve; transforms by name, the frame
properties and chains of them; arrays through FK4 at one time of observation and at one per
position; positions with a proper motion through the E-terms; and the errors. That is 599 lines.

`tests/build/sky_solar.rs` does the same for the frames centred on the Sun or the Earth with
`tests/fixtures/sky_solar/generate.py`: four positions, with and without a distance, made in
nine frames (ICRS, FK5, FK4 with an `obstime`, HCRS, both heliocentric and both geocentric
ecliptics and `PrecessedGeocentric`) and each transformed to eighteen, among them GCRS, CIRS
and `AltAz`; transforms by name, the properties, and chains that carry the equinox and the time
of observation between frames; the Sun from `get_sun`, held in au (in the frames centred on
the Sun only its distance is checked to be under 1e-15 pc, since its direction there is rounding
noise); and arrays. That is 541 lines, and a test that a direction stops at a move of origin.

`tests/build/sky_chains.rs` does the same for chains of two or three transforms with
`tests/fixtures/sky_chains/generate.py`: 24 chains between every kind of frame, each frame's
attributes given or left out at random, for one position, for two, and for two at a time each,
some near the Earth, where a time or a place left behind on the way shows in the first digits.
Another 240 chains from other seeds matched when the test was written.

`tests/build/sky_centre.rs` does the same for Galactocentric with
`tests/fixtures/sky_centre/generate.py`: three positions made in six frames (ICRS, FK5,
Galactic, FK4 with an `obstime`, HCRS and the geocentric true ecliptic), each sent to four
Galactocentric frames, AstroPy's defaults and three with attributes given, among them a
distance given in pc, and brought back out to twelve frames, among them GCRS, CIRS and `AltAz`;
transforms by name and by property, between Galactocentric frames and through chains; the
frame's attributes; and arrays. That is 384 lines, with tests that a direction stops at the
Galactic centre and that a position cannot be made in Galactocentric.

`tests/build/sky_motion.rs` checks velocities with `tests/fixtures/sky_motion/astropy_lines.py`:
nine stars, among them Barnard's star, two within 1.1° of a pole and one at 8 kpc, one at a time
and as one coordinate, turned between the six fixed frames and at two equinoxes, taken into the
three standards of rest, between them and back. The 227 lines agree with AstroPy 8.0.3's to 1e-14
of the velocity. AstroPy's radial velocity picks up a rounding in the last digits from a turn;
here a turn leaves it as it was given.

## Coming

- Velocities carried into the frames centred on the Sun or the Earth.
- These six frames at many times at once, as `GCRS` can be: positions that carry different
  times of observation stop the program on the way into one.
- `obsgeoloc=` and `obsgeovel=` of `PrecessedGeocentric`, whose observer is the Earth's centre or
  that of a position from `get_body`.
- From ITRS into FK4 given another `obstime`, AstroPy steps through the CIRS at that time, which
  needs the Earth orientation table; here the step goes through the CIRS at the ITRS time, so
  the result can differ from AstroPy's in its last bits, about 10⁻¹³ degrees.
- Another `galcen_v_sun` than AstroPy's default, the Sun's velocity in the Galaxy, which moves only
  [velocities](sky-velocities.md).
- A coordinate made in Galactocentric by name, which stops the program; give `SkyCoord` x, y and z
  and `frame=Galactocentric()` instead.
- AstroPy's `galactocentric_frame_defaults`, which switches to the `"pre-v4.0"` parameter set.
- AstroPy's `CustomBarycentricEcliptic`, an ecliptic of an obliquity you give.

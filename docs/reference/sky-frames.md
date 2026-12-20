# More sky frames

Roadmap 4.2.4.9 adds four of AstroPy's fixed frames to [`SkyCoord`](sky-coordinates.md), each
with `transform_to` by object or by name, a property of the same name, and the same steps for
many positions:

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
    print(old.ra.degree, old.dec.degree)
    seen = FK4(equinox="B1975", obstime=Time("1980-01-01"))
    later = m31.transform_to(seen)
    print(later.ra.degree, later.dec.degree)
    print(m31.supergalactic.sgl.degree)
    true = m31.transform_to(BarycentricTrueEcliptic(equinox="J2025.5"))
    print(true.lon.degree, true.lat.degree)
    catalog = SkyCoord(ra=10.0 * u.deg, dec=40.0 * u.deg, frame="fk4")
    print(catalog.icrs.ra.degree, catalog.icrs.dec.degree)
```

It prints AstroPy 8.0.3's values, to the last bit:

```text
10.00039602628786 40.994925422631525
10.341950568828736 41.13195090869838
336.1929717507474
28.204327617123806 33.35042103368333
10.682800242243749 40.2738269232856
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

## Not built yet

- Velocities carried through FK4's E-terms, as through every other transform.
- AstroPy's other frames: HCRS, the geocentric and heliocentric ecliptics, PrecessedGeocentric
  and Galactocentric come next in roadmap 4.2.4.9; Galactic LSR, TEME and the rest after.

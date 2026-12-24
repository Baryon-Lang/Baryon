# Faster transforms at many times

A transform into `GCRS`, `CIRS`, `ITRS`, `AltAz` or `HADec` needs the Earth's place and orientation
at the time of the observation. When every position has its own time, as a photon list or a long
light curve does, working those out for each row is nearly all of the cost. `ErfaAstromInterpolator`
works them out every few minutes instead and takes values on the straight line between for the times
in between, as AstroPy's class of that name does (roadmap 4.2.4.6):

```python
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, EarthLocation, SkyCoord
from astrobaryon.coordinates.erfa_astrom import ErfaAstromInterpolator
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    n = 10_000  # events in one night, each a photon from its own direction and time
    step = Array.arange(0.0, f64(n), 1.0) / f64(n)
    ra = (83.0 + 1.2 * step) * u.deg
    dec = (21.5 + step) * u.deg
    times = Time(2460736.0 + 0.0 * step, 0.2 * step - 0.7, format="jd", scale="utc")
    site = EarthLocation.from_geodetic(-17.89 * u.deg, 28.76 * u.deg, 2200.0 * u.m)
    frame = AltAz(obstime=times, location=site)
    events = SkyCoord(ra=ra, dec=dec)

    fast = events.transform_to(frame, erfa_astrom=ErfaAstromInterpolator(300 * u.s))
    exact = events.transform_to(frame)
    print(fast.alt.degree[n - 1], exact.alt.degree[n - 1])
    apart = abs(fast.alt.degree - exact.alt.degree).max() * 3.6e9
    print("largest change in altitude, microarcseconds:", round(apart, 3))
```

It prints what AstroPy 8.0.3 prints for the same calls:

```text
39.07563055255699 39.07563055255712
largest change in altitude, microarcseconds: 0.051
```

- **`transform_to(frame, erfa_astrom=by)`** takes the interpolator, for one position or many,
  and a frame class or one of the frame names. Without the argument a transform is exact.
- **`ErfaAstromInterpolator(time_resolution)`** is in `astrobaryon.coordinates.erfa_astrom`. A
  shorter time is more accurate and slower; 300 s is AstroPy's own example. It raises
  `ValueError` unless the time is positive and finite. Its `mjd_resolution` is the time in days.
- **The result is an ordinary `SkyCoord`** in the frame the program made, so a later transform
  without the argument is exact.
- **`separation`, `match_to_catalog_sky` and the shorthand properties take no interpolator.**
  Transform with the argument first, then call them on the result.

## When not to use it

The Earth's path around the Sun is filled in with straight lines, and over 300 s the line misses
the curve by up to about 67 m. For a star that is nothing. For something close it is a wrong
direction, and nothing warns of it, in AstroPy or here. The largest change against the exact
transform, at 300 s, 20,000 times in one day, for a position held in ICRS or in `GCRS`:

| Distance | From ICRS into `AltAz` | From `GCRS` into `AltAz` |
| --- | --- | --- |
| 500 km, a low satellite | **28 arcseconds** | 40 microarcseconds |
| 36,000 km, a geostationary satellite | 0.39 arcseconds | 0.7 microarcseconds |
| 384,400 km, the Moon | 0.037 arcseconds | 0.07 microarcseconds |
| 0.1 au | 0.00094 arcseconds | 0.05 microarcseconds |
| 1 au | 94 microarcseconds | not measured |
| 30 au | 3 microarcseconds | not measured |
| 1 parsec and beyond, or no distance | 0.05 microarcseconds | not measured |

**Do not interpolate a satellite held in ICRS**, and leave the argument out for the Moon where a
few hundredths of an arcsecond matter. Into `CIRS` and `ITRS` the figures are those of `AltAz`;
into `GCRS` they are the same from the Moon outwards and smaller nearer, 2.1 arcseconds at
500 km. Over a year of random times stars move by at most 0.06 microarcseconds in altitude and
on the sky. The azimuth's own number can change by more, up to 4 microarcseconds near the
zenith, where a small step on the sky is a large step in azimuth.

## Which transforms it reaches

| Transform | With `erfa_astrom=` |
| --- | --- |
| ICRS, FK5, FK4, Galactic, Supergalactic, the barycentric ecliptics or Galactocentric into `GCRS`, `CIRS`, `ITRS`, `AltAz` or `HADec`, and back | Interpolated |
| Between any two of `GCRS`, `AltAz` and `HADec`; one of the five frames to the same frame at other times | Interpolated |
| Between two fixed frames, such as FK5 to Galactic, or into `HCRS` and the heliocentric ecliptics from a fixed frame | Exact: there is nothing to interpolate, and AstroPy's bits are the same |
| The other pairs of the five frames, such as `AltAz` to `CIRS`; one of the five to or from `HCRS` or a heliocentric ecliptic | `ValueError`: go through ICRS, with the argument on each step |
| Into or out of the geocentric ecliptics and `PrecessedGeocentric` | `ValueError`: leave the argument out |

The error names the two frames: `erfa_astrom cannot interpolate altaz to cirs: transform to icrs
first, or leave it out for the exact transform`. AstroPy interpolates those paths; raising is
better than returning an exact result that is slower than the program expects.

## For AstroPy users

| AstroPy | AstroBaryon |
| --- | --- |
| `with erfa_astrom.set(ErfaAstromInterpolator(300 * u.s)):` around the transforms | `erfa_astrom=ErfaAstromInterpolator(300 * u.s)` on each `transform_to` |
| `separation` and matching inside the block interpolate too | Transform first, then call them |
| A resolution below 10 microseconds warns | No warning |

Baryon has no setting that changes what other calls do, so the call that is approximate says so
on its own line (the chief designer, 2026-12-23).

## Validation

`tests/build/sky_interpolated.rs` runs stars, positions with a distance and the Moon into and out
of every frame above, at a time each and at one time, at two resolutions, beside AstroPy's
interpolator, with `tests/fixtures/sky_interpolated/generate.py`: 1,165 lines, every digit
AstroPy's. In random tests with times in UTC, TT and TAI every digit agreed too, apart from two
cases:

- **A resolution of an hour or more**, where a gap between support times crosses midnight. The
  polar motion there is each row's own here and interpolated in AstroPy: 2 × 10⁻⁹ degrees apart
  at 7,000 s and 10⁻⁶ degrees at 3 days, with the value here nearer the exact one.
- **Times given in UT1**, up to 2 × 10⁻¹⁰ degrees apart. AstroPy counts its support times in the
  scale of the times it is given; for UT1 they are counted in UTC here, up to 0.9 s away, because
  UT1's TT and TDB would need the Earth orientation table again. Neither is nearer the exact
  transform: at 4,000 random positions and times, both are at most 1.5 × 10⁻¹¹ degrees from it at
  300 s, and 9 × 10⁻⁹ degrees at 7,000 s.

## Cost

For 200,000 rows at 200,000 times in one night, into `AltAz` with refraction, at 300 s, on a
2.3 GHz Xeon with `baryon build --release`:

| | 4 cores | One core |
| --- | --- | --- |
| Interpolated | 0.08 to 0.13 s | 0.24 to 0.38 s |
| AstroPy 8.0.3, interpolated | 0.15 to 0.27 s | the same: it uses one core |
| Exact | 4.3 to 5.0 s | 16 to 21 s |
| AstroPy 8.0.3, exact | 12 to 16 s | the same |

On one core AstroPy's interpolated transform is about 1.5 times as fast as Baryon's; on four
Baryon's is about twice as fast.

The cost is one Earth position and orientation per support time near a row, then one straight
line and one transform per row, in parallel. Rows spread over years at a short resolution have
almost as many support times as rows, and gain little.

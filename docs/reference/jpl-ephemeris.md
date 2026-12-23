# JPL ephemeris files

AstroBaryon can take the positions of the Sun, the Moon, the Earth and the planets from a JPL
ephemeris file that you name, in place of ERFA's built-in series (roadmap 4.2.4.7). This page
says what the reader does, what it gives, where it differs from AstroPy, and what it costs.

An **ephemeris** is a table of where the bodies of the solar system are over time. ERFA's
built-in series, `epv00`, which AstroPy uses by default and AstroBaryon too, places the Earth to
within 4.6 km between 1900 and 2100. JPL's **development ephemerides** (DE440, DE421 and their
kin) are fitted to radar, laser and spacecraft ranging and place it to within metres. They come
as **SPK files**, a NASA SPICE format: each **segment** gives one body's position relative to
another as a Chebyshev polynomial for each interval of a few days.

## Using a JPL file

The chief designer chose the form on 2026-12-10 (card 159). A line in
[AstroBaryon's settings file](astrobaryon-settings.md) names the file for every frame, as
AstroPy's `solar_system_ephemeris.set(path)` does at the top of a script:

```ini
[coordinates]
solar_system_ephemeris = /data/ephemerides/de440s.bsp
```

With that line, every `GCRS`, `CIRS`, `ITRS` and `AltAz` frame takes the Earth's barycentric
position and velocity and its heliocentric position from the file, where AstroPy's
`prepare_earth_position_vel` takes them. So do the [geocentric
ecliptics and `PrecessedGeocentric`](sky-frames.md#frames-centred-on-the-sun-or-the-earth),
which turn the GCRS; `HCRS` and the heliocentric ecliptics take the Sun's place from the file,
and `get_body` takes the bodies from it. With no
line, or the value `builtin`, ERFA's built-in series is used, so results match AstroPy's
defaults to the bit. A frame reads the settings file when it is made, and then only the few
hundred bytes of the file its time needs, so nothing is kept between frames: Baryon has no
global mutable state ([rule 1](../../CONTRIBUTING.md#rule-1-modular-and-replaceable)).

`get_body` keeps AstroPy's `ephemeris=` argument for one call: `"builtin"` for ERFA's series,
or the path of a file. As in AstroPy, it sets where the body is; the GCRS frame the result is
in still takes the Earth from the settings file's ephemeris.

```python
moon = get_body("moon", when, pachon, table, ephemeris="de440s.bsp")
```

A body from a file has its distance in km, as AstroPy holds it, where one from ERFA's series
has it in au, and the Sun's place in `HCRS` is in km too; `distance` gives parsecs either way, and
the unit only decides the last bits of a transform, as it does in AstroPy. `get_sun` always uses ERFA's series, as AstroPy's does.

## Getting a file

AstroBaryon never downloads anything; you supply the file. NAIF publishes JPL's ephemerides at
<https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/>:

| File | Covers | Size | Note |
| --- | --- | --- | --- |
| `de440s.bsp` | 1849 to 2150 | 32 MB | AstroPy's `"de440s"`; the usual choice |
| `de440.bsp` | 1550 to 2650 | 114 MB | AstroPy's `"de440"` |
| `de432s.bsp` | 1950 to 2050 | 10 MB | AstroPy's `"de432s"` |
| `de421.bsp` | 1900 to 2050 | 17 MB | Older; also on PyPI in `skyfield-data` |

## Side by side with AstroPy

[`docs/examples/moon_from_jpl.byn`](../examples/moon_from_jpl.byn) puts the Moon over Cerro
Pachón from a file and from ERFA's series. The same program in AstroPy 8.0.3:

```python
import astropy.units as u
from astropy.coordinates import AltAz, EarthLocation, get_body
from astropy.time import Time

pachon = EarthLocation.from_geodetic(-70.73669 * u.deg, -30.24075 * u.deg, 2722.0 * u.m)
when = Time("2025-03-02 00:30:00")
sky = AltAz(obstime=when, location=pachon)
jpl = get_body("moon", when, pachon, ephemeris="ephemeris.bsp")
erfa = get_body("moon", when, pachon, ephemeris="builtin")
for name, moon in [("JPL file", jpl), ("built-in", erfa)]:
    seen = moon.transform_to(sky)
    print(name, seen.az.degree, seen.alt.degree, moon.distance.to(u.km))
print("apart, arcseconds:", jpl.separation(erfa).degree * 3600.0)
```

Both print, with the small test file as `ephemeris.bsp`:

```text
JPL file 274.46570413906835 -2.3962448776006435 362202.8984618599 km
built-in 274.46570400989157 -2.3962450063390137 362202.8965529722 km
apart, arcseconds: 0.0006562501375419682
```

The test file is a fit to ERFA's own series, so the two agree to a milliarcsecond; with a real
DE file they differ by up to the 4.6 km ERFA's series is good to.

## For AstroPy users

| AstroPy | AstroBaryon | Difference |
| --- | --- | --- |
| `solar_system_ephemeris.set(path)` | `solar_system_ephemeris = path` in `[coordinates]` of the settings file | Set for every program that reads the settings file, not by the program; no `with` block |
| `solar_system_ephemeris.set("de440s")`, `"jpl"`, a URL | The path of a file you downloaded | AstroBaryon never downloads anything; any value but `builtin` is a path |
| `get_body(body, time, location, ephemeris=...)` | The same, `table=` before `ephemeris=` | `"builtin"` or a path only, as above |
| `get_body_barycentric(body, time, ephemeris)`, `get_body_barycentric_posvel(...)` | The same | Always au and au a day, AstroPy's after `.to(u.au)`, where AstroPy gives km from a file ([Where a body is](sky-bodies.md#where-a-body-is-from-the-barycentre)) |
| jplephem's `OutOfRangeError`, `KeyError`, `FileNotFoundError` | `ValueError` with the same message, or Python's `[Errno 2] ...` text | A frame or `get_body` raises one error type |
| A transform raises for a time the file does not cover | Making `GCRS`, `CIRS`, `ITRS`, `AltAz` or a `SkyCoord` raises; a transform into `HCRS`, an ecliptic centred on the Sun or the Earth, or `PrecessedGeocentric`, or from a dated frame into `FK4(obstime=t)`, stops the program | `transform_to` those frames, and the property `c.hcrs`, raise no errors |
| Type 3 segments read, their velocities as km a day | Refused | AstroPy's reading is wrong by a factor of 86,400; DE files are all type 2 |

## Errors

A frame and `get_body` raise `ValueError` when the settings file names a file that cannot be
read (`[Errno 2] No such file or directory: 'de440s.bsp'`), that is not a little-endian SPK file,
that lacks the Earth's or the Sun's segments, or that does not cover the time, with `jplephem`'s
message: `segment only covers dates 2025-01-01 through 2026-01-04`. `get_body` raises it too for
a body the file does not hold.

`HCRS(obstime=t)` and the other frames of
[More sky frames](sky-frames.md#frames-centred-on-the-sun-or-the-earth) read the file only when
a coordinate moves into them, because a frame given no `obstime` takes the coordinate's. A
transform raises nothing, so there the same faults stop the program with
`the configured solar_system_ephemeris has no Sun at this obstime`. To find out first, make a
`GCRS(obstime=t)`, which raises `ValueError` with the reason.

## Validation

[`sky_ephemeris.rs`](../../crates/driver/tests/build/sky_ephemeris.rs) prints 409 lines of positions
through `GCRS`, `CIRS`, `ITRS` and `AltAz` and back, positions at a time each, the Sun and the
Moon from `get_body` with the settings file's file, a named file and ERFA's series, and stars
and bodies between HCRS, the ecliptics centred on the Sun and the Earth, `PrecessedGeocentric`,
FK4 and Galactocentric, one at a time and in arrays, against
AstroPy 8.0.3 with `jplephem` 2.24 set to the same small file: every digit is the same on Linux.
Outside the tests, the same checks with JPL's DE421 for all eleven bodies AstroPy names, from
1975 to 2024 and into `AltAz`, gave AstroPy's digits too. Off Linux, the tests allow the
macOS libm bound the other sky tests use.

## The reader inside

The standard library's `astrobaryon_ephemeris.byn`, `astrobaryon_ephemeris_many.byn` and
`astrobaryon_ephemeris_earth.byn` hold the reader; no program imports them. `read_kernel(path)`
reads a file's segment summaries and every segment's coefficients into memory; `open_kernel(path)`
reads the summaries only, and each position then reads the one record it needs, which is what
the frames use. The functions below evaluate a kernel at a TDB time given as a two-part Julian
date, `tdb1 + tdb2`, as AstroPy's `Time` splits one.

| Function | Gives | AstroPy's counterpart |
| --- | --- | --- |
| `read_kernel(path)`, `open_kernel(path)` | a `Kernel` | `jplephem.spk.SPK.open(path)` |
| `find_segment(kernel, center, target)` | the index of the last segment between the two | `kernel[center, target]` |
| `segment_posvel(segment, tdb1, tdb2)` | position, km, and velocity, km a day | `compute_and_differentiate(tdb1, tdb2)` |
| `body_posvel(kernel, body, tdb1, tdb2)` | barycentric position, km, and velocity, km a day | `get_body_barycentric_posvel(body, time)` |
| `body_position(kernel, body, tdb1, tdb2)` | barycentric position, km | `get_body_barycentric(body, time)` |
| `earth_pv(kernel, tdb1, tdb2)` | the Earth's barycentric pv-vector, au and au a day, and heliocentric position, au | `prepare_earth_position_vel(time)` |
| `body_posvel_many`, `earth_pv_many` | the same for arrays of times, in a `prange` loop | the same on an array `Time` |
| `configured_ephemeris()`, `earth_values(ephemeris, tdb1, tdb2)` | the settings file's file, opened, and the Earth's values from it or from `epv00` | `solar_system_ephemeris.get()`, `prepare_earth_position_vel(time)` |

`body` is one of AstroPy's names: `"sun"`, `"mercury"`, `"venus"`, `"earth"`, `"moon"`,
`"earth-moon-barycenter"`, `"mars"`, `"jupiter"`, `"saturn"`, `"uranus"`, `"neptune"` and
`"pluto"`, in any case. The reader raises `OSError` for a file it cannot read, `ValueError` for
one that is damaged or not a little-endian SPK file or a segment of another type than 2,
`KeyError` for a body AstroPy does not name or a segment the file lacks, and `OutOfRangeError`
outside a segment, a time of NaN or infinity included.

## Limits

- **Bit for bit.** Every value has the bits `jplephem` 2.24 and AstroPy 8.0.3 give for the same
  file and time on the same machine: the time is split into an interval and an offset with
  NumPy's `divmod`, Clenshaw's recurrence runs in `jplephem`'s order, a body's segments are added
  to zero in AstroPy's order, and km become au, parsecs and seconds by AstroPy's factors.
- **A little past the end.** As in `jplephem`, a time up to one interval past a segment's last
  moment is evaluated from its last interval rather than refused.
- **Type 2 segments only.** Every DE file is type 2; another type raises `ValueError`.
- **Little-endian files only.** NAIF's own files are all little-endian; a big-endian one raises
  `ValueError`. NAIF's `bingo` tool converts one.

## Cost

Release builds on a 4-core Linux machine. Making a frame at a new time and moving one position
with a distance into it, the best of three runs over the small 2025 kernel the tests use, both
libraries on the same machine:

| Frame | ERFA's series: AstroBaryon | AstroPy 8.0.3 | A JPL file: AstroBaryon | AstroPy 8.0.3 |
| --- | --- | --- | --- | --- |
| `GCRS` | 105 µs | 2.4 ms | 61 µs | 3.5 ms |
| `CIRS` | 224 µs | 3.4 ms | 176 µs | 4.6 ms |
| `HCRS` | 183 µs | 1.4 ms | 84 µs | 1.7 ms |

Reading the real DE421, measured earlier on a faster machine:

| Operation | AstroBaryon | AstroPy 8.0.3 |
| --- | --- | --- |
| Read DE421 whole with `read_kernel` | 8 to 16 ms | — |
| The Earth's values from DE421, per time, one core | 1.2 µs | 2.0 µs; 31 µs with `epv00` |

A frame with a file is the faster one: it reads the settings file and a few records of the file,
which costs less than the `epv00` it replaces. The small kernel the tests use is described in the
[fixtures' README](../../crates/driver/tests/fixtures/jpl_ephemeris/README.md).

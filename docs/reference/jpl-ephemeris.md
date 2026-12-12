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

## Status

The reader is in the standard library, in `astrobaryon_ephemeris.byn` and
`astrobaryon_ephemeris_many.byn`, and is tested to the bit against AstroPy and `jplephem`. No
program can import it yet. It becomes reachable through `astrobaryon.coordinates` once the sky
coordinate engine (roadmap 4.2.4.2) is on `main`, in the form the chief designer chose on
2026-12-10 (card 159):

- A line in AstroBaryon's settings file (roadmap 4.2.13.1) names the file for every transform,
  as AstroPy's `solar_system_ephemeris.set(path)` does at the top of a script:

  ```ini
  [coordinates]
  solar_system_ephemeris = /data/ephemerides/de440s.bsp
  ```

- `get_body`, `get_body_barycentric` and `get_body_barycentric_posvel` keep AstroPy's
  `ephemeris=` argument, for one call.
- With no line and no argument, ERFA's built-in series is used, so results match AstroPy's
  defaults to the bit.

AstroPy's global setter cannot be copied as it is: Baryon has no global mutable state
([rule 1](../../CONTRIBUTING.md#rule-1-modular-and-replaceable)).

## Getting a file

AstroBaryon never downloads anything; you supply the file. NAIF publishes JPL's ephemerides at
<https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/>:

| File | Covers | Size | Note |
| --- | --- | --- | --- |
| `de440s.bsp` | 1849 to 2150 | 32 MB | AstroPy's `"de440s"`; the usual choice |
| `de440.bsp` | 1550 to 2650 | 114 MB | AstroPy's `"de440"` |
| `de432s.bsp` | 1950 to 2050 | 10 MB | AstroPy's `"de432s"` |
| `de421.bsp` | 1900 to 2050 | 17 MB | Older; also on PyPI in `skyfield-data` |

## What the reader gives

`read_kernel(path)` reads a file's segment summaries and the coefficients of every segment into
memory and gives a `Kernel`. The functions below then evaluate it at a TDB time given as a
two-part Julian date, `tdb1 + tdb2`, as AstroPy's `Time` splits one.

| Function | Gives | AstroPy's counterpart |
| --- | --- | --- |
| `read_kernel(path)` | a `Kernel` | `jplephem.spk.SPK.open(path)` |
| `find_segment(kernel, center, target)` | the index of the last segment between the two | `kernel[center, target]` |
| `segment_posvel(segment, tdb1, tdb2)` | position, km, and velocity, km a day | `compute_and_differentiate(tdb1, tdb2)` |
| `body_posvel(kernel, body, tdb1, tdb2)` | barycentric position, km, and velocity, km a day | `get_body_barycentric_posvel(body, time)` |
| `body_position(kernel, body, tdb1, tdb2)` | barycentric position, km | `get_body_barycentric(body, time)` |
| `earth_pv(kernel, tdb1, tdb2)` | the Earth's barycentric pv-vector, au and au a day, and heliocentric position, au | `prepare_earth_position_vel(time)` |
| `body_posvel_many`, `earth_pv_many` | the same for arrays of times, in a `prange` loop | the same on an array `Time` |

`body` is one of AstroPy's names: `"sun"`, `"mercury"`, `"venus"`, `"earth"`, `"moon"`,
`"earth-moon-barycenter"`, `"mars"`, `"jupiter"`, `"saturn"`, `"uranus"`, `"neptune"` and
`"pluto"`, in any case. `earth_pv` gives the two values ERFA's `apcs` and `apco` take; with the
built-in ephemeris they come from `epv00` instead.

Library code, and the tests, call it this way today:

```python
from astrobaryon_ephemeris import OutOfRangeError, body_posvel, earth_pv, read_kernel


def main() -> Raises[None, OSError | ValueError | KeyError | OutOfRangeError]:
    kernel = read_kernel("de440s.bsp")
    earth = body_posvel(kernel, "earth", 2460800.5, 0.25)
    print(earth[0, 0])  # the Earth's barycentric x, km
    barycentric, heliocentric = earth_pv(kernel, 2460800.5, 0.25)
    print(heliocentric[0])  # the Earth's heliocentric x, au
```

## Errors

| Error | When |
| --- | --- |
| `OSError` | The file cannot be read, or is cut short |
| `ValueError` | The file is not an SPK file (`file starts with '...', not "NAIF/DAF" or "DAF/"`), was damaged by a transfer in text mode (`this SPK file has been damaged`), is big-endian, or a segment's trailer does not fit its length; or a segment to evaluate is not of type 2 |
| `KeyError` | A body AstroPy does not name, or a segment the file lacks, as `(0, 4)` |
| `OutOfRangeError` | A time outside a segment, with `jplephem`'s message: `segment only covers dates 2025-01-01 through 2026-01-04` |

## Limits and differences from AstroPy

- **Bit for bit.** Every value has the bits `jplephem` 2.24 and AstroPy 8.0.3 give for the same
  file and time on the same machine: the time is split into an interval and an offset with
  NumPy's `divmod`, Clenshaw's recurrence runs in `jplephem`'s order, a body's segments are added
  to zero in AstroPy's order, and km become au by AstroPy's one factor.
- **A little past the end.** As in `jplephem`, a time up to one interval past a segment's last
  moment is evaluated from its last interval rather than refused.
- **Type 2 segments only.** Every DE file is type 2. A segment of another type is listed but
  raises `ValueError` when evaluated. AstroPy also evaluates type 3 segments, but takes their
  velocities, which SPK gives in km a second, as km a day; AstroBaryon will read type 3 with the
  right unit when it adds it.
- **Little-endian files only.** NAIF's own files are all little-endian; a big-endian one raises
  `ValueError`. NAIF's `bingo` tool converts one.
- **Read into memory.** `jplephem` maps the file and reads pages as they are needed; the reader
  loads every segment when it opens the file, so a file costs its size in memory: 32 MB for
  DE440s.

## Cost

Measured with a release build on a 4-core Linux machine, with DE421:

| Operation | AstroBaryon | AstroPy 8.0.3 |
| --- | --- | --- |
| Read the file | 8 to 16 ms | — |
| The Earth's values for ERFA, per time, one core | 1.2 µs | 2.0 µs with the file; 31 µs with `epv00` |
| The same, 4 cores | 0.3 to 0.5 µs | — |

How it was checked, and the small kernel the tests use, are in the
[fixtures' README](../../crates/driver/tests/fixtures/jpl_ephemeris/README.md).

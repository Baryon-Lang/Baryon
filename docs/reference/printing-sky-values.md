# What sky positions, angles and times print

`print`, `str` and an f-string write a `SkyCoord`, an `Angle`, a `Time`, a `Distance` or an
`EarthLocation` as AstroPy writes it. This page shows the text of each, what a format such as
`{a:.2f}` does, and the few places where the text is not AstroPy's.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, Angle, Distance, EarthLocation, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    c = SkyCoord(ra=10.68458 * u.deg, dec=41.26917 * u.deg)
    print(c)
    print(c.galactic)
    print(c.ra, "|", c.dec, "|", f"{c.ra!r}")
    site = EarthLocation(lat=28.76 * u.deg, lon=-17.88 * u.deg, height=2400.0 * u.m)
    t = Time("2026-01-10 21:00:00")
    print(c.transform_to(AltAz(obstime=t, location=site)))
    print(t, "|", f"{t!r}")
    print(t + [0.0, 6.0] * u.hour)
    d = Distance(770.0 * u.kpc)
    print(d, "|", f"{d!r} | {d:.2f}")
    a = Angle(10.5 * u.deg)
    print(a, "|", f"{a} | {a:.3f}")
    print(SkyCoord(ra=[10.0, 20.5] * u.deg, dec=[41.0, -5.25] * u.deg))
```

prints, as the same program with AstroPy 8.0.3 does:

```text
<SkyCoord (ICRS): (ra, dec) in deg
    (10.68458, 41.26917)>
<SkyCoord (Galactic): (l, b) in deg
    (121.17424181, -21.57288557)>
10d41m04.488s | 41d16m09.012s | <Longitude 10.68458 deg>
<SkyCoord (AltAz: obstime=2026-01-10 21:00:00.000, location=(5327425.287335657, -1718658.0902140187, 3051764.020103815) m, pressure=0.0 hPa, temperature=0.0 deg_C, relative_humidity=0.0, obswl=1.0 micron): (az, alt) in deg
    (303.02309553, 57.87877203)>
2026-01-10 21:00:00.000 | <Time object: scale='utc' format='iso' value=2026-01-10 21:00:00.000>
['2026-01-10 21:00:00.000' '2026-01-11 03:00:00.000']
770.0 kpc | <Distance 770. kpc> | 770.00 kpc
10d30m00s | 10.5 deg | 10.500 deg
<SkyCoord (ICRS): (ra, dec) in deg
    [(10. , 41.  ), (20.5, -5.25)]>
```

## The text of each class

| Value | `print(x)` and `str(x)` | `{x!r}`, and `x` inside a list or a tuple |
| --- | --- | --- |
| `Angle`, `Longitude`, `Latitude` | Degrees or hours, minutes and seconds, `10d30m00s`, or `0.5 rad`, in the angle's own unit | `<Angle 10.5 deg>` |
| `Distance` | `770.0 kpc` | `<Distance 770. kpc>` |
| `Time` | The date in the time's format, `2026-01-10 21:00:00.000` | `<Time object: scale='utc' format='iso' value=2026-01-10 21:00:00.000>` |
| `TimeDelta` | `0.25`, in the interval's format | `<TimeDelta object: scale='None' format='jd' value=0.25>` |
| `EarthLocation` | `(5327425.287335657, -1718658.0902140187, 3051764.020103815) m` | `<EarthLocation (5327425.28733566, …) m>` |
| `SkyCoord` | The frame with its attributes, the names and units of the coordinates, their values, and the motion when there is one | The same |
| A frame by itself, `FK5(equinox="J1975")` or `AltAz(obstime=t, location=site)` | `<FK5 Frame (equinox=J1975.000)>`, the class and its attributes, those left out at AstroPy's defaults | The same |

- **Many values** print as NumPy lays out an array: eight digits at most, columns under one
  another, and the first three and last three of more than 1000 elements. `Time` shows three at
  each end of more than 1000 too. Only the elements shown are read, so printing a catalog costs
  what printing its ends does.
- **`f"{angle}"` is not what `print(angle)` writes**, in AstroPy and here: an f-string writes the
  number and its unit, `10.5 deg`, so that a format has something to act on.
- **`f"{angle:.3f}"`** and **`f"{distance:.3f}"`** format the number and add the unit. The formats
  taken are a sign, `+` or `-`, a width with or without a leading `0` or `>`, a precision up to 12, and the
  letters `f` and `e`. Any other stops the program with a message that names it: AstroPy raises
  for some of them and writes LaTeX for `latex`. Format `angle.deg` for the rest.
- **A `Time`, a `TimeDelta`, an `EarthLocation` and a `SkyCoord` take no format**, which is a
  compile error, where AstroPy raises. `t.iso` and `c.to_string("hmsdms", precision=2)` write them in
  other ways.

These come from each class's `__str__`, `__repr__` and `__format__`, which any class can define
([How a class prints](structs.md#how-a-class-prints-__str__-and-__repr__)).

## Where the text differs from AstroPy's

| AstroPy | AstroBaryon |
| --- | --- |
| `SkyCoord(..., distance=770 * u.kpc)` prints `(deg, deg, kpc)` and `770.` | Prints `(deg, deg, pc)` and `770000.`: a position holds its distance in parsecs |
| `EarthLocation` prints in the unit it was made in | Prints in metres |
| `Galactocentric` and an offset frame print with their attributes | Print with their name alone: a position keeps the turn they make, not the numbers it came from |
| A direction moved to `TETE`, a geocentric ecliptic frame or `PrecessedGeocentric` prints a third number, the distance `1.` without a unit | Prints its two angles |
| A `SkyCoord` whose velocity a transform cannot carry here prints `(pm_ra_cosdec, …)` | Prints no velocity, since it has none ([Velocities of stars](sky-velocities.md)) |
| A time in the format `datetime` within a leap second raises | Prints as `iso` does |
| An equinox given as a `Time` prints in that time's format, `FK5(equinox=Time(2442413.5, format="jd"))` as `2442413.5` | Prints as an epoch, `J1975.000`, when it is one, else as a date |

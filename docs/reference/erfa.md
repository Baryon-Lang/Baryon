# Fundamental astronomy: `erfa`

[What works and what is coming](status.md#fundamental-astronomy) says which parts of this chapter
the compiler builds into programs yet.

The standard module `erfa` is ERFA, the Essential Routines for Fundamental Astronomy, written in
Baryon. ERFA is the BSD-licensed fork of the International Astronomical Union's SOFA library,
the reference code for time scales, calendars, Earth rotation, precession and nutation, and the
change from catalog coordinates to where a telescope points. AstroPy calls it through `pyerfa`
for its time and coordinate work, and AstroBaryon builds on this module the same way (roadmap
3.31).

`erfa` keeps `pyerfa`'s names, argument order and result order ([decision
0039](../decisions/0039-astrobaryon-keeps-astropy-names.md)), so a `pyerfa` call ports by writing
`from erfa import ...` and leaving the call alone. The port follows ERFA 2.0.1 step for step, in
ERFA's order of operations. Every routine passes the test of the same name in ERFA's own
`t_erfa_c.c`, and the tests also run the main chains, from UTC to TT, precession-nutation, sidereal
time, the ephemerides, and catalog place to observed place and back, on random inputs: every result
is `pyerfa`'s to the last bit ([Accuracy](#accuracy)).

## A worked example

This program turns a UTC time into TT, then finds where Betelgeuse stands in the sky of an
observatory 3,000 m up on Hawaii, refraction included. `apco13`, `atciqz` and `atioq` are the
three steps of ERFA's `atco13`.

```python
from erfa import DD2R, ErfaError, apco13, atciqz, atioq, d2dtf, dtf2d, taitt, utctai


def main() -> Raises[None, ErfaError]:
    # 2025-01-15 08:00 UTC, at an observatory 3,000 m up at 19.8° N, 155.5° W.
    utc1, utc2 = dtf2d("UTC", 2025, 1, 15, 8, 0, 0.0)
    tai1, tai2 = utctai(utc1, utc2)
    tt1, tt2 = taitt(tai1, tai2)
    year, month, day, hmsf = d2dtf("TT", 3, tt1, tt2)
    clock = f"{hmsf[0]:02d}:{hmsf[1]:02d}:{hmsf[2]:02d}.{hmsf[3]:03d}"
    print(f"TT {year}-{month:02d}-{day:02d} {clock}")

    # Betelgeuse, ICRS right ascension and declination in radians.
    rc = 88.79293899 * DD2R
    dc = 7.407064 * DD2R
    astrom, eo = apco13(
        utc1, utc2, 0.0, -155.5 * DD2R, 19.8 * DD2R, 3000.0,
        0.0, 0.0, 700.0, 0.0, 0.5, 0.55,
    )
    ri, di = atciqz(rc, dc, astrom)
    aob, zob, hob, dob, rob = atioq(ri, di, astrom)
    print(f"azimuth {aob / DD2R:.6f} deg, zenith distance {zob / DD2R:.6f} deg")
```

It prints what `pyerfa.atco13` gives for the same inputs:

```text
TT 2025-01-15 08:01:09.184
azimuth 141.727773 deg, zenith distance 15.498717 deg
```

The arguments of `apco13` after the date are UT1 − UTC in seconds, the longitude and latitude
in radians, the height in metres, the polar motion `xp` and `yp`, the pressure in hPa, the
temperature in °C, the relative humidity and the wavelength in micrometres, as in `pyerfa`.
A pressure of 0 turns refraction off.

## Values and conventions

| ERFA type | In `erfa` |
| --- | --- |
| `double` | `f64`; angles in radians, dates as two-part Julian dates `d1 + d2` |
| `int` result | `int` |
| p-vector, `double[3]` | `Vec3`, which is `Fixed[f64, (3,)]` |
| r-matrix, `double[3][3]` | `Mat3`, which is `Fixed[f64, (3, 3)]`, row by row |
| pv-vector, `double[2][3]` | `PV`, which is `Fixed[f64, (2, 3)]`: the position in row 0, the velocity in row 1 |
| `eraASTROM` | `Astrom`, a `Copy` struct with `pyerfa`'s field names |
| the outputs | one value, or a tuple in `pyerfa`'s order |

`Fixed` arrays are values: a routine never changes its arguments, and a routine that ERFA gives
an in-out argument, such as `rx(phi, r)`, returns the new matrix. `d2tf` and `d2dtf` return
their hours, minutes, seconds and fraction as a tuple of four `int`s where `pyerfa` returns a
NumPy record. The constants `DPI`, `DAS2R`, `DJ00`, `DAU`, `WGS84` and the rest have `pyerfa`'s
names and values.

## Errors and warnings

Where ERFA returns a negative status, the routine raises `ErfaError` with `pyerfa`'s message,
word for word:

```text
ERFA function "dtf2d" yielded 1 of "bad hour"
```

Where ERFA returns a positive status, the routine returns its result and issues an
`ErfaWarning` with `pyerfa`'s message, through the [`warnings`](warnings.md) module, so a program
can hide it, record it or turn it into a panic as in Python:

```python
import warnings
from erfa import ErfaError, ErfaWarning, dat


def main() -> Raises[None, ErfaError]:
    print(dat(2040, 1, 1, 0.0))  # 37.0, with a warning on standard error
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", ErfaWarning)
        print(dat(2040, 1, 1, 0.0))  # 37.0, and nothing else
```

```text
ErfaWarning: ERFA function "dat" yielded 1 of "dubious year (Note 1)"
```

These are the warnings, by routine:

| Routine | Warning |
| --- | --- |
| `cal2jd` | `bad day (JD computed)` |
| `dat`, `d2dtf`, `utctai`, `taiutc`, `utcut1`, `ut1utc`, and the routines that take a UTC date, `apco13`, `apio13`, `atco13`, `atio13`, `atoc13` and `atoi13` | `dubious year`: the date is before 1960 or after 2028, past what the leap-second table covers, so the UTC offset is a guess |
| `dtf2d` | `dubious year`, or `time is after end of day`: a 60th second on a day with no leap second; `both of next two` when it is both |
| `epv00` | `warning: date outsidethe range 1900-2100 AD`, as `pyerfa` spells it: the series is less accurate there |
| `starpm`, `starpv`, `pmsafe` | `distance overridden`, `excessive velocity` or `solution didn't converge`, or more than one |
| `plan94` | `year outside 1000-3000`, or that Kepler's equation did not converge |
| `jdcalf` | `ndp not 0-9 (interpreted as 0)` |
| `af2a`, `tf2a`, `tf2d` | the first part out of range, such as `iamin outside range 0-59` |
| `tpxes`, `tpxev` | `star too far from axis`, `antistar on tangent plane` or `antistar too far from axis` |

**A loop warns once.** `pyerfa` warns once for an array, with the number of values that warned.
A `prange` loop that calls a routine does the same: the runtime adds the warnings up and shows
one when the loop ends, such as `yielded 512 of "dubious year (Note 1)"`. A plain `for` loop
issues one warning a call, of which Python's default action shows the first.

## The routines

The routines below are tranche 1 (roadmap 3.31.1): the ones AstroPy's time and coordinate code
calls for the AstroBaryon prototype, and every routine they call. Roadmap 3.31.2 ports the rest:
the gnomonic projections, the catalogue frames (Galactic, FK4, FK5 and Hipparcos), long-term
precession, the IAU 1976, 1980, 2000 and 2006 models with their Earth rotation, star places in
one call, the ecliptic routines, sexagesimal angles, `jdcalf`, `plan94` and the remaining vector
helpers, in [More of ERFA](erfa-further-routines.md).

| Family | Routines |
| --- | --- |
| Vectors and matrices | `anp`, `anpm`, `c2s`, `cp`, `cr`, `d2tf`, `ir`, `pdp`, `pm`, `pmp`, `pn`, `ppp`, `ppsp`, `pv2s`, `pvmpv`, `pvppv`, `pvu`, `pxp`, `rx`, `rxp`, `rxpv`, `rxr`, `ry`, `rz`, `s2c`, `s2pv`, `sepp`, `seps`, `sxp`, `tr`, `trxp`, `trxpv`, `zp` |
| Calendars | `cal2jd`, `jd2cal`, `epb`, `epb2jd`, `epj`, `epj2jd`, `dat`, `d2dtf`, `dtf2d` |
| Time scales | `fairhead` and `dtdb_with` (Baryon's own: `dtdb`'s table as an array, and `dtdb` on one), `taitt`, `tttai`, `taiut1`, `ut1tai`, `ttut1`, `ut1tt`, `tttdb`, `tdbtt`, `tttcg`, `tcgtt`, `tdbtcb`, `tcbtdb`, `utctai`, `taiutc`, `utcut1`, `ut1utc`, `dtdb` |
| Fundamental arguments | `fad03`, `fae03`, `faf03`, `faju03`, `fal03`, `falp03`, `fama03`, `fame03`, `faom03`, `fapa03`, `fasa03`, `faur03`, `fave03` |
| Precession and nutation | `nut00a`, `nut06a`, `obl06`, `obl80`, `pfw06`, `fw2m`, `pmat06`, `bp06`, `pnm06a`, `ecm06` |
| Earth rotation | `era00`, `gmst06`, `gst06`, `gst06a`, `bpn2xy`, `eors`, `s06`, `c2ixys`, `c2i06a`, `sp00`, `pom00`, `c2tcio` |
| Astrometry | `ab`, `ld`, `ldsun`, `refco`, `pvtob`, `ae2hd`, `apcs`, `apcg`, `apci`, `apci13`, `apco`, `apco13`, `apio`, `atciqz`, `aticq`, `atioq`, `atoiq` |
| Star motion | `starpv`, `pvstar`, `starpm`, `pmsafe`, `pmpx` |
| Ephemerides | `epv00`, `moon98` |
| Geodetic | `eform`, `gc2gd`, `gc2gde`, `gd2gc`, `gd2gce` |

## Accuracy

Every result is `pyerfa`'s to the last bit when `pyerfa` runs on
[correctly rounded functions](array-functions.md#correct-rounding), as Baryon does: the tests
compare them on random inputs with values `pyerfa` 2.0.1.5 computed so. Baryon never fuses a
multiply and an add unless the code calls `fma`. An ordinary `pyerfa` calls the system's `sin`,
`cos` and `atan2`, so its results can differ by a unit or two in the last place, for 0.1 to 1.5% of
calls by routine.

The tests allow no difference, on Linux or macOS.

## Limits

- **Scalars only.** Each routine takes one set of `f64`s. `pyerfa` broadcasts over NumPy arrays;
  in Baryon, call the routine in a loop, or a `prange` loop for a large array.
- **A fixed leap-second table.** `dat`, and every UTC routine through it, uses ERFA 2.0.1's
  table, whose last leap second is 2017-01-01. ERFA's `eraSetLeapSeconds` and `pyerfa`'s
  `leap_seconds` are not ported, since they change a table every caller shares; the Earth
  orientation data of roadmap 4.2.2.1 brings a newer table.
- **Dates far from a leap second need no calendar.** `utctai`, `taiutc`, `utcut1` and `ut1utc` find
  the count of leap seconds from the day number alone, unless a leap second is within a day (six for
  `ut1utc`), the date is before 1972 or after 2028. `utctai` takes 30 ns on one core of a 2.3 GHz
  Xeon and `taiutc` 70, a third of the time in 1.0.0, with the same bits (roadmap 4.2.18.77).
- **The tables are read in place.** `epv00`, `moon98`, `s06`, `xy06` and `dtdb` hold their
  coefficient tables, and `dat` its leap seconds, as list displays of ERFA's C literals, which the
  compiler keeps as constant data, the same bits as ERFA's, and no call copies them (roadmap 2.10).
  On one core of a 2.3 GHz Xeon, in a release build, `epv00` takes 23 µs and `dtdb`, whose 787 sines
  are computed eight at a time (roadmap 1.13.26), 3.9 µs, where in 0.4.2 they took 34 and 9.6.
  `nut00a` (and the routines that call it, such as `pnm06a`, `apco13` and `apci13`) still copies its
  two tables once a call, a microsecond or two for 17 000 whole numbers kept in 8 and 32 bits, and
  takes about as long as `pyerfa`'s for each element of an array (roadmap 4.2.4.13). `fairhead()`
  still gives `dtdb`'s table as an array and `dtdb_with(table, ...)` still takes one, for programs
  that use them; `dtdb` now costs the same.

## For AstroPy users

`import erfa` and the call stay as they are; drop `np.` arrays for `f64`s, and catch
`erfa.ErfaError` where `pyerfa` raised it. A program that reads `pyerfa`'s record fields, such as
`ihmsf['h']`, reads the tuple instead: `ihmsf[0]`.

ERFA is copyright (C) 2013-2021, NumFOCUS Foundation, derived with permission from the SOFA
library; its license is in [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md#erfa).

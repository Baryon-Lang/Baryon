# Hour angles and pointing directions

An equatorial mount points by hour angle and declination, and an altitude-azimuth mount by azimuth
and altitude. `HADec` is AstroPy's frame of the first, beside
[`AltAz`](sky-coordinates.md#seeing-a-position-from-the-ground) for the second, and `SkyCoord` makes
a position from either pair: where the telescope looked, or where a camera on the ground saw a
meteor (roadmap 4.2.18.7).

```python
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, EarthLocation, HADec, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)
    when = Time("2025-03-01 03:00:00")
    mount = HADec(obstime=when, location=site)
    sirius = SkyCoord(ra=101.287155 * u.deg, dec=-16.716116 * u.deg).transform_to(mount)
    print(sirius.ha.hour, sirius.dec.degree)

    horizon = AltAz(obstime=when, location=site)
    pointed = SkyCoord(az=120.0 * u.deg, alt=45.0 * u.deg, frame=horizon)
    print(pointed.icrs.ra.degree, pointed.icrs.dec.degree)
    print(pointed.separation(sirius).degree)

    flat = SkyCoord(ha=-1.5 * u.hourangle, dec=-30.0 * u.deg, frame=mount)
    print(flat.transform_to(horizon).alt.degree)
```

```text
2.1249974227970667 -16.74470558718044
187.15339042432322 -40.70719116173297
76.11806789997281
70.45909679468603
```

Sirius crossed the meridian 2.12 hours earlier. Its declination differs from the catalog's because
`HADec` measures from the Earth's pole of that night, not that of J2000.

## Hour angle and declination: `HADec`

- **`HADec(obstime=t, location=site)`** takes what `AltAz` takes: `table=`, an Earth orientation
  table read once, and the air, `pressure=`, `temperature=`, `relative_humidity=` and `obswl=`. A
  pressure above zero bends the light toward the zenith, which changes the hour angle and the
  declination both. With no pressure, the default, there is no refraction.
- **`c.ha`** is the hour angle, a `Longitude` from -12 to 12 hours: negative while the position is
  still to cross the meridian, east of it, and positive once it has, to the west. `c.ha.hour` is in
  hours and `c.ha.degree` in degrees. **`c.dec`** is the declination.
- **Every transform `AltAz` has, `HADec` has**: to and from every other frame, for one position or
  [many](sky-coordinate-arrays.md), at one time or a time each, and with
  [interpolated frames](sky-interpolation.md). The air and the place of either frame carry on into
  the other when the program gives that none, as AstroPy's do.

## A position from the angles of an instrument

| Call | Gives |
| --- | --- |
| `SkyCoord(az=a, alt=b, frame=AltAz(...))` | The position at an azimuth and altitude |
| `SkyCoord(ha=a, dec=b, frame=HADec(...))` | The position at an hour angle and declination |
| `SkyCoord(a, b, frame=frame)` | The same for either frame, the two angles in its order |

Each angle is a quantity in any unit of angle, `-1.5 * u.hourangle` or `20.0 * u.deg`, and
`distance=` places the position in space. With arrays of angles the result holds many positions,
and a frame made from a `Time` of many times pairs time `i` with position `i`: a night's log of
where the mount pointed becomes right ascensions and declinations in one line,
`SkyCoord(ha=has, dec=decs, frame=HADec(obstime=times, location=site)).icrs`.

A latitude past ±90°, a negative distance, arrays of two lengths and a count of times other than the
count of positions are each a `ValueError`. A name the frame does not have, `SkyCoord(az=..., ...,
frame=HADec(...))`, does not compile.

## For AstroPy users

Every number is AstroPy 8.0.3's to the last bit on Linux, but for the differences
[Positions on the sky](sky-coordinates.md#validation) lists, and these:

| AstroPy | Baryon |
| --- | --- |
| `HADec()` and `AltAz()` without a time or a place, filled in from the coordinate | `obstime` and `location` are required |
| `HADec(ha=..., dec=..., obstime=t, location=site)` holds data itself | `SkyCoord(ha=..., dec=..., frame=HADec(obstime=t, location=site))` |
| `pm_ha_cosdec`, `pm_dec` and `radial_velocity` in `HADec` | Positions only |
| `SkyCoord(ra=..., dec=..., frame=GCRS(...))`, `CIRS` and `ITRS` | Not built: make the position in ICRS and transform it |

## How it is checked

`crates/driver/tests/build/sky_hadec.rs` compares 624 lines with AstroPy 8.0.3's, digit for digit:
positions at four observatories at random times from 2000 to 2026, with and without refraction and a
distance, into `HADec` and from there into ICRS, Galactic coordinates, `AltAz`, `GCRS`, `CIRS`,
`ITRS` and `HADec` at another place and time, and back; separations and position angles; positions
made in both frames; and arrays at one time, at a time each and with interpolated frames. A
transform costs what it does into `AltAz`: a million positions took 0.22 s on four cores.

# Angles and places on Earth

The `astrobaryon.coordinates` module's `Angle`, `Longitude`, `Latitude` and `EarthLocation` are
AstroPy's, for the AstroBaryon prototype (roadmap 4.2.4.1). An angle is made from a number and
its unit, a quantity or sexagesimal text, and written back the way AstroPy writes it; a place on
Earth is converted between geodetic and geocentric coordinates through the ERFA port, and a
built-in list names ten observatories. Every result matches AstroPy 8 to the last digit: the
build test compares a program's whole output with what AstroPy prints for the same calls.

## Angles

```python
from astrobaryon import units as u
from astrobaryon.coordinates import Angle, Latitude, Longitude


def main() -> Raises[None, ValueError]:
    ra = Angle("0h42m44.35s")
    print(ra.degree)                                     # 10.684791666666664
    print(ra.to_string(unit="deg"))                      # 10d41m05.25s
    print(ra.to_string(sep=":", precision=1, pad=True))  # 00:42:44.3
    dec = Angle(41.269056 * u.deg)
    print(dec.to_string(alwayssign=True, precision=2))   # +41d16m08.60s
    print(Longitude(-10.0, "deg").degree)                # 350.0
    print(Latitude("-30:10:10.78", "deg").radian)        # -0.5265599205997797
    print(ra.hms.h, ra.hms.m, dec.dms.d, dec.dms.m)      # 0.0 42.0 41.0 16.0
    Latitude(91.0, "deg")                                # raises ValueError
```

- **`Angle(value, unit)`** is the angle `value` in `unit`: `u.deg`, `u.hourangle`, `u.rad`,
  `u.arcmin`, `u.arcsec`, `u.mas` or `u.uas`, or its name, `"deg"` or `"arcsec"`, `"degree"`,
  `"radian"`, `"arcminute"` and `"arcsecond"` among them. `u.hour` is read as the hour angle, as in
  AstroPy. The angle keeps its unit, as AstroPy does, so writing it back loses no digit, and one in
  a unit without degrees or hours is written as a number, `30 arcmin`. Another unit is a
  `ValueError`.
- **`Angle(quantity)`** takes a quantity in any of these units, `Angle(2.5 * u.hourangle)`, and
  keeps its unit ([Units of measure](units.md)).
- **`Angle(text, unit="")`** reads the text AstroPy's `Angle(text)` reads: a number, or degrees or
  hours with their minutes and seconds, written `10d41m05.25s`, `0h42m44.35s`, `10:41:05.25` or
  `10 41 05.25`, with an optional sign and, as the last character, an optional side of the sky, `E`,
  `W`, `N` or `S`, of which `W` and `S` are negative. A mark names the unit, `d`, `deg`, `degrees`
  or `°`, `h`, `hr`, `hours` or `ʰ`, and so does `rad`; otherwise `unit` does, and text with neither
  is the `ValueError` "No unit specified". Minutes or seconds alone, `5m`, `5'` or `5 arcmin`, `5s`
  or `5 arcsec`, and `mas` and `uas` name the unit too. Text that is no angle raises AstroPy's
  message, `Invalid character at col 2 parsing angle '10_20'` or `syntax error parsing angle
  '10d20h30s'`, `"nan"`, `"inf"` and a whole number with an exponent, `"1e3"`, among them; so do
  minutes and seconds past 60, and hours past 24 with minutes after them. Just 60 or 24 is read as
  written, with AstroPy's `IllegalMinuteWarning`, `IllegalSecondWarning` or `IllegalHourWarning`,
  all three in `astrobaryon.coordinates`. Units with other prefixes, `mrad` or `harcsec`, are not
  read, nor are digits of other scripts, such as `١`, which AstroPy takes in a plain number.
- **`degree`, `hour`, `hourangle` and `radian`** are properties, with AstroPy's short names
  `deg` and `rad` for the first and last: the angle in each unit,
  computed as AstroPy converts. An hour is 14.999999999999998 degrees in AstroPy's unit system,
  so `Angle(12.0, "hourangle").degree` is 179.99999999999997, as there.
- **`hms`, `dms` and `signed_dms`** are properties too: the angle's hours, minutes and seconds
  (`.h`, `.m`, `.s`), its degrees, minutes and seconds of arc (`.d`, `.m`, `.s`), and those with
  the sign apart (`.sign`, `.d`, `.m`, `.s`). In `hms` and `dms` every part carries the sign of a
  negative angle, so −0.27° has −0.0 degrees and −16 minutes. The parts also read by place,
  `ra.hms[0]`, but do not unpack: `h, m, s = ra.hms` does not build yet. The seconds are not
  rounded, 44.35000000000055 for the angle above, so write an angle with `to_string`.
- **`to_string(unit="", decimal=False, sep="fromunit", precision=None, alwayssign=False,
  pad=False, fields=3)`** writes the angle as AstroPy's `to_string` does, keyword for keyword:
  sexagesimal with `d`, `m` and `s` (or `h`, `m` and `s`) by default; `sep` gives other
  separators, one character for all fields or one each; `"dms"` and `"hms"` also pick the unit.
  `precision` rounds the seconds, carrying into the minutes and degrees; with `None` the
  seconds keep up to 8 digits, trailing zeros cut. `fields` writes 1, 2 or 3 fields, rounding
  the last. `decimal=True` and radians write a number, radians followed by ` rad`. A negative
  `precision` is Python's `ValueError`, `Format specifier missing precision`, wherever the
  seconds or a number are written. An infinite angle is `infd00m00s`, as in AstroPy.
- **`wrap_at(wrap_angle)`** gives the angle moved by whole turns into the 360° that end at
  `wrap_angle`, its start included: `Angle(370.0, "deg").wrap_at(Angle(180.0, "deg"))` is 10°.
  As in AstroPy, an infinite angle becomes NaN, a NaN angle stays NaN, and a NaN `wrap_angle`
  leaves the angle as it is. The wrap angle may be a quantity or a text: `a.wrap_at(180 * u.deg)`,
  `a.wrap_at("180d")`.
- **`Longitude`** is an angle kept wrapped at `wrap_angle`, 360° by default, made from the same
  arguments as an `Angle` and then `wrap_angle`: `Longitude(-10.0 * u.deg)` is 350°,
  `Longitude("-1h", "", Angle(180.0, "deg"))` is −1 hour. Text that ends in `N` or `S` is the
  `ValueError` "A Longitude angle cannot be created from a Latitude angle."
- **`Latitude`** is an angle from −90° to 90°, made from a number and its unit, text, or a
  quantity in degrees. One past either pole is a `ValueError` with AstroPy's message,
  `Latitude angle(s) must be within -90 deg <= angle <= 90 deg, got 91.0 deg`. NaN is allowed,
  as in AstroPy. Text that ends in `E` or `W` is a `ValueError` too.

### Reading in any unit

**`a.to(unit)`** is the angle as a quantity in any unit of angle, and **`a.to_value(unit)`** its
number: `apart.to(u.arcsec)`, `apart.to_value(u.mas)`. An interval of time, a `TimeDelta`, reads
the same way, `delay.to(u.min)`, and so does a `Distance`, `d.to(u.Mpc)`, one or many. This is one
rule for these classes of the library: each has a property **`quantity`**, in degrees, days or
parsecs, and `to` and `to_value` on the object are those of its `quantity`. The unit is written in
the call, as with a quantity's own `to` ([Units of measure](units.md)), since the compiler has to
know it. A class of your own does not get the rule: write `x.quantity.to(unit)`.

An angle's `to` differs from AstroPy's in what it prints, not in its number. AstroPy's gives an
angle again, `1d22m12.55238061s`; here it is a quantity, `1.3701534390589423 deg`, which multiplies
other quantities, `apart.to(u.rad) * distance`. For AstroPy's text, write
**`apart.to_string(unit=u.deg)`**.

**`arcmin`, `arcsec` and `mas`**, or `arcminute` and `arcsecond`, are the angle in those units as numbers.
**`<`, `<=`, `>` and `>=`** compare an angle with another or with a quantity, `apart < 1.0 *
u.arcsec`, and give one `bool` for each of many; so do `==` and `!=`. Two arrays compare
element by element.

**`a.is_within_bounds(lower, upper)`** is whether the angle, or every one of many, is at least
`lower` and less than `upper`: `lon.is_within_bounds(-180.0 * u.deg, 180.0 * u.deg)`. A bound is an
`Angle`, a quantity or text, `"180d"`, both of one kind, and one that is `None` or left out is not
checked.

### Arithmetic

```python
from astrobaryon import units as u
from astrobaryon.coordinates import Angle, SkyCoord


def main() -> Raises[None, ValueError]:
    a = SkyCoord(ra=10.0 * u.deg, dec=41.0 * u.deg)
    b = SkyCoord(ra=11.5 * u.deg, dec=40.0 * u.deg)
    print(b.ra - a.ra)                          # 1d30m00s
    print((a.dec + b.dec) / 2)                  # 40d30m00s
    print(a.dec + 90.0 * u.arcmin)              # 42d30m00s
    print(a.ra - Angle("2h"))                   # -20d00m00s
    print((b.ra - a.ra) / (0.5 * u.deg))        # 3.0
```

- **`a + b` and `a - b`** take two angles, or an angle and a quantity in any unit of angle, one or
  many: two arrays go element by element, and one value goes with each of many.
- **`a * x`, `x * a`, `a / x`, `-a` and `abs(a)`** take a plain number.
- **The result is an `Angle`** in the unit of the first angle, not wrapped and not checked, as in
  AstroPy: `Longitude(350.0, "deg") + 20.0 * u.deg` is 370°. Give it to `Longitude` to wrap it.
- **`a / b`** is how many times `b`, an `Angle` or a quantity, goes into `a`: a plain number.
- **A quantity on the left keeps its unit**, as in AstroPy: `2.0 * u.hourangle + a` is in hours.
  This is built for degrees, hours and radians; `3.0 * u.arcmin + a` is a compile error: write
  `a + 3.0 * u.arcmin`, which is in the unit of `a`.
- `a / b` of two units, 15° by 1 hour, is 1, where AstroPy gives `15.0 deg / hourangle`. For any
  other sum, such as an angle by a time, use `a.quantity`.
- A `Longitude` and a `Latitude` do not add: put one in an `Angle` first, `Angle(c.ra) + c.dec`.

### Many angles

`Angle`, `Longitude` and `Latitude` hold an array as readily as one value, `Angle[Array[f64, 1]]`
([decision 0084](../decisions/0084-one-time-or-many.md)): `Angle(values, "deg")` from an array or a
list and a unit, `Angle([1, 2, 3], u.deg)`, or `Angle(values * u.deg)` from a quantity in degrees,
hour angle or radians, the numbers copied. A list or a table's column of texts, `Angle(["10d30m",
"2h"])`, is read text by text and held in `unit`, or in the first one's unit when none is given.
Another `Angle` makes one too, `Longitude(Angle("-10d"))` or `Latitude(angles)`. `degree`, `hour`,
`hourangle`, `radian`, `deg` and `rad` give an array, and `hms`, `dms` and `signed_dms` an array of
each part, read by name. `Longitude` wraps each element as AstroPy wraps an array: when any element
is out of range, every element goes through the arithmetic, so a −0.0 that would have stayed alone
becomes 0.0. `Latitude` checks every element and raises AstroPy's message, which lists the values
for fewer than five and gives their range otherwise: `Latitude angle(s) must be within -90 deg <=
angle <= 90 deg, got 10.0 deg <= angle <= 189.4 deg`. `a[2]` is one of them, and `a[1:3]`, `a[mask]`
and `a[order]` the chosen ones, copied. `a.shape`, `a.size`, `a.ndim` and `a.isscalar` are those of
the array. `a.max()` and `a.min()` are the largest and smallest, and `a.argmax()` and `a.argmin()`
their places: `times[altaz.alt.argmax()]` is when a star stands highest. `a.mean()` is the mean of
the numbers, as AstroPy's is, so of 359° and 1° it is 180°: use it away from a longitude's end.
`wrap_at` wraps each, and `to_string`, with the same keywords, gives a `list[str]`, a text for each:
0.5 µs for one on one core of a 2.3 GHz Xeon, and from 512 on every core writes a share.

## Sines and cosines

`sin`, `cos` and `tan` of `math` take an `Angle`, a `Longitude` or a `Latitude`, one or many, in
whatever unit it is held, and give a number or an array of them, as NumPy's do for AstroPy's angles:

```python
from math import cos, sin

from astrobaryon import units as u
from astrobaryon.coordinates import Angle, SkyCoord


def main() -> Raises[None, ValueError]:
    star = SkyCoord("18h36m56.3s", "+38d47m01s")
    latitude = Angle("19d49m35s")
    hour_angle = Angle(2.5 * u.hourangle)
    across = cos(latitude) * cos(star.dec) * cos(hour_angle)
    print(sin(latitude) * sin(star.dec) + across)            # 0.7942251130180534
    print(sin(Angle(30.0 * u.deg)))                          # 0.49999999999999994
```

The first line is the sine of the star's altitude. The other functions of `math` take the number:
`sqrt(a.degree)`.

## Distances

```python
from astrobaryon import units as u
from astrobaryon.coordinates import Distance, SkyCoord


def main() -> Raises[None, ValueError]:
    sirius = Distance(parallax=379.21 * u.mas)
    print(sirius.pc, sirius.lyr)                  # 2.637061258933045 8.600943480307569
    andromeda = Distance(distmod=24.47)
    print(andromeda.value, andromeda.unit)        # 783.429642766212 kpc
    print(Distance(z=0.23).Mpc)                   # 1184.0165756581823
    star = SkyCoord(ra=101.287 * u.deg, dec=-16.716 * u.deg, distance=sirius)
```

- **`Distance(value, unit)`** is a distance in `"pc"`, `"kpc"`, `"Mpc"`, `"Gpc"`, `"lyr"`, `"AU"`,
  `"solRad"`, `"km"`, `"m"` or `"cm"`. **`Distance(quantity)`** takes a length in one of the first
  three, light years, au, kilometres or metres, `Distance(4.25 * u.lyr)`; convert another first. It
  keeps the unit it was made in, as AstroPy does: `d.value` is the number and `d.unit` the
  unit's name. `unit=` converts it, `Distance(40.0 * u.pc, unit="kpc")`.
- **`Distance(parallax=p)`** takes a parallax in milliarcseconds or arcseconds,
  **`Distance(distmod=m)`** a distance modulus as a number or in `u.mag`, and **`Distance(z=z)`** a
  redshift, whose luminosity distance it is in `cosmology=`, `Planck18()` unless given.
- **`d.pc`, `d.kpc`, `d.Mpc`, `d.Gpc`, `d.lyr`, `d.AU`** (or `d.au`)**, `d.km` and `d.m`** are the
  number in each unit. **`d.distmod`** is the distance modulus, a quantity in `u.mag`, and
  **`d.z`** the redshift in the Planck 2018 cosmology; `d.compute_z(cosmology)` takes another, and
  `d.compute_z()` is `d.z`, one or many.
  **`d.parallax`** is the parallax, a quantity in `u.mas`, and [`d.to(u.km)`](#reading-in-any-unit)
  the distance in any unit of length.
- A negative distance or parallax is a `ValueError`, with AstroPy's message, unless the call says
  `allow_negative=True`; a negative parallax then gives NaN.
- Each form takes an array for many distances, `Distance([1.0, 2.0], u.kpc)` a list of numbers too.
  `d[i]` is one of them, and `d[1:3]`, `d[mask]` and `d[order]` the chosen ones, copied.
- **`+`, `-`, `*`, `/`, `-d` and `abs(d)`** work as [an angle's do](#arithmetic), with lengths for
  angles: `d1 - d2` and `d + 3.0 * u.pc` are a `Distance` in the unit of the first, which may be
  negative, as in AstroPy, and `d1 / d2` a plain number. **`<`, `==`** and the rest compare a
  distance with another or with a quantity, `d < 100.0 * u.pc`. A quantity on the left of `+` or
  `-` is in `pc`, `kpc`, `Mpc`, `lyr`, `AU`, `km` or `m`, and the result too. For anything else, a
  speed among them, use `d.quantity`.
- `SkyCoord(ra=a, dec=b, distance=d)` takes a `Distance` with quantities in degrees.

## Places on Earth

```python
from astrobaryon import units as u
from astrobaryon.coordinates import EarthLocation


def main() -> Raises[None, ValueError | KeyError]:
    mauna_kea = EarthLocation.from_geodetic(-155.4761 * u.deg, 19.8256 * u.deg, 4139.0 * u.m)
    print(mauna_kea.x)                         # -5464466.107105855 m
    print(mauna_kea.lat.degree, mauna_kea.height)
    geodetic = mauna_kea.to_geodetic("GRS80")
    print(geodetic.lon.degree, geodetic.lat.degree, geodetic.height)
    pachon = EarthLocation.of_site("Gemini South")
    print(EarthLocation.get_site_names())
```

- **`EarthLocation.from_geodetic(lon, lat, height=0.0, ellipsoid="WGS84")`** is the place at
  east longitude `lon` and latitude `lat`, `height` above the ellipsoid: `"WGS84"`, `"GRS80"` or
  `"WGS72"`. The angles are quantities, `-70.8 * u.deg` or `-4.7 * u.hourangle`, `Angle`s, or
  plain numbers in degrees; the height is a length, `2.2414 * u.km`, or a number in metres. It
  computes as AstroPy does, through ERFA's `gd2gce`, the longitude wrapped at 180° and then at
  360° on the way, which decides the last bit. A latitude past ±90° and an unknown ellipsoid
  are `ValueError`s with AstroPy's messages.
- **`EarthLocation(x, y, z)`** with lengths is the place at those geocentric coordinates;
  **`EarthLocation(lon, lat, height)`** with plain numbers is a geodetic place on WGS84, as
  AstroPy reads numbers given with no unit.
- **`EarthLocation.from_geocentric(x, y, z)`** is the same place as `EarthLocation(x, y, z)`; with
  plain numbers it takes their unit, `from_geocentric(1814.985, -5213.917, 3187.688, unit=u.km)`.
- **`EarthLocation(lat=30.0 * u.deg, lon=-100.0 * u.deg, height=1000.0 * u.m)`** with two angles
  is the place `from_geodetic` gives, in any order by name or longitude first without names. The
  height is 0 m and the `ellipsoid` WGS84 unless given. The angles may be texts,
  `EarthLocation(lat="52d09m16s", lon="4d29m01s", height=6.0 * u.m)`, read as an `Angle`'s text is
  and in degrees without a unit; `from_geodetic` takes them too.
- **`x`, `y` and `z`** are quantities in metres. **`lon`, `lat` and `height`** are properties:
  the place's geodetic coordinates on its own ellipsoid.
- **`to_geocentric()`** and the property **`geocentric`** give `(x, y, z)`, a tuple of quantities.
- **`to_geodetic(ellipsoid="")`** gives a `GeodeticLocation`: `lon`, a `Longitude` wrapped at
  180°, `lat`, a `Latitude`, and `height`, a quantity in metres, on `ellipsoid` or on the
  place's own.
- **`EarthLocation.of_site(name)`** is a built-in observatory, the name matched ignoring case,
  spaces, `-` and `_`; a name the list does not hold is a `KeyError`.
  **`EarthLocation.get_site_names()`** lists every name, sorted.

### Many places in one call

A million places convert in one call each way with `earth_geocentric_many` and
`earth_geodetic_many`, which take and give three arrays of equal length:

```python
from astrobaryon.coordinates import earth_geocentric_many, earth_geodetic_many


def main() -> Raises[None, ValueError]:
    lon = Array([-155.4761, -70.7367])
    lat = Array([19.8256, -30.2407])
    height = Array([4139.0, 2722.0])
    xyz = earth_geocentric_many(lon, lat, height, "WGS84")  # x, y and z in metres
    geodetic = earth_geodetic_many(xyz[0], xyz[1], xyz[2], "WGS84")
    print(geodetic[0], geodetic[1], geodetic[2])  # longitudes, latitudes, heights
```

Each value is the one AstroPy gives for the same arrays, to the last bit. A million places
convert there and back in 0.03 seconds on four cores, built with `--release`, and in 0.10 on one,
against 0.14 in AstroPy; from 4,000 places on the cores share them. AstroPy spells this
`EarthLocation.from_geodetic(lon, lat, height)` with arrays; an `EarthLocation` that holds arrays is
not built, so these two functions are the array path until it is. Arrays of different lengths are a
`ValueError`, where AstroPy broadcasts them, and a latitude past ±90° names the first such value,
where AstroPy prints every one.

## The observatory list

Each site is where the observatory itself publishes it, read on 2026-12-09 from the page given,
at that page's precision. AstroPy's own list is not copied, since no licence for it was found.

| Site | Other names | Position | Source |
| --- | --- | --- | --- |
| Apache Point | Apache Point Observatory, apo | −105°49′13″, 32°46′49″, 2788 m | [Apache Point Observatory](https://newapo.apo.nmsu.edu/mainpage/siteuserguide/) |
| Cerro Tololo | Cerro Tololo Interamerican Observatory, ctio, Blanco | −70°48′23.49″, −30°10′10.78″, 2241.4 m (Blanco 4-m) | [CTIO](https://www.ctio.noirlab.edu/noao/content/Coordinates-Observatories-Cerro-Tololo-and-Cerro-Pachon) |
| Gemini North | gemini_north, gemini-n | −155°28′08.616″, 19°49′25.7016″, 4213 m | [Gemini](https://www2.gemini.edu/observing/telescopes-and-sites/sites) |
| Gemini South | gemini_south, gemini-s | −70°44′12.096″, −30°14′26.700″, 2722 m | [Gemini](https://www2.gemini.edu/observing/telescopes-and-sites/sites) |
| Kitt Peak | Kitt Peak National Observatory, kpno, Mayall | −111°35′59.6″, 31°57′50.50″, 2123.2 m (Mayall 4-m) | [NOIRLab](https://noirlab.edu/science/programs/kpno/telescopes/nicholas-mayall-4m-telescope) |
| Paranal | Paranal Observatory, vlt, Very Large Telescope | −70°24′18.27″, −24°37′39.44″, 2635.43 m (VLT UT1) | [ESO](https://eso.org/sci/facilities/paranal/astroclimate/site.html) |
| Roque de los Muchachos | lapalma, La Palma, orm, gtc | −17°53′33″, 28°45′25″, 2396 m (GTC) | [IAC](https://ocan.iac.es/?p=6) |
| Rubin Observatory | Vera C. Rubin Observatory, rubin, lsst | −70°44′57.90″, −30°14′40.68″, 2647 m | [CTIO](https://www.ctio.noirlab.edu/noao/content/Coordinates-Observatories-Cerro-Tololo-and-Cerro-Pachon) |
| SOAR | Southern Astrophysical Research Telescope | −70°44′01.11″, −30°14′16.41″, 2748 m | [CTIO](https://www.ctio.noirlab.edu/noao/content/Coordinates-Observatories-Cerro-Tololo-and-Cerro-Pachon) |
| Subaru Telescope | subaru | −155°28′34″, 19°49′32″, 4139 m | [Subaru Telescope](https://subarutelescope.org/Telescope/Parameters/) |

The heights from CTIO's page are above the WGS84 ellipsoid, as `from_geodetic` takes them. The
others are the elevation above sea level each page gives, which sits 20 to 40 m from the
ellipsoid height at these sites; AstroPy's list takes such heights the same way.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.coordinates import Angle, Latitude, Longitude, EarthLocation` | `from astrobaryon.coordinates import Angle, Latitude, Longitude, EarthLocation` | None |
| `Angle("10d41m05.25s")`, `Angle("10:41:05", unit=u.deg)` | The same | None |
| `Angle(10.5, u.deg)`, `Angle(10.5 * u.deg)` | The same | Degrees, hours, radians, `arcmin`, `arcsec`, `mas` and `uas`; convert other units, such as `u.mrad`, first |
| `a.hms`, `a.dms`, `a.signed_dms`, `a.hms.h`, `a.dms[0]` | The same | The parts do not unpack, `h, m, s = a.hms`; those of many angles read by name only |
| `a.degree`, `a.hour`, `a.radian`, `a.to_string(...)`, `a.wrap_at(...)` | The same | None, to the last digit |
| `Longitude(-10 * u.deg)`, `Latitude(91 * u.deg)` | The same | `Latitude` takes a quantity in degrees: another unit is turned into them, where AstroPy keeps it |
| `Longitude("10N", "deg")`, `Latitude("10E", "deg")` | `ValueError`, with AstroPy's message | AstroPy raises `TypeError` |
| `Angle(1.0, unit="m")` | `ValueError` | AstroPy raises `UnitTypeError` or `UnitsError` |
| `Distance(10 * u.kpc)`, `Distance(10, u.kpc)`, `Distance(10, "kpc")`, `Distance(parallax=p)`, `Distance(distmod=m)`, `Distance(z=z)`, `d.kpc`, `d.distmod`, `d.z` | The same | `d.z` is NaN where AstroPy's search fails; AstroPy's `Distance` is also a quantity, and takes `unit=u.kpc` |
| `d.parallax`, `d.to(u.km)`, `a.to(u.arcsec)`, `a.arcsec`, `a.arcmin` | The same | `d.parallax` is a quantity, not an `Angle`; `a.to` goes through degrees, so an angle held in hours or radians may differ in the last digit: `Angle(3.0, "hourangle").to(u.arcmin)` is 2699.9999999999995 arcmin, AstroPy's 2700.0 |
| `apart < 1 * u.arcsec`, `angles[mask]` | The same | `==` and `!=` too |
| `a + b`, `a - 3 * u.arcmin`, `2 * a`, `a / 2`, `-a`, `d1 - d2`, `d / 2` | The same | `3 * u.arcmin + a` is a compile error: write `a + 3 * u.arcmin`; `a / b` of two units is a plain number ([arithmetic](#arithmetic)) |
| `EarthLocation.from_geodetic(lon, lat, height)` | The same, one place | Arrays go through `earth_geocentric_many` |
| `np.sin(a)`, `np.cos(c.ra)`, `np.tan(altaz.alt)` | `sin(a)`, `cos(c.ra)`, `tan(altaz.alt)` from `math` | None, to the last digit |
| `a.mean()`, `a.max()`, `a.argmin()` | The same | None |
| `EarthLocation(lat="52d09m16s", lon="4d29m01s")` | The same | None |
| `EarthLocation(lat=30 * u.deg, lon=-100 * u.deg, height=1000 * u.m)` | The same | `ellipsoid` may be given too |
| `EarthLocation(x, y, z)`, `loc.x`, `loc.lon`, `loc.lat`, `loc.height` | The same | `x`, `y`, `z` are kept in metres, where AstroPy keeps the unit given; `loc.lat` is an `Angle` |
| `print(a)`, `f"{a:.2f}"`, `print(d)`, `print(loc)`, `[a]` | The same text | `loc` prints in metres; formats are a sign, a width, a precision, `f` and `e` ([What they print](printing-sky-values.md)) |
| `loc.to_geodetic("GRS80")` | The same | None |
| `EarthLocation.of_site("subaru")`, `get_site_names()` | The same, ten sites | Each site from its own observatory's page; AstroPy downloads a longer list |
| `Angle(array, u.deg)`, `Angle([1, 2], u.deg)`, `Angle(["1d", "2h"])`, `Longitude(angle)`, `a.degree`, `a.wrap_at(180 * u.deg)`, `a.to_string()` | The same | `to_string` gives a `list[str]`, where AstroPy gives an array of texts |
| `print(a.to(u.deg))`, `print(a.to(u.hourangle))` | `print(a.to_string(unit=u.deg))`, `print(a.to_string(unit=u.hourangle))` | AstroPy's `to` gives an angle, which prints `0h48m26.4s`; here it gives a quantity, which prints `0.807 hourangle` ([why](#reading-in-any-unit)) |
| `EarthLocation.of_address(...)` | Not built | It asks a web service |

## Side by side with AstroPy

The worked example is [`observing_sites.byn`](../examples/observing_sites.byn): a target read
from text, three observatories with their places, how high the target climbs at each, and how
far apart two of them are. The same program in AstroPy 8.0.2:

```python
from astropy import units as u
from astropy.coordinates import Angle, EarthLocation, Latitude

ra = Angle("05h35m17.3s")
dec = Latitude("-05d23m28s")
print("target:", ra.to_string(sep=":"), dec.to_string(sep=":"))
for name in ["Cerro Tololo", "gemini_south", "subaru"]:
    site = EarthLocation.of_site(name)       # downloads AstroPy's list of sites
    place = f"{site.lon.to_string(sep=':', precision=0)} {site.lat.to_string(precision=1)}"
    print(name, place, site.height)
    print("  altitude at transit:", 90.0 - abs(site.lat.degree - dec.degree))
tololo = EarthLocation.of_site("Cerro Tololo")
pachon = EarthLocation.of_site("Gemini South")
dx, dy, dz = tololo.x - pachon.x, tololo.y - pachon.y, tololo.z - pachon.z
print("Tololo to Pachón:", ((dx * dx + dy * dy + dz * dz) ** 0.5).to(u.km))
```

The AstroBaryon program reads the same, with `astrobaryon` for `astropy` and `main()` around
it. AstroPy's `of_site` downloads a list kept by the AstroPy project, whose coordinates for a
site can differ by a few metres from the observatory's own page that Baryon's list follows.
Built from the same published coordinates with `EarthLocation.from_geodetic`, AstroPy prints
every line the example prints, digit for digit.

## Validation

`tests/build/angles.rs` runs a program that `tests/fixtures/angles/generate.py` writes with
AstroPy 8.0.2, with a fixed seed, and compares its whole output with what AstroPy prints for
the same calls, digit for digit: text read in every form and written in every `to_string`
style, quantities, `Latitude` in range and past each pole, `Longitude` wrapping, 12 wraps at
random angles, 9 random places on each ellipsoid there and back with their `lon`, `lat` and
`height`, 30 places through the array functions, places from quantities, angles and plain
numbers, and the ten observatories from their published coordinates.

`many_angles_match_astropy` in the same file checks the array forms the same way against
`tests/fixtures/angles/many.txt`, which `many.py` writes with AstroPy 8.0.3: arrays made from
numbers and from quantities in each unit, read back in each unit, `Longitude` wrapping arrays
with and without an element out of range, and `Latitude` raising for arrays of each size.

That digit-for-digit check holds when AstroPy runs on Baryon's [correctly rounded
functions](array-functions.md#correct-rounding); an ordinary AstroPy's `sin`, `cos` and `atan2` can
round a last bit differently.

## Coming

- An `EarthLocation` that holds arrays: `earth_geocentric_many` and `earth_geodetic_many` are the
  array path.
- An angle from a quantity in another angle unit, such as `30.0 * u.mrad`: convert it first,
  `(30.0 * u.mrad).to(u.rad)`.
- `EarthLocation.lat` as a `Latitude`: making a `Latitude` can raise, and reading the
  property would then have to handle an error, so it gives an `Angle`; `to_geodetic().lat` is a `Latitude`.
- `format="latex"` and `"unicode"` in `to_string`, and `of_address`.

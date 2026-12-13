# Angles and places on Earth

The `astrobaryon.coordinates` module's `Angle`, `Longitude`, `Latitude` and `EarthLocation` are
AstroPy's, for the AstroBaryon prototype (roadmap 4.2.4.1). An angle is made from a quantity or
read from sexagesimal text and written back the way AstroPy writes it; a place on Earth is
converted between geodetic and geocentric coordinates through the ERFA port, and a built-in list
names ten observatories. Every result matches AstroPy 8 to the last digit: the build test
compares a program's whole output with what AstroPy prints for the same calls.

## Angles

```python
from astrobaryon import units as u
from astrobaryon.coordinates import Angle, Latitude, Longitude


def main() -> Raises[None, ValueError]:
    ra = Angle("0h42m44.35s")
    print(ra.degree)                                     # 10.684791666666664
    print(ra.to_string(unit="deg"))                      # 10d41m05.25s
    print(ra.to_string(sep=":", precision=1, pad=True))  # 00:42:44.3
    dec = Latitude(41.269056 * u.deg)
    print(dec.to_string(alwayssign=True, precision=2))   # +41d16m08.60s
    lon = Longitude(-10.0 * u.deg)
    print(lon.degree)                                    # 350.0
    print(Angle(370.0 * u.deg).wrap_at(180.0 * u.deg).degree)  # 10.0
```

- **`Angle(quantity)`** is an angle made from a quantity in degrees, hours or radians:
  `Angle(10.5 * u.deg)`, `Angle(2.5 * u.hourangle)`, `Angle(1.2 * u.rad)`. It keeps that unit,
  as AstroPy does, so writing it back loses no digit.
- **`Angle(value, unit)`** is the number `value` in the unit named `unit`: `"deg"` (or
  `"degree"`), `"hourangle"` or `"rad"` (or `"radian"`). Another name is a `ValueError`.
- **`Angle(text, unit="")`** reads the text AstroPy's `Angle(text)` reads: a number, or
  degrees or hours with their minutes and seconds, written `10d41m05.25s`, `0h42m44.35s`,
  `10:41:05.25` or `10 41 05.25`, with an optional sign. A `d` or an `h` names the unit;
  otherwise `unit` does, and text with neither is the `ValueError` "No unit specified". Minutes
  and seconds past 60, and hours past 24, are `ValueError`s with AstroPy's messages.
- **`value` and `unit`** are the number and the name of its unit. **`degree`** (or `deg`),
  **`hour`** (or `hourangle`) and **`radian`** (or `rad`) give the angle in each unit, computed
  as AstroPy converts: an hour is 14.999999999999998 degrees in AstroPy's unit system, so
  `Angle(12.0 * u.hourangle).degree` is 179.99999999999997, as there. **`quantity`** is the
  angle as a quantity in degrees.
- **`to_string(unit="", decimal=False, sep="fromunit", precision=None, alwayssign=False,
  pad=False, fields=3)`** writes the angle as AstroPy's `to_string` does, keyword for keyword:
  sexagesimal with `d`, `m` and `s` (or `h`, `m` and `s`) by default; `sep` gives other
  separators, one character for all fields or one each; `"dms"` and `"hms"` also pick the unit.
  `precision` rounds the seconds, carrying into the minutes and degrees; with `None` the
  seconds keep up to 8 digits, trailing zeros cut. `fields` writes 1, 2 or 3 fields, rounding
  the last. `decimal=True` and radians write a number, radians followed by ` rad`.
- **`wrap_at(wrap_angle)`** gives the angle moved by whole turns into the 360° that end at
  `wrap_angle`, an `Angle` or a quantity, its start included.
- **`Longitude(angle)`** is an angle kept wrapped at 360°, or at the second argument,
  `Longitude(angle, wrap_angle)`. It is made from what makes an `Angle`, and has its
  properties and `to_string`; `longitude.angle` is the plain `Angle`.
- **`Latitude(angle)`** is an angle from −90° to 90°; one outside is a `ValueError` with
  AstroPy's message, "Latitude angle(s) must be within -90 deg <= angle <= 90 deg, got 91.0
  deg".

## Places on Earth

```python
from astrobaryon import units as u
from astrobaryon.coordinates import EarthLocation


def main() -> Raises[None, ValueError | KeyError]:
    mauna_kea = EarthLocation.from_geodetic(-155.4761 * u.deg, 19.8256 * u.deg, 4139.0 * u.m)
    print(mauna_kea.x, mauna_kea.y, mauna_kea.z)  # metres from the Earth's centre
    print(mauna_kea.lon.degree, mauna_kea.lat.degree, mauna_kea.height)
    geodetic = mauna_kea.to_geodetic("GRS80")
    pachon = EarthLocation.of_site("Gemini South")
    print(EarthLocation.get_site_names())
```

- **`EarthLocation.from_geodetic(lon, lat, height, ellipsoid="WGS84")`** is the place at east
  longitude `lon` and latitude `lat`, `height` above the ellipsoid: `"WGS84"`, `"GRS80"` or
  `"WGS72"`. The angles are quantities, `Angle`s, or plain numbers in degrees with the height a
  number of metres, `0.0` unless given, as AstroPy reads numbers. It computes as AstroPy does,
  through ERFA's `gd2gce`, the longitude wrapped at 180° and then at 360° on the way, which
  decides the last bit. A latitude past ±90° and an unknown ellipsoid are `ValueError`s with
  AstroPy's messages.
- **`EarthLocation(x, y, z)`** and **`EarthLocation.from_geocentric(x, y, z)`** are the place at
  those geocentric coordinates, quantities of length, on WGS84.
- **`x`, `y` and `z`** are quantities in metres. **`lon`**, a `Longitude` wrapped at 180°,
  **`lat`**, a `Latitude`, and **`height`**, a quantity in metres, read the place on its own
  ellipsoid, and **`ellipsoid`** names it.
- **`to_geodetic(ellipsoid="")`** gives a `GeodeticLocation` of `lon`, `lat` and `height`, on
  `ellipsoid` or on the place's own; **`geodetic`** is the same on the place's own.
- **`EarthLocation.of_site(name)`** is a built-in observatory, the name matched ignoring case,
  spaces, `-` and `_`; a name the list does not hold is a `KeyError`.
  **`EarthLocation.get_site_names()`** lists every name, sorted.

An `Angle`, `Longitude`, `Latitude` and `EarthLocation` are copy types: assigning one or passing
it copies it, as a number is copied.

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
| `from astropy.coordinates import Angle, Longitude, Latitude, EarthLocation` | `from astrobaryon.coordinates import ...` the same names | None |
| `Angle(10.5 * u.deg)`, `Angle("0h42m44.35s")` | The same | A quantity in degrees, hours or radians only: `Angle(30.0 * u.arcsec)` is a compile error; write `Angle((30.0 * u.arcsec).to(u.deg))` |
| `Angle(10.5, unit=u.deg)`, `Angle("10:30:00", unit=u.hourangle)` | `Angle(10.5, "deg")`, `Angle("10:30:00", "hourangle")` | The unit is its name: a unit cannot be passed as a value yet |
| `a.to_string(unit=u.hour, sep=":")` | `a.to_string(unit="hourangle", sep=":")` | The same |
| `a.degree`, `a.hour`, `a.radian`, `a.value` | The same | `a.unit` is the unit's name, a `str` |
| `a.to(u.arcsec)` | `a.quantity.to(u.arcsec)` | A method cannot take a unit yet |
| `Angle([1.0, 2.0], u.deg)` | Not built | One angle at a time; arrays wait for the rule `Time` follows ([decision 0084](../decisions/0084-one-time-or-many.md)) |
| `EarthLocation.from_geodetic(lon, lat, height)` | The same | One place at a time |
| `EarthLocation.of_site("Subaru")` | The same | Ten sites, each from the observatory's own page; AstroPy downloads its list |
| `loc.x`, `loc.lon`, `loc.lat`, `loc.height`, `loc.to_geodetic()` | The same | None |
| `EarthLocation.of_address(...)` | Not built | Needs the network, which waits for a later release |

## Validation

`crates/driver/tests/build/angles.rs` runs a program that
[`generate.py`](../../crates/driver/tests/fixtures/angles/generate.py) writes and compares its
whole output with what AstroPy 8.0.2 prints for the same calls: thirteen angles read from text
and written in eleven styles each, angles from quantities and from a number and a unit, the
errors for bad text and bad latitudes, twelve random angles wrapped, nine random places
converted both ways on each ellipsoid, three made from quantities, angles and geocentric
coordinates and read back through their properties, and the ten sites. A second program
converts 30 random places as arrays through the engine's array forms. Every value matches to
the last digit.

## Cost

An angle is two numbers, its value and its unit; reading one in another unit is one multiply.
A place is three numbers and its ellipsoid; `lon`, `lat` and `height` each convert the place
with ERFA's `gc2gde`, so a program that reads all three at once reads `geodetic` instead. The
engine converts a million places there and back in 0.11 seconds, built with `--release`,
against AstroPy's 0.14; that path reaches programs when an `EarthLocation` holds many places.

## Not built yet

- Arrays of angles and an `EarthLocation` that holds many places, which wait for the rule
  `Time` follows ([decision 0084](../decisions/0084-one-time-or-many.md)).
- Angles in units other than degrees, hours and radians, such as arcminutes, kept in that unit.
- `format="latex"` and `"unicode"` in `to_string`, and `of_address`.

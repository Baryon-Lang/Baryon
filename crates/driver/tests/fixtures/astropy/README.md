# AstroPy reference data

The values AstroBaryon's 0.5.0 prototype is checked against (roadmap 4.2.1.1,
[0.5.0 plan](../../../../../docs/design/astrobaryon-0.5.0-plan.md)). AstroPy's own tests are
written against its Python API, so they cannot run against Baryon; instead,
[`record.py`](record.py) runs AstroPy on inputs drawn with a fixed seed and writes what it gives,
one file per task of the prototype. Each row of the prototype reads the files for its task in its
build tests, so the tests run without Python or AstroPy. Only `iers.txt` has a reader today,
[`../../build/iers.rs`](../../build/iers.rs); the other files wait for the rows that build their
modules.

The values were recorded with AstroPy 8.0.2, pyerfa 2.0.1.5, NumPy 2.5.3 and SciPy 1.18.1, with
automatic IERS downloads switched off and the Earth orientation table read from the same
`finals2000A.all` file the release's table was written from ([`../iers`](../iers/README.md)), so
every value that needs UT1 or polar motion uses the table Baryon carries. Running the script
again with those versions and that file writes the same files:

```text
python3 -I crates/driver/tests/fixtures/astropy/record.py finals2000A.all
```

## The format

Every `.txt` file is text, one case to a line, fields separated by single spaces, floats written
as Python's `repr` writes them. The first lines start with `#`: the versions, what the values are,
and the names of the columns. Angles are in degrees unless a file says otherwise, and times are
UTC two-part Julian dates, `jd1 + jd2`, as AstroPy keeps them. Times end at 2024-12-31, where
every day of the table holds Bulletin B's final values, so refreshing the release's table before
a tag leaves every recorded value as it is.

| File | Task | What it holds |
| --- | --- | --- |
| `units.txt` | Units (4.2.3.1) | A value converted from one unit to another by `Quantity.to`, 30 pairs of units at five values each |
| `unit_equivalencies.txt` | Units | Conversions through `spectral`, `temperature` and `parallax` equivalencies |
| `constants.txt` | Constants (4.2.3.1) | Every constant `astropy.constants` gives by default, with its uncertainty, unit and reference |
| `iers.txt` | Earth orientation (4.2.2.1) | UT1-UTC and polar motion at 408 times from `IERS_A`, around the 2015 and 2016 leap seconds too |
| `time_scales.txt` | Time (4.2.2.2) | 308 UTC times in UTC, TAI, TT, TDB, TCG, TCB and UT1, each as `jd1` and `jd2` |
| `time_formats.txt` | Time | The same times as ISO text, MJD and JD, and as TT text |
| `time_parsing.txt` | Time | ISO text, a JD and an MJD read as a `Time`, among them two times in a leap second |
| `time_deltas.txt` | Time | A time plus a `TimeDelta` of days, as `jd1`, `jd2` and ISO text |
| `angles.txt` | Angles (4.2.4.1) | Sexagesimal text read as an `Angle`, and written back in hours and degrees |
| `frames_fixed.txt` | `SkyCoord` (4.2.4.2) | ICRS to FK5 at J2000 and J2025.5, Galactic and the barycentric mean ecliptic |
| `frames_dated.txt` | `SkyCoord` | ICRS to GCRS and CIRS at a time, and to the geocentric true ecliptic of that equinox |
| `frames_itrs.txt` | `SkyCoord` | ICRS to ITRS at a time |
| `frames_fixed_back.txt` | `SkyCoord` | FK5 J2000 and J2025.5, Galactic and the barycentric mean ecliptic back to ICRS, and Galactic to FK5 J2025.5 |
| `frames_dated_back.txt` | `SkyCoord` | GCRS and CIRS at a time, the true ecliptic of that equinox and `AltAz` at Paranal without and with refraction, back to ICRS |
| `frames_altaz.txt` | `EarthLocation` (4.2.4.1), `AltAz` (4.2.4.2) | A place's geocentric x, y and z, and ICRS to `AltAz` there, with and without refraction, with the airmass `secz` |
| `separations.txt` | `SkyCoord` | `separation` and `position_angle`, down to points a nanodegree apart |
| `space_motion.txt` | `SkyCoord` | `apply_space_motion` with proper motion, parallax and radial velocity, back 50 years and forward 16 and 25.5 |
| `frames_catalog.txt` | `SkyCoord` | A catalog's paths: Galactic with distance, with and without proper motion; `apply_space_motion` without a radial velocity, with and without distance; longitudes just outside 0 to 360 |
| `frames_altaz_located.txt` | `SkyCoord` | `AltAz` at Paranal for a `Time` whose `location` is Paranal, so TDB is Paranal's |
| `sun_moon.txt` | `SkyCoord` | The Sun and the Moon from the built-in ephemeris, in GCRS and in `AltAz` from Mauna Kea |
| `catalog.csv`, `catalog_lookup.txt` | Name lookup (4.2.4.3) | A small catalog with sexagesimal text, proper motion and parallax in columns, and the position AstroPy builds from each row, at J2000.0 and moved to J2025.0 |
| `z_at_value.txt` | Cosmology (4.2.8.1) | `z_at_value` of age, angular diameter distance and distance modulus for three models; the models' own functions are recorded by the cosmology row, in `tests/fixtures/cosmology` |

## What a port must know

- **Constants are CODATA 2022.** AstroPy 8.0.2's default constants are CODATA 2022 and IAU 2015,
  so `constants.txt` holds those, where the 0.5.0 plan says CODATA 2018.
- **Leap seconds AstroPy accepts.** `time_parsing.txt` holds `1999-12-31T23:59:60.5`, a second
  60 on a day with no leap second; AstroPy reads it, with ERFA's warning "time is after end of
  day", as the first half second of the next day, and the file holds what it gives.
- **A star moving too fast.** Lines 82 to 84 of `space_motion.txt` (parallax 1.29 mas, proper
  motion over 2 arcseconds a year, so a speed past 0.5% of light's) make ERFA's `pmsafe` override
  the distance, its note 6; the file holds what AstroPy gives.
- **The places** in `frames_altaz.txt` are coordinates to compute at, from each observatory's
  published position, not AstroPy's site list, whose licence was not found.

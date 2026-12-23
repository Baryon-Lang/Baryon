# Five AstroPy programs in Baryon

Five whole programs as astronomers write them with AstroPy, each beside its Baryon version, which
prints the same text. A test builds and runs every one, and the AstroPy output comes from
AstroPy 8.0.3. Each section ends with the lines that had to change and why, so a program of your own
can be moved the same way.

Two changes hold for all five. A program's statements go in `def main()`, whose return type names
the errors it can end with, `Raises[None, OSError | ValueError]`: the compiler says which are
missing ([errors](errors.md)). And the modules are `astrobaryon`'s, with AstroPy's names.

The files the programs read, `gaia.csv`, `mine.csv` and `image.fits`, are made by
[`make_files.py`](../../crates/driver/tests/fixtures/astropy_programs/make_files.py). The other
differences between the two libraries are in [Moving from AstroPy](astropy-transition.md).

## An observing plan

Three targets through one night on La Palma: when each is highest in the dark, and how far from the
Moon it then is.

With AstroPy:

```python
import numpy as np
import astropy.units as u
from astropy.coordinates import AltAz, EarthLocation, SkyCoord, get_body, get_sun
from astropy.time import Time

location = EarthLocation(lat=28.7606 * u.deg, lon=-17.8816 * u.deg, height=2396 * u.m)
midnight = Time("2026-03-14 01:00:00")
times = midnight + np.linspace(-6, 6, 25) * u.hour
frame = AltAz(obstime=times, location=location)

names = ["M42", "M81", "M13"]
targets = SkyCoord(
    ra=[83.82208, 148.88822, 250.42348] * u.deg,
    dec=[-5.39111, 69.06529, 36.46132] * u.deg,
)
sun = get_sun(times).transform_to(frame)
moon = get_body("moon", times, location).transform_to(frame)
dark = sun.alt < -18 * u.deg
print("dark samples:", dark.sum())

for name, target in zip(names, targets):
    seen = target.transform_to(frame)
    up = (seen.alt > 30 * u.deg) & dark
    if up.any():
        best = np.argmin(np.where(up, seen.secz, np.inf))
        print(f"{name} best {times[best].iso} airmass {seen.secz[best]:.3f}")
        apart = seen[best].separation(moon[best])
        print(f"  altitude {seen.alt[best].deg:.2f}, {apart.deg:.1f} from the Moon")
    else:
        print(f"{name} not visible")
```

With Baryon:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, EarthLocation, SkyCoord, get_body, get_sun
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    location = EarthLocation(lat=28.7606 * u.deg, lon=-17.8816 * u.deg, height=2396 * u.m)
    midnight = Time("2026-03-14 01:00:00")
    times = midnight + Array.linspace(-6, 6, 25) * u.hour
    frame = AltAz(obstime=times, location=location)

    names = ["M42", "M81", "M13"]
    targets = SkyCoord(
        ra=Array([83.82208, 148.88822, 250.42348]) * u.deg,
        dec=Array([-5.39111, 69.06529, 36.46132]) * u.deg,
    )
    sun = get_sun(times).transform_to(frame)
    moon = get_body("moon", times, location).transform_to(frame)
    dark = sun.alt < -18 * u.deg
    print("dark samples:", dark.sum())

    for name, target in zip(names, targets):
        seen = target.transform_to(frame)
        up = (seen.alt > 30 * u.deg) & dark
        if up.any():
            rows = up.nonzero()[0].copy()
            best = rows[seen.secz[rows].argmin()]
            print(f"{name} best {times[best].iso} airmass {seen.secz[best]:.3f}")
            apart = seen[best].separation(moon[best])
            print(f"  altitude {seen.alt[best].deg:.2f}, {apart.deg:.1f} from the Moon")
        else:
            print(f"{name} not visible")
```

Both print:

```text
dark samples: 19
M42 best 2026-03-13 21:00:00.000 airmass 1.335
  altitude 48.53, 138.2 from the Moon
M81 best 2026-03-13 23:30:00.000 airmass 1.310
  altitude 49.77, 132.0 from the Moon
M13 best 2026-03-14 06:00:00.000 airmass 1.014
  altitude 80.52, 76.5 from the Moon
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `np.linspace(-6, 6, 25) * u.hour` | `Array.linspace(-6, 6, 25) * u.hour` | The functions NumPy has for arrays belong to `Array`, `math` and `stats` ([arrays](array-functions.md)) |
| `[83.82208, 148.88822] * u.deg` | `Array([83.82208, 148.88822]) * u.deg` | A list has no unit |
| `np.argmin(np.where(up, seen.secz, np.inf))` | `rows = up.nonzero()[0].copy()`, then `rows[seen.secz[rows].argmin()]` | `np.where` with three arguments is not built: choose the rows first |

## Proper motions

Three nearby stars moved from J2000 to a night this year, precessed to its equinox, and their motion
through the Galaxy.

With AstroPy:

```python
import astropy.units as u
from astropy.coordinates import Distance, FK5, SkyCoord
from astropy.time import Time

catalog = [
    ("Barnard", "17h57m48.49803s", "+04d41m36.2072s", 548.31, -802.803, 10362.542, -110.51),
    ("61 Cyg A", "21h06m53.93960s", "+38d44m57.9018s", 285.95, 4164.17, 3249.99, -65.74),
    ("Proxima", "14h29m42.94853s", "-62d40m46.1631s", 768.07, -3781.741, 769.465, -22.4),
]
night = Time("2026-12-24 05:00:00")

for name, ra, dec, parallax, pmra, pmdec, rv in catalog:
    star = SkyCoord(
        ra=ra,
        dec=dec,
        distance=Distance(parallax=parallax * u.mas),
        pm_ra_cosdec=pmra * u.mas / u.yr,
        pm_dec=pmdec * u.mas / u.yr,
        radial_velocity=rv * u.km / u.s,
        obstime=Time("J2000"),
    )
    now = star.apply_space_motion(new_obstime=night)
    print(name, now.to_string("hmsdms", precision=2))
    print(f"  moved {star.separation(now).arcsec:.3f} arcsec")
    print("  of date", now.transform_to(FK5(equinox=night)).to_string("hmsdms", precision=2))
    turned = star.galactic
    print(f"  galactic {turned.pm_l_cosb:.3f} {turned.pm_b:.3f}")
    there = star.galactocentric
    print(f"  velocity {there.v_x:.2f} {there.v_y:.2f} {there.v_z:.2f}")
```

With Baryon:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import Distance, FK5, SkyCoord
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    catalog = [
        ("Barnard", "17h57m48.49803s", "+04d41m36.2072s", 548.31, -802.803, 10362.542, -110.51),
        ("61 Cyg A", "21h06m53.93960s", "+38d44m57.9018s", 285.95, 4164.17, 3249.99, -65.74),
        ("Proxima", "14h29m42.94853s", "-62d40m46.1631s", 768.07, -3781.741, 769.465, -22.4),
    ]
    night = Time("2026-12-24 05:00:00")

    for name, ra, dec, parallax, pmra, pmdec, rv in catalog:
        star = SkyCoord(
            ra=ra,
            dec=dec,
            distance=Distance(parallax=parallax * u.mas),
            pm_ra_cosdec=pmra * u.mas / u.yr,
            pm_dec=pmdec * u.mas / u.yr,
            radial_velocity=rv * u.km / u.s,
            obstime=Time("J2000"),
        )
        now = star.apply_space_motion(new_obstime=night)
        print(name, now.to_string("hmsdms", precision=2))
        print(f"  moved {star.separation(now).arcsec:.3f} arcsec")
        print("  of date", now.transform_to(FK5(equinox=night)).to_string("hmsdms", precision=2))
        turned = star.galactic
        print(f"  galactic {turned.pm_l_cosb:.3f} {turned.pm_b:.3f}")
        there = star.galactocentric
        print(f"  velocity {there.v_x:.2f} {there.v_y:.2f} {there.v_z:.2f}")
```

Both print:

```text
Barnard 17h57m47.05s +04d46m16.24s
  moved 280.868 arcsec
  of date 17h59m07.00s +04d46m12.61s
  galactic 8886.220 mas / yr 5390.905 mas / yr
  velocity -128.22 km / s 250.39 km / s 26.50 km / s
61 Cyg A 21h07m03.55s +38d46m25.60s
  moved 142.580 arcsec
  of date 21h08m06.69s +38d53m00.37s
  galactic 5202.021 mas / yr -917.453 mas / yr
  velocity -81.53 km / s 190.78 km / s -0.45 km / s
Proxima 14h29m28.13s -62d40m25.35s
  moved 104.164 arcsec
  of date 14h31m33.79s -62d47m33.53s
  galactic -3228.056 mas / yr 2115.016 mas / yr
  velocity -16.64 km / s 247.58 km / s 21.66 km / s
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `import astropy.units as u` | `from astrobaryon import units as u` | The one change this program needs beside `main` |

## A catalog match

Sources measured on an image matched to a table with Gaia's columns, the catalog's stars first moved
to the night of the image, and the absolute magnitude of each match.

With AstroPy:

```python
import numpy as np
import astropy.units as u
from astropy.coordinates import SkyCoord
from astropy.table import Table
from astropy.time import Time

gaia = Table.read("gaia.csv", format="ascii.csv")
mine = Table.read("mine.csv", format="ascii.csv")
gaia = gaia[(gaia["parallax"] > 0.1) & (gaia["phot_g_mean_mag"] < 18)]

stars = SkyCoord(
    ra=gaia["ra"] * u.deg,
    dec=gaia["dec"] * u.deg,
    distance=(gaia["parallax"] * u.mas).to(u.pc, equivalencies=u.parallax()),
    pm_ra_cosdec=gaia["pmra"] * u.mas / u.yr,
    pm_dec=gaia["pmdec"] * u.mas / u.yr,
    obstime=Time(2016.0, format="jyear"),
)
now = stars.apply_space_motion(new_obstime=Time("2026-06-01"))
found = SkyCoord(ra=mine["RA"] * u.deg, dec=mine["DEC"] * u.deg)

nearest, apart, _ = found.match_to_catalog_sky(now)
matched = apart < 1 * u.arcsec
print("matched", matched.sum(), "of", len(mine))
seen = gaia["phot_g_mean_mag"][nearest]
absolute = seen - 5 * np.log10(stars.distance[nearest].to(u.pc).value) + 5
for i in np.nonzero(matched)[0]:
    print(mine["name"][i], f"{apart[i].arcsec:.3f} {seen[i]:.2f} {absolute[i]:.2f}")
print(f"median offset {np.median(apart[matched].arcsec):.4f} arcsec")
print(f"mean galactic motion {stars.galactic.pm_l_cosb.mean():.4f}")
```

With Baryon:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.time import Time
from math import log10
from stats import median


class Gaia(Struct):
    source_id: int
    ra: f64
    dec: f64
    parallax: f64
    pmra: f64
    pmdec: f64
    phot_g_mean_mag: f64


class Source(Struct):
    name: str
    RA: f64
    DEC: f64
    flux: f64


def main() -> Raises[None, OSError | ValueError | IndexError | u.UnitConversionError]:
    catalog: DataFrame[Gaia] = DataFrame.read_csv("gaia.csv")
    mine: DataFrame[Source] = DataFrame.read_csv("mine.csv")
    gaia = catalog[(catalog.parallax > 0.1) & (catalog.phot_g_mean_mag < 18)]

    stars = SkyCoord(
        ra=gaia.ra * u.deg,
        dec=gaia.dec * u.deg,
        distance=(gaia.parallax * u.mas).to(u.pc, equivalencies=u.parallax()),
        pm_ra_cosdec=gaia.pmra * u.mas / u.yr,
        pm_dec=gaia.pmdec * u.mas / u.yr,
        obstime=Time(2016.0, format="jyear"),
    )
    now = stars.apply_space_motion(new_obstime=Time("2026-06-01"))
    found = SkyCoord(ra=mine.RA * u.deg, dec=mine.DEC * u.deg)

    nearest, apart, _ = found.match_to_catalog_sky(now)
    matched = apart < 1 * u.arcsec
    print("matched", matched.sum(), "of", len(mine))
    seen = gaia.phot_g_mean_mag[nearest]
    absolute = seen - 5 * log10(stars.distance[nearest].to(u.pc).value) + 5
    for i in matched.nonzero()[0]:
        print(mine.name[i], f"{apart[i].arcsec:.3f} {seen[i]:.2f} {absolute[i]:.2f}")
    print(f"median offset {median(apart[matched].arcsec):.4f} arcsec")
    print(f"mean galactic motion {stars.galactic.pm_l_cosb.mean():.4f}")
```

Both print:

```text
matched 10 of 12
src00 0.282 15.15 7.99
src01 0.257 8.69 1.39
src02 0.141 15.00 8.21
src03 0.168 17.59 9.18
src04 0.169 10.46 1.95
src05 0.305 16.00 8.56
src07 0.240 11.38 4.36
src09 0.125 14.85 7.18
src10 0.350 10.55 2.63
src11 0.424 13.88 5.42
median offset 0.2483 arcsec
mean galactic motion -1.0378 mas / yr
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `Table.read("gaia.csv", format="ascii.csv")` | `catalog: DataFrame[Gaia] = DataFrame.read_csv("gaia.csv")`, with a class naming the columns | A table's columns have types, so the program names them once ([data frames](dataframes.md), [tables](astrobaryon-table.md)) |
| `gaia["parallax"]` | `gaia.parallax` | The columns are the class's fields |
| `np.log10(...)`, `np.median(...)` | `log10` from `math`, `median` from `stats` | The same functions, for one number and for arrays |

## A light curve

The times of a transit's light curve corrected to the solar system's barycentre and folded on the
period, and the velocity to add to a spectrum taken then.

With AstroPy:

```python
import numpy as np
import astropy.units as u
from astropy.coordinates import EarthLocation, SkyCoord
from astropy.time import Time

site = EarthLocation.from_geodetic(lon=-70.4045 * u.deg, lat=-24.6272 * u.deg, height=2635 * u.m)
star = SkyCoord("19:22:43.56", "+48:08:51.9", unit=(u.hourangle, u.deg))
mjd = np.arange(60400.1, 60400.3, 0.02)
flux = 1.0 - 0.01 * (np.abs(mjd - 60400.2) < 0.045)
times = Time(mjd, format="mjd", scale="utc", location=site)

delay = times.light_travel_time(star)
bjd = times.tdb + delay
hjd = times.utc + times.light_travel_time(star, "heliocentric")
print(f"light travel time {delay[0].to(u.min):.6f}")
print(f"BJD_TDB {bjd[0].jd:.8f}, HJD_UTC {hjd[0].jd:.8f}")

correction = star.radial_velocity_correction(obstime=times[0])
print(f"velocity correction {correction.to(u.km / u.s):.6f}")

period = 2.204735 * u.day
transit = Time(2455338.123, format="jd", scale="tdb")
phase = ((bjd - transit) / period).to(u.dimensionless_unscaled).value % 1.0
for t, p, f in zip(bjd.jd, phase, flux):
    print(f"{t:.6f} {p:.5f} {f:.3f}")
```

With Baryon:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import EarthLocation, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    site = EarthLocation.from_geodetic(
        lon=-70.4045 * u.deg, lat=-24.6272 * u.deg, height=2635 * u.m
    )
    star = SkyCoord("19:22:43.56", "+48:08:51.9", unit="hourangle,deg")
    mjd = Array.arange(60400.1, 60400.3, 0.02)
    flux = 1.0 - 0.01 * (abs(mjd - 60400.2) < 0.045).astype(f64)
    times = Time(mjd, format="mjd", scale="utc")

    delay = times.light_travel_time(star, location=site)
    bjd = times.tdb + delay
    hjd = times.utc + times.light_travel_time(star, "heliocentric", site)
    print(f"light travel time {delay[0].to(u.min):.6f}")
    print(f"BJD_TDB {bjd[0].jd:.8f}, HJD_UTC {hjd[0].jd:.8f}")

    correction = star.radial_velocity_correction(obstime=times[0], location=site)
    print(f"velocity correction {correction.to(u.km / u.s):.6f}")

    period = 2.204735 * u.day
    transit = Time(2455338.123, format="jd", scale="tdb")
    phase = ((bjd - transit) / period).to(u.dimensionless_unscaled).value % 1.0
    for t, p, f in zip(bjd.jd, phase, flux):
        print(f"{t:.6f} {p:.5f} {f:.3f}")
```

Both print:

```text
light travel time -1.510159 min
BJD_TDB 2460400.59975204, HJD_UTC 2460400.59895478
velocity correction 9.498809 km / s
2460400.599752 0.18378 1.000
2460400.619753 0.19285 1.000
2460400.639753 0.20193 1.000
2460400.659754 0.21100 0.990
2460400.679755 0.22007 0.990
2460400.699755 0.22914 0.990
2460400.719756 0.23821 0.990
2460400.739757 0.24728 0.990
2460400.759757 0.25636 1.000
2460400.779758 0.26543 1.000
2460400.799758 0.27450 1.000
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `unit=(u.hourangle, u.deg)` | `unit="hourangle,deg"` | A unit given as an argument is text ([positions on the sky](sky-coordinates.md#for-astropy-users)) |
| `Time(mjd, ..., location=site)` | `location=site` in each call that needs it, `light_travel_time` and `radial_velocity_correction` | A `Time` holds no place. AstroPy also uses it for TDB, which then differs by at most 2.1 microseconds |
| `np.abs(...) < 0.045` times a number | `(...).astype(f64)` | A `bool` is not a number |

## Cutouts from an image

A square around each star of a list cut from an image and written as a file of its own, with its
brightest pixel's place on the sky.

With AstroPy:

```python
import numpy as np
import astropy.units as u
from astropy.coordinates import SkyCoord
from astropy.io import fits
from astropy.nddata import Cutout2D
from astropy.stats import sigma_clipped_stats
from astropy.wcs import WCS

with fits.open("image.fits") as hdus:
    data = hdus[0].data
    header = hdus[0].header
wcs = WCS(header)
print(header["OBJECT"], data.shape)

mean, median, std = sigma_clipped_stats(data, sigma=3.0)
print(f"background {median:.3f} +- {std:.3f}")

stars = SkyCoord(ra=[150.105, 150.115] * u.deg, dec=[2.202, 2.208] * u.deg)
for i, star in enumerate(stars):
    cutout = Cutout2D(data, star, size=12 * u.arcsec, wcs=wcs)
    row, column = np.unravel_index(np.argmax(cutout.data), cutout.shape)
    peak = cutout.wcs.pixel_to_world(column, row)
    print(i, cutout.shape, row, column, peak.to_string("hmsdms", precision=2))
    print(f"  {peak.separation(star).arcsec:.3f} arcsec from the star")
    header.update(cutout.wcs.to_header())
    fits.writeto(f"cutout_{i}.fits", cutout.data, header, overwrite=True)

ny, nx = data.shape
corners = wcs.pixel_to_world([0, nx - 1], [0, ny - 1])
print(f"diagonal {corners[0].separation(corners[1]).arcmin:.4f} arcmin")
```

With Baryon:

```python
import fits
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.nddata import Cutout2D, NoOverlapError, PartialOverlapError
from astrobaryon.stats import sigma_clipped_stats
from astrobaryon.wcs import WCS, NoConvergence


def main() -> Raises[
    None,
    OSError | ValueError | KeyError | NoConvergence | NoOverlapError | PartialOverlapError,
]:
    data: Array[f64, 2] = fits.getdata("image.fits")
    header = fits.getheader("image.fits")
    wcs = WCS(header)
    field: str = header["OBJECT"]
    print(field, data.shape)

    mean, median, std = sigma_clipped_stats(data, sigma=3.0)
    print(f"background {median:.3f} +- {std:.3f}")

    stars = SkyCoord(ra=Array([150.105, 150.115]) * u.deg, dec=Array([2.202, 2.208]) * u.deg)
    for i, star in enumerate(stars):
        cutout = Cutout2D(data, star, size=12.0 * u.arcsec, wcs=wcs)
        shape = cutout.shape
        image = cutout.data.copy()
        highest = image.copy().reshape(shape[0] * shape[1]).argmax()
        row, column = highest // shape[1], highest % shape[1]
        seen = cutout.wcs
        assert seen is not None
        peak = seen.pixel_to_world(column, row)
        print(i, shape, row, column, peak.to_string("hmsdms", precision=2))
        print(f"  {peak.separation(star).arcsec:.3f} arcsec from the star")
        header["CRPIX1"] = seen.wcs.crpix[0]
        header["CRPIX2"] = seen.wcs.crpix[1]
        fits.writeto(f"cutout_{i}.fits", image, header, overwrite=True)

    ny, nx = data.shape
    corners = wcs.pixel_to_world(Array([0.0, nx - 1.0]), Array([0.0, ny - 1.0]))
    print(f"diagonal {corners[0].separation(corners[1]).arcmin:.4f} arcmin")
```

Both print:

```text
test field (64, 80)
background 100.119 +- 5.087
0 (10, 10) 5 4 10h00m25.24s +02d12m07.80s
  0.839 arcsec from the star
1 (10, 10) 4 5 10h00m27.56s +02d12m28.20s
  0.839 arcsec from the star
diagonal 2.0209 arcmin
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `with fits.open(...)` | `fits.getdata` and `fits.getheader` | A file that is read whole needs no `with`. The array's type is written down, since a file can hold any |
| `header["OBJECT"]` | `field: str = header["OBJECT"]` | A card can hold text, a number or a `bool`: the program says which |
| `np.unravel_index(np.argmax(image), shape)` | `argmax` of the image made one row, then `//` and `%` | `argmax` takes arrays of one dimension |
| `cutout.wcs.pixel_to_world(...)` | `seen = cutout.wcs`, then `assert seen is not None` | A cutout made without `wcs=` has none, so the compiler asks. The name takes the system out of `cutout`, so read its shape and data first |
| `header.update(cutout.wcs.to_header())` | `header["CRPIX1"] = seen.wcs.crpix[0]` | A cutout moves only the reference pixel |

## Printing

What a program prints is the one thing that differs everywhere a little. A quantity prints with its
unit and takes a format, `f"{speed:.2f}"`, as AstroPy's does. An angle, a time or a position is an
object of its own class, which Baryon prints as its fields and which takes no format: print the
number, `f"{angle.deg:.2f}"`, the text of `to_string()`, or `times[0].iso`. AstroPy writes an
`Angle` to six digits, and `print(angle.to(u.arcsec))` writes all of them here.

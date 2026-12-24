# Ten everyday astronomy programs

Ten short jobs, each written the way people write it with AstroPy, and then in Baryon: stack a
night's frames, follow a star that varies, match a list with a catalog, plan an observation, draw a
color-magnitude diagram, make a color picture, fit a spectral line, fold a light curve, keep units
in a table and cut a star out of an image. Take the one nearest to your own job and change it.

Every Baryon program here is built and run in CI as shown. The AstroPy programs read the same files
and print the same lines, run with AstroPy 8.0.3, Photutils 3.2.0, NumPy 2.5.5 and matplotlib
3.11.2.

| Job | Program |
| --- | --- |
| [Calibrate and stack a night's frames](#1-calibrate-and-stack-a-nights-frames) | `stack` |
| [Follow a star through the night](#2-follow-a-star-through-the-night) | `follow` |
| [Match a list of stars with a catalog](#3-match-a-list-of-stars-with-a-catalog) | `match` |
| [Plan an observation](#4-plan-an-observation) | `plan` |
| [Draw a color-magnitude diagram](#5-draw-a-color-magnitude-diagram) | `colors` |
| [Make a color picture](#6-make-a-color-picture) | `picture` |
| [Fit a spectral line](#7-fit-a-spectral-line) | `line` |
| [Find a period and fold a light curve](#8-find-a-period-and-fold-a-light-curve) | `period` |
| [Keep units in a table](#9-keep-units-in-a-table) | `table` |
| [Cut a piece out of an image](#10-cut-a-piece-out-of-an-image) | `cut` |

## What changes in every program

- The statements go in `def main()`, and `Raises[None, OSError | ValueError]` names the errors the
  program may end with. Leave one out and the compiler says which
  ([errors](../reference/errors.md)).
- A decimal number is written with its point, `sigma=3.0`: Baryon does not turn an `int` into a
  `float` in silence.
- A table's columns are named in a `Struct`, with their types and units, and read as attributes,
  `stars.parallax` ([DataFrame](../reference/dataframes.md)).
- An image read from a file says its type, `image: Array[f64, 2] = fits.getdata("m31.fits")`.
- `astropy` is `astrobaryon`, `astropy.io.fits` is `fits`, and matplotlib is `byplot`, which draws
  on axes: `ax = plt.axes()`. Plots go to a file, `ax.savefig("plot.png")`.

`baryon run` builds a program and runs it in the folder you are in, so all ten find their files
there. Its build takes a second or two. Once a program is finished, `baryon build --release stack
stack.out` makes one that starts at once.

## The files

This program makes the files the others read: frames of 128 by 128 pixels with 14 stars, one of
which varies, a catalog, a survey, a light curve and a spectrum. With files of your own, skip it.

File `make_files/main.byn`:

```python
"""Makes the files the ten examples read: a night's frames, a catalog, a survey and a spectrum."""

import astrobaryon.units as u
import fits
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import Table
from astrobaryon.time import Time
from astrobaryon.wcs import WCS
from math import exp, log10, pi, sin
from random import Generator, default_rng

SIZE: Final = 128
STARS: Final = 14


def sky_header() -> Raises[fits.Header, KeyError | ValueError | fits.VerifyError]:
    """The header of a frame of 128 by 128 pixels of 0.72 arcseconds, around (150.1, 2.2)."""
    header = fits.Header()
    header["CTYPE1"] = "RA---TAN"
    header["CTYPE2"] = "DEC--TAN"
    header["CRPIX1"] = 64.5
    header["CRPIX2"] = 64.5
    header["CRVAL1"] = 150.1
    header["CRVAL2"] = 2.2
    header["CDELT1"] = -0.0002
    header["CDELT2"] = 0.0002
    header["CUNIT1"] = "deg"
    header["CUNIT2"] = "deg"
    return header


def field(x: Array[f64, 1], y: Array[f64, 1], flux: Array[f64, 1]) -> Array[f64, 2]:
    """An image of stars of the given fluxes, each a Gaussian 2 pixels wide."""
    image = Array.zeros((SIZE, SIZE))
    for star in range(len(x)):
        for row in range(SIZE):
            for column in range(SIZE):
                r2 = (column - x[star]) ** 2 + (row - y[star]) ** 2
                image[row, column] += flux[star] / (8.0 * pi) * exp(-r2 / 8.0)
    return image


def noise(rng: InOut[Generator], sigma: float) -> Array[f64, 2]:
    """A bias level of 1000 counts with normal noise."""
    return 1000.0 + sigma * rng.standard_normal(size=(SIZE, SIZE))


def frame(
    name: str, image: Array[f64, 2], header: Owned[fits.Header], kind: str, seconds: float
) -> Raises[None, KeyError | OSError | ValueError | fits.VerifyError]:
    """Saves `image` as whole counts, with what kind of frame it is and its exposure time."""
    header["IMAGETYP"] = kind
    header["EXPTIME"] = seconds
    fits.writeto(name, image.round().astype(u16), header, overwrite=True)


class Source(Struct):
    source_id: int
    ra: Quantity[f64, u.deg]
    dec: Quantity[f64, u.deg]
    gmag: Quantity[f64, u.mag]


def main() -> Raises[None, KeyError | OSError | ValueError | fits.VerifyError]:
    rng = default_rng(2026)
    x = rng.uniform(12.0, 116.0, size=STARS)
    y = rng.uniform(12.0, 116.0, size=STARS)
    flux = 10.0 ** rng.uniform(4.0, 5.0, size=STARS)

    # The corners of a frame get less light than its middle.
    vignette = Array.ones((SIZE, SIZE))
    for row in range(SIZE):
        for column in range(SIZE):
            vignette[row, column] -= 0.3 * ((row - 64.0) ** 2 + (column - 64.0) ** 2) / 8192.0
    for i in range(3):
        frame(f"bias_{i}.fits", noise(rng, 5.0), fits.Header(), "BIAS", 0.0)
        frame(f"dark_{i}.fits", noise(rng, 5.0) + 20.0, fits.Header(), "DARK", 60.0)
        lamp = 20000.0 * vignette
        frame(f"flat_{i}.fits", noise(rng, 5.0) + rng.poisson(lamp), fits.Header(), "FLAT", 2.0)
    start = Time("2026-02-10T03:00:00")
    for i in range(6):
        now = flux.copy()
        now[0] *= 1.0 + 0.3 * sin(f64(i))  # the first star varies
        light = noise(rng, 5.0) + 20.0 + rng.poisson((field(x, y, now) + 200.0) * vignette)
        header = sky_header()
        header["DATE-OBS"] = (start + 300.0 * i * u.s).isot
        frame(f"light_{i}.fits", light, header, "LIGHT", 60.0)
    for band, share in zip(["i", "r", "g"], [1.0, 0.8, 0.5]):
        image = field(x, y, share * flux) + 2.0 * rng.standard_normal(size=(SIZE, SIZE))
        fits.writeto(f"{band}.fits", image, overwrite=True)

    # A list of our stars, and a catalog with them and 200 others.
    places = WCS(sky_header()).pixel_to_world(x, y)
    with open("mine.csv", "w") as file:
        file.write("id,ra,dec\n")
        for i in range(STARS):
            file.write(f"{i},{places[i].ra.deg:.6f},{places[i].dec.deg:.6f}\n")
    ra = 150.0 + 0.2 * rng.random(size=STARS + 200)
    dec = 2.1 + 0.2 * rng.random(size=STARS + 200)
    ra[:STARS] = places.ra.deg + 0.00005 * rng.standard_normal(size=STARS)
    dec[:STARS] = places.dec.deg + 0.00005 * rng.standard_normal(size=STARS)
    catalog = DataFrame({
        "source_id": Array.arange(1000, 1200 + STARS),
        "ra": ra * u.deg,
        "dec": dec * u.deg,
        "gmag": rng.uniform(12.0, 20.0, size=STARS + 200) * u.mag,
    })
    Table.write(catalog, "catalog.fits", overwrite=True)

    with open("survey.csv", "w") as file:
        file.write("g,r,parallax,class\n")
        for _ in range(2000):
            color = rng.uniform(-0.2, 1.6)
            distance = rng.uniform(20.0, 900.0)
            g = 1.0 + 6.0 * color + 5.0 * rng.random() + 5.0 * log10(distance / 10.0)
            kind = "STAR" if rng.random() < 0.7 else "GALAXY"
            file.write(f"{g:.4f},{g - color:.4f},{1000.0 / distance:.4f},{kind}\n")
    with open("lightcurve.csv", "w") as file:
        file.write("time,flux,error\n")
        for _ in range(400):
            day = rng.uniform(0.0, 30.0)
            bright = 1.0 + 0.1 * sin(2.0 * pi * day / 1.37) + 0.02 * rng.standard_normal()
            file.write(f"{day:.5f},{bright:.5f},0.02\n")
    with open("spectrum.txt", "w") as file:
        file.write("# wavelength flux error\n")
        for i in range(600):
            wave = 6500.0 + 0.25 * i
            line = 25.0 * exp(-0.5 * ((wave - 6569.0) / 2.2) ** 2)
            file.write(f"{wave:.2f} {10.0 + line + 0.3 * rng.standard_normal():.4f} 0.3\n")
    print("made the files of the night")
```

```text
$ baryon run make_files
made the files of the night
```


## 1. Calibrate and stack a night's frames

Take the bias and the dark out of each frame, divide by the flat field, save the clean frames, and
average them without the pixels that stand 3 standard deviations out.

With AstroPy:

```python
import numpy as np
from astropy.io import fits
from astropy.stats import sigma_clipped_stats

bias = np.median([fits.getdata(f"bias_{i}.fits") for i in range(3)], axis=0)
dark = np.median([fits.getdata(f"dark_{i}.fits") - bias for i in range(3)], axis=0)
flat = np.median([fits.getdata(f"flat_{i}.fits") - bias for i in range(3)], axis=0)
flat /= np.median(flat)

frames = []
for i in range(6):
    raw, header = fits.getdata(f"light_{i}.fits", header=True)
    image = (raw - bias - dark * header["EXPTIME"] / 60.0) / flat
    header["HISTORY"] = "bias, dark and flat corrected"
    fits.writeto(f"clean_{i}.fits", image, header, overwrite=True)
    frames.append(image)

stack, _, _ = sigma_clipped_stats(frames, sigma=3.0, axis=0)
fits.writeto("stack.fits", stack, header, overwrite=True)
for image in (frames[0], stack):
    mean, median, std = sigma_clipped_stats(image, sigma=3.0)
    print(f"sky {median:.2f}, noise {std:.2f}")
```

With Baryon:

File `stack/main.byn`:

```python
import fits
from astrobaryon.stats import sigma_clipped_stats
from stats import median


def middle(kind: str, bias: Array[f64, 2]) -> Raises[Array[f64, 2], OSError | ValueError]:
    """The median of the three frames of a kind, each less `bias`."""
    frames = Array.zeros((3, 128, 128))
    for i in range(3):
        raw: Array[f64, 2] = fits.getdata(f"{kind}_{i}.fits")
        frames[i, :, :] = raw - bias
    result = Array.zeros((128, 128))
    for row in range(128):
        for column in range(128):
            result[row, column] = median(frames[:, row, column])
    return result


def main() -> Raises[None, OSError | ValueError | KeyError | fits.VerifyError]:
    bias = middle("bias", Array.zeros((128, 128)))
    dark = middle("dark", bias)
    flat = middle("flat", bias)
    flat /= median(flat)

    frames = Array.zeros((6, 128, 128))
    header = fits.Header()
    for i in range(6):
        raw: Array[f64, 2] = fits.getdata(f"light_{i}.fits")
        header = fits.getheader(f"light_{i}.fits")
        exposure: float = header["EXPTIME"]
        image = (raw - bias - dark * exposure / 60.0) / flat
        header["HISTORY"] = "bias, dark and flat corrected"
        fits.writeto(f"clean_{i}.fits", image, header, overwrite=True)
        frames[i, :, :] = image

    stack, _, _ = sigma_clipped_stats(frames, sigma=3.0, axis=0)
    fits.writeto("stack.fits", stack, header, overwrite=True)
    for image in [frames[0, :, :].copy(), stack]:
        _, sky, noise = sigma_clipped_stats(image, sigma=3.0)
        print(f"sky {sky:.2f}, noise {noise:.2f}")
```

```text
$ baryon run stack
sky 181.15, noise 15.30
sky 181.14, noise 7.07
```

`fits.getdata` gives one thing, so the header is read with `fits.getheader`. The six frames go into
one array of three dimensions, and `middle` takes the median of the frames at each pixel. The noise
falls from 15.3 to 7.1, near the 6.2 that averaging six frames can give at best.

## 2. Follow a star through the night

Measure a star that varies and a steady one beside it in each clean frame, and plot the ratio of
their light. Clouds dim both alike, so the ratio does not show them.

With AstroPy:

```python
import astropy.units as u
import matplotlib.pyplot as plt
import numpy as np
from astropy.coordinates import SkyCoord
from astropy.io import fits
from astropy.table import Table
from astropy.time import Time
from astropy.wcs import WCS
from photutils.aperture import SkyCircularAperture, aperture_photometry

mine = Table.read("mine.csv")
pair = SkyCoord(mine["ra"][:2], mine["dec"][:2], unit="deg")
times, ratios = [], []
for i in range(6):
    image, header = fits.getdata(f"clean_{i}.fits", header=True)
    circles = SkyCircularAperture(pair, r=3.6 * u.arcsec)
    found = aperture_photometry(image - np.median(image), circles, wcs=WCS(header))
    times.append(header["DATE-OBS"])
    ratios.append(found["aperture_sum"][0] / found["aperture_sum"][1])

t = Time(times)
minutes = (t - t[0]).to_value(u.min)
for minute, ratio in zip(minutes, ratios):
    print(f"{minute:4.1f} min  {ratio:.4f}")
fig, ax = plt.subplots()
ax.plot(minutes, ratios, "o-")
ax.set_xlabel("minutes")
ax.set_ylabel("flux beside the comparison star")
fig.savefig("star.png")
```

With Baryon:

File `follow/main.byn`:

```python
import astrobaryon.units as u
import byplot as plt
import fits
from astrobaryon.coordinates import SkyCoord
from astrobaryon.time import Time
from astrobaryon.wcs import WCS
from photutils.aperture import SkyCircularAperture, aperture_photometry
from stats import median


class Star(Struct):
    id: int
    ra: float
    dec: float


def main() -> Raises[None, OSError | ValueError | KeyError]:
    mine: DataFrame[Star] = DataFrame.read_csv("mine.csv")
    pair = SkyCoord(mine.ra[:2], mine.dec[:2], unit="deg")
    times: list[str] = []
    ratios: list[float] = []
    for i in range(6):
        image: Array[f64, 2] = fits.getdata(f"clean_{i}.fits")
        header = fits.getheader(f"clean_{i}.fits")
        circles = SkyCircularAperture(pair, r=3.6 * u.arcsec)
        found = aperture_photometry(image - median(image), circles, wcs=WCS(header))
        times.append(header["DATE-OBS"])
        ratios.append(found.aperture_sum[0] / found.aperture_sum[1])

    t = Time(times)
    minutes = (t - t[0]).to_value(u.min)
    for minute, ratio in zip(minutes, ratios):
        print(f"{minute:4.1f} min  {ratio:.4f}")
    ax = plt.axes()
    ax.plot(minutes, Array(ratios), "o-")
    ax.set_xlabel("minutes")
    ax.set_ylabel("flux beside the comparison star")
    ax.savefig("star.png")
```

```text
$ baryon run follow
 0.0 min  1.4928
 5.0 min  1.8527
10.0 min  1.8160
15.0 min  1.5530
20.0 min  1.1688
25.0 min  1.0674
```

The table's row type, `Star`, says what is in `mine.csv`. A list becomes an array for the plot,
`Array(ratios)`. [Photometry with Photutils-Baryon](astronomy-photometry.md) goes further.

## 3. Match a list of stars with a catalog

Find, for each of your stars, the nearest one in a catalog, and keep those within an arcsecond.

With AstroPy:

```python
import astropy.units as u
from astropy.coordinates import SkyCoord
from astropy.table import Table

mine = Table.read("mine.csv")
catalog = Table.read("catalog.fits")
ours = SkyCoord(mine["ra"], mine["dec"], unit="deg")
theirs = SkyCoord(catalog["ra"], catalog["dec"])
index, apart, _ = ours.match_to_catalog_sky(theirs)
good = apart < 1.0 * u.arcsec
print(good.sum(), "of", len(mine), "stars matched")
for i in range(4):
    j = index[i]
    magnitude = catalog["gmag"][j]
    distance = apart[i].arcsec
    print(mine["id"][i], catalog["source_id"][j], f"{magnitude:.2f} mag, {distance:.3f} arcsec")
```

With Baryon:

File `match/main.byn`:

```python
import astrobaryon.units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import Table


class Star(Struct):
    id: int
    ra: float
    dec: float


class Source(Struct):
    source_id: int
    ra: Quantity[f64, u.deg]
    dec: Quantity[f64, u.deg]
    gmag: Quantity[f64, u.mag]


def main() -> Raises[None, OSError | ValueError | IndexError]:
    mine: DataFrame[Star] = DataFrame.read_csv("mine.csv")
    catalog: DataFrame[Source] = Table.read("catalog.fits")
    ours = SkyCoord(mine.ra, mine.dec, unit="deg")
    theirs = SkyCoord(catalog.ra, catalog.dec)
    index, apart, _ = ours.match_to_catalog_sky(theirs)
    good = apart < 1.0 * u.arcsec
    print(good.sum(), "of", len(mine), "stars matched")
    for i in range(4):
        j = index[i]
        magnitude = catalog.gmag.value[j]
        distance = apart[i].arcsec
        print(mine.id[i], catalog.source_id[j], f"{magnitude:.2f} mag, {distance:.3f} arcsec")
```

```text
$ baryon run match
14 of 14 stars matched
0 1000 15.15 mag, 0.382 arcsec
1 1001 17.25 mag, 0.264 arcsec
2 1002 15.39 mag, 0.550 arcsec
3 1003 13.56 mag, 0.371 arcsec
```

The catalog's columns keep their units, so `ra` and `dec` need no `unit=`. `.value` takes the number
out of a column with a unit.

## 4. Plan an observation

When is a target higher than 30 degrees in a dark sky, when does it stand highest, and how far away
is the Moon?

With AstroPy:

```python
import astropy.units as u
import numpy as np
from astropy.coordinates import AltAz, EarthLocation, SkyCoord, get_body, get_sun
from astropy.time import Time

target = SkyCoord("10h00m24s", "+02d12m00s")
site = EarthLocation(lat=28.76 * u.deg, lon=-17.88 * u.deg, height=2396.0 * u.m)
times = Time("2026-02-11 00:00:00") + np.linspace(-6.0, 6.0, 49) * u.hour
frame = AltAz(obstime=times, location=site)
star = target.transform_to(frame)
sun = get_sun(times).transform_to(frame)
moon = get_body("moon", times).transform_to(frame)

good = (sun.alt < -18.0 * u.deg) & (star.alt > 30.0 * u.deg)
print("observe from", times[good][0].iso, "to", times[good][-1].iso)
best = star.alt.deg.argmax()
print("highest at", times[best].iso)
print(f"altitude {star.alt[best].deg:.1f} deg, airmass {star.secz[best]:.3f}")
print(f"the Moon is {moon[best].separation(star[best]).deg:.1f} deg away")
```

With Baryon:

File `plan/main.byn`:

```python
import astrobaryon.units as u
from astrobaryon.coordinates import AltAz, EarthLocation, SkyCoord, get_body, get_sun
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    target = SkyCoord("10h00m24s", "+02d12m00s")
    site = EarthLocation(lat=28.76 * u.deg, lon=-17.88 * u.deg, height=2396.0 * u.m)
    times = Time("2026-02-11 00:00:00") + Array.linspace(-6.0, 6.0, 49) * u.hour
    frame = AltAz(obstime=times, location=site)
    star = target.transform_to(frame)
    sun = get_sun(times).transform_to(frame)
    moon = get_body("moon", times).transform_to(frame)

    good = (sun.alt < -18.0 * u.deg) & (star.alt > 30.0 * u.deg)
    print("observe from", times[good][0].iso, "to", times[good][-1].iso)
    best = star.alt.deg.argmax()
    print("highest at", times[best].iso)
    print(f"altitude {star.alt[best].deg:.1f} deg, airmass {star.secz[best]:.3f}")
    print(f"the Moon is {moon[best].separation(star[best]).deg:.1f} deg away")
```

```text
$ baryon run plan
observe from 2026-02-10 22:15:00.000 to 2026-02-11 05:30:00.000
highest at 2026-02-11 01:45:00.000
altitude 63.3 deg, airmass 1.119
the Moon is 97.1 deg away
```

Times and positions hold many values at once, as in AstroPy. [Astronomy with
AstroBaryon](astronomy.md#1-plan-a-nights-observation) plans a night step by step.

## 5. Draw a color-magnitude diagram

Choose the near stars of a survey, work out how bright each would be from 10 parsecs away, and draw
that against color.

With AstroPy:

```python
import matplotlib.pyplot as plt
import numpy as np
from astropy.table import Table

survey = Table.read("survey.csv")
stars = survey[(survey["class"] == "STAR") & (survey["parallax"] > 2.0)]
color = stars["g"] - stars["r"]
absolute = stars["g"] + 5.0 * np.log10(stars["parallax"] / 100.0)
print(len(survey), "objects,", len(stars), "near stars")
print(f"middle color {np.median(color):.3f}, brightest {absolute.min():.2f} mag")

fig, ax = plt.subplots()
points = ax.scatter(color, absolute, c=stars["parallax"], s=4.0, cmap="viridis")
fig.colorbar(points, label="parallax (mas)")
ax.set_ylim(absolute.max(), absolute.min())
ax.set_xlabel("g - r")
ax.set_ylabel("absolute g magnitude")
fig.savefig("colors.png")
```

With Baryon:

File `colors/main.byn`:

```python
import byplot as plt
from math import log10
from stats import median


class Object(Struct):
    g: float
    r: float
    parallax: float
    kind: str


def main() -> Raises[None, OSError | ValueError]:
    survey: DataFrame[Object] = DataFrame.read_csv("survey.csv", columns={"kind": "class"})
    stars = survey[(survey.kind == "STAR") & (survey.parallax > 2.0)]
    color = stars.g - stars.r
    absolute = stars.g + 5.0 * log10(stars.parallax / 100.0)
    print(len(survey), "objects,", len(stars), "near stars")
    print(f"middle color {median(color):.3f}, brightest {absolute.min():.2f} mag")

    ax = plt.axes()
    ax.scatter(color, absolute, c=stars.parallax, s=4.0, cmap="viridis")
    ax.colorbar(label="parallax (mas)")
    ax.set_ylim(absolute.max(), absolute.min())
    ax.set_xlabel("g - r")
    ax.set_ylabel("absolute g magnitude")
    ax.savefig("colors.png")
```

```text
$ baryon run colors
2000 objects, 763 near stars
middle color 0.666, brightest 0.25 mag
```

`class` is a word of the language, so the column has the name `kind` in the program, and `columns=`
says what the file calls it. `log10` is `math`'s and takes a whole array.

## 6. Make a color picture

Three images, one a band, become a picture that keeps the color of bright stars.

With AstroPy:

```python
from astropy.io import fits
from astropy.visualization import make_lupton_rgb

i, r, g = (fits.getdata(f"{band}.fits") for band in "irg")
rgb = make_lupton_rgb(i, r, g, Q=10.0, stretch=50.0, filename="stars.png")
print(rgb.shape, "brightest", rgb.max(axis=(0, 1)))
```

With Baryon:

File `picture/main.byn`:

```python
import fits
from astrobaryon.visualization import make_lupton_rgb


def main() -> Raises[None, OSError | ValueError]:
    i: Array[f64, 2] = fits.getdata("i.fits")
    r: Array[f64, 2] = fits.getdata("r.fits")
    g: Array[f64, 2] = fits.getdata("g.fits")
    rgb = make_lupton_rgb(i, r, g, Q=10.0, stretch=50.0, filename="stars.png")
    print(rgb.shape, "brightest", rgb.max(axis=(0, 1)))
```

```text
$ baryon run picture
(128, 128, 3) brightest [255 204 127]
```

The one difference is that each image says its type.

## 7. Fit a spectral line

Fit a Gaussian on a flat background to an emission line, with the error of each parameter, and turn
the line's place into a speed.

With AstroPy:

```python
import numpy as np
from astropy.modeling import models
from astropy.modeling.fitting import LevMarLSQFitter

wave, flux, error = np.loadtxt("spectrum.txt", unpack=True)
guess = models.Gaussian1D(20.0, 6568.0, 3.0) + models.Const1D(9.0)
fitter = LevMarLSQFitter()
fit = fitter(guess, wave, flux, weights=1.0 / error)
errors = np.sqrt(np.diag(fitter.fit_info["param_cov"]))
for name, value, sigma in zip(fit.param_names, fit.parameters, errors):
    print(f"{name:12} {value:9.3f} +- {sigma:.3f}")
speed = (fit.parameters[1] / 6562.8 - 1.0) * 299792.458
print(f"moving away at {speed:.1f} km/s")
```

With Baryon:

File `line/main.byn`:

```python
from astrobaryon.modeling import models
from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError
from math import sqrt


def main() -> Raises[None, OSError | ValueError | NonFiniteValueError]:
    table = Array.loadtxt("spectrum.txt")
    wave, flux, error = table[:, 0].copy(), table[:, 1].copy(), table[:, 2].copy()
    guess = models.Gaussian1D(20.0, 6568.0, 3.0) + models.Const1D(9.0)
    fitter = LevMarLSQFitter()
    fit = fitter(guess, wave, flux, weights=1.0 / error)
    info = fitter.fit_info
    if info is not None:
        covariance = info.param_cov
        if covariance is not None:
            for i, name in enumerate(fit.param_names):
                sigma = sqrt(covariance[i, i])
                print(f"{name:12} {fit.parameters[i]:9.3f} +- {sigma:.3f}")
    speed = (fit.parameters[1] / 6562.8 - 1.0) * 299792.458
    print(f"moving away at {speed:.1f} km/s")
```

```text
$ baryon run line
amplitude_0     25.240 +- 0.094
mean_0        6569.005 +- 0.009
stddev_0         2.185 +- 0.009
amplitude_1     10.008 +- 0.013
moving away at 283.5 km/s
```

`fit_info` is `None` before the first fit, and `param_cov` when the errors cannot be found, so the
program asks before it reads them. `loadtxt` gives the whole table, and `table[:, 0]` is its first
column.

## 8. Find a period and fold a light curve

Search for the period of a variable star, ask whether noise could look like that, and draw the light
curve folded at the period with the fitted wave over it.

With AstroPy:

```python
import matplotlib.pyplot as plt
import numpy as np
from astropy.table import Table
from astropy.timeseries import LombScargle

curve = Table.read("lightcurve.csv")
time, flux, error = curve["time"], curve["flux"], curve["error"]
search = LombScargle(time, flux, error)
frequency, power = search.autopower(minimum_frequency=0.05, maximum_frequency=5.0)
best = frequency[power.argmax()]
print(f"period {1.0 / best:.4f} days")
print(f"chance that noise does this: {search.false_alarm_probability(power.max()):.1e}")

phase = (time * best) % 1.0
smooth = np.linspace(0.0, 1.0, 200)
fig, ax = plt.subplots()
ax.errorbar(phase, flux, yerr=error, fmt=".")
ax.plot(smooth, search.model(smooth / best, best), "r-")
ax.set_xlabel("phase")
ax.set_ylabel("flux")
fig.savefig("folded.png")
```

With Baryon:

File `period/main.byn`:

```python
import byplot as plt
from astrobaryon.timeseries import LombScargle
from linalg import LinAlgError


class Point(Struct):
    time: float
    flux: float
    error: float


def main() -> Raises[None, OSError | ValueError | LinAlgError | RuntimeError]:
    curve: DataFrame[Point] = DataFrame.read_csv("lightcurve.csv")
    search = LombScargle(curve.time, curve.flux, curve.error)
    frequency, power = search.autopower(minimum_frequency=0.05, maximum_frequency=5.0)
    best = frequency[power.argmax()]
    print(f"period {1.0 / best:.4f} days")
    print(f"chance that noise does this: {search.false_alarm_probability(power.max()):.1e}")

    phase = (curve.time * best) % 1.0
    smooth = Array.linspace(0.0, 1.0, 200)
    ax = plt.axes()
    ax.errorbar(phase, curve.flux, yerr=curve.error, fmt=".")
    ax.plot(smooth, search.model(smooth / best, best), "r-")
    ax.set_xlabel("phase")
    ax.set_ylabel("flux")
    ax.savefig("folded.png")
```

```text
$ baryon run period
period 1.3668 days
chance that noise does this: 1.0e-208
```

`from linalg import LinAlgError` is there because the search solves equations, which can fail that
way.

## 9. Keep units in a table

Write a table with units to a FITS file, read it back and work with it.

With AstroPy:

```python
import astropy.units as u
import numpy as np
from astropy.table import QTable

galaxies = QTable({
    "name": ["M31", "M33", "M81"],
    "distance": [0.78, 0.84, 3.6] * u.Mpc,
    "mag": [3.44, 5.72, 6.94],
})
galaxies.write("galaxies.fits", overwrite=True)

back = QTable.read("galaxies.fits")
print("distances in", back["distance"].unit)
print(back["distance"].to(u.lyr))
absolute = back["mag"] - 5.0 * np.log10(back["distance"].to_value(u.pc) / 10.0)
for name, value in zip(back["name"], absolute):
    print(f"{name} {value:.2f}")
```

With Baryon:

File `table/main.byn`:

```python
import astrobaryon.units as u
from astrobaryon.table import Table
from math import log10


class Galaxy(Struct):
    name: str
    distance: Quantity[f64, u.Mpc]
    mag: float


def main() -> Raises[None, OSError | ValueError]:
    galaxies = DataFrame({
        "name": Array(["M31", "M33", "M81"]),
        "distance": Array([0.78, 0.84, 3.6]) * u.Mpc,
        "mag": Array([3.44, 5.72, 6.94]),
    })
    Table.write(galaxies, "galaxies.fits", overwrite=True)

    back: DataFrame[Galaxy] = Table.read("galaxies.fits")
    print("distances in", back.distance.unit)
    print(back.distance.to(u.lyr))
    absolute = back.mag - 5.0 * log10(back.distance.to_value(u.pc) / 10.0)
    for name, value in zip(back.name, absolute):
        print(f"{name} {value:.2f}")
```

```text
$ baryon run table
distances in Mpc
[ 2544019.7461906   2739713.57282064 11741629.59780276] lyr
M31 -21.02
M33 -18.90
M81 -20.84
```

`Table.write(galaxies, ...)` stands for `galaxies.write(...)`. A unit in the struct is checked
against the file's, and converted when it differs ([Tables for
astronomy](../reference/astrobaryon-table.md)).

## 10. Cut a piece out of an image

Take 30 by 40 arcseconds around a position, and save them with a header that still knows its place
on the sky.

With AstroPy:

```python
import astropy.units as u
from astropy.coordinates import SkyCoord
from astropy.io import fits
from astropy.nddata import Cutout2D
from astropy.wcs import WCS

image, header = fits.getdata("stack.fits", header=True)
center = SkyCoord(150.1, 2.2, unit="deg")
cut = Cutout2D(image, center, (30.0 * u.arcsec, 40.0 * u.arcsec), wcs=WCS(header))
print("shape", cut.data.shape, "from pixel", cut.origin_original)
fits.writeto("cut.fits", cut.data, cut.wcs.to_header(), overwrite=True)

corner = WCS(fits.getheader("cut.fits")).pixel_to_world(0.0, 0.0)
print("corner", corner.to_string("hmsdms", precision=2))
```

With Baryon:

File `cut/main.byn`:

```python
import astrobaryon.units as u
import fits
from astrobaryon.coordinates import SkyCoord
from astrobaryon.nddata import Cutout2D, NoOverlapError, PartialOverlapError
from astrobaryon.wcs import WCS, NoConvergence


def main() -> Raises[
    None,
    OSError | ValueError | KeyError | fits.VerifyError | NoConvergence | NoOverlapError
    | PartialOverlapError,
]:
    image: Array[f64, 2] = fits.getdata("stack.fits")
    center = SkyCoord(150.1, 2.2, unit="deg")
    around = WCS(fits.getheader("stack.fits"))
    cut = Cutout2D(image, center, (30.0 * u.arcsec, 40.0 * u.arcsec), wcs=around)
    print("shape", cut.data.shape, "from pixel", cut.origin_original)
    match cut.wcs:
        case None:
            print("the image has no place on the sky")
        case place:
            fits.writeto("cut.fits", cut.data, place.to_header(), overwrite=True)

    corner = WCS(fits.getheader("cut.fits")).pixel_to_world(0.0, 0.0)
    print("corner", corner.to_string("hmsdms", precision=2))
```

```text
$ baryon run cut
shape (42, 56) from pixel (36, 43)
corner 10h00m25.32s +02d11m45.24s
```

A cutout has a `wcs` only when it was given one, so `match` treats both cases. `main` names every
error a sky position outside the image can cause.

## When something goes wrong

- *No such file or directory*: a program looks for its files in the folder you start it from, not in
  the folder its source is in.
- *`Planck18` is a function*: a ready-made cosmology is called first, `Planck18().age(0.5)`.
- *A number where a unit is needed*: write `5.0 * u.arcsec`. The other way around, `.value` takes
  the number out of a quantity.
- *An error `main` does not name*: add it to `Raises[None, ...]`.

## Where to go next

- [Astronomy with AstroBaryon](astronomy.md), [Measuring with
  AstroBaryon](astronomy-measurements.md) and [From a raw frame to a catalog](astronomy-survey.md)
  explain longer programs step by step.
- [Moving from AstroPy](../reference/astropy-transition.md) lists what is written another way.
- [How strict the compiler is](compiler-checks.md) shows each error a Python habit meets first.

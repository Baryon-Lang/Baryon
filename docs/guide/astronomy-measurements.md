# Measuring with AstroBaryon

This page carries on from [Astronomy with AstroBaryon](astronomy.md) with the jobs that come
after the observation. First it finds the stars in an image, centres and measures them and fits
one, with Photutils-Baryon and AstroBaryon's fitters. Then it writes an observing log's times in
the formats other tools read and turns a spectral line into other units. Last it sees a star
from the Sun, the Earth and the centre of the Galaxy. As on that page, each Baryon program
builds and runs in CI exactly as shown, and each sits beside the Python program that prints the
same lines, run with AstroPy 8.0.3 and Photutils 3.1.1.

The modules are `photutils.segmentation`, `photutils.centroids`, `photutils.aperture`,
`astrobaryon.modeling`, `astrobaryon.coordinates` and, again, `astrobaryon.time` and
`astrobaryon.units`. Their reference pages, [Segmentation](../reference/photutils-segmentation.md),
[Centroids](../reference/photutils-centroids.md),
[Aperture statistics](../reference/photutils-aperture-stats.md),
[Fitting models](../reference/astrobaryon-fitting.md),
[Times and intervals](../reference/astrobaryon-time.md),
[More sky frames](../reference/sky-frames.md) and
[AstroPy's units](../reference/astrobaryon-units.md), list every name and each difference from
the Python originals.

## 1. Find, centre and measure the stars in an image

Photutils' example image holds four stars, Gaussian blobs of known size and brightness, on a
sky of 5. The program takes the sky away, adds a fixed ripple of ±3 in place of noise so that
the sky has a spread to measure, then finds every group of at least 10 pixels above three
standard deviations of the sky. It centres each star in a 21-pixel box, measures the light
within 15 pixels of the centre, and fits a two-dimensional Gaussian to the last star, the
elongated one.

File `stars/main.byn`:

```python
"""Find the stars of Photutils' example image, centre them, measure them and fit one."""

from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError
from astrobaryon.modeling.models import Gaussian2D
from photutils.aperture import ApertureStats, CircularAperture
from photutils.centroids import centroid_com, centroid_sources
from photutils.datasets import make_4gaussians_image
from photutils.segmentation import detect_sources, detect_threshold


def main() -> Raises[None, NonFiniteValueError | ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0  # take the sky level of 5 away
    for i in range(image.shape[0]):
        for j in range(image.shape[1]):
            image[i, j] += 1.5 * f64((7 * i + 3 * j) % 5 - 2)  # a ripple standing in for noise
    threshold = detect_threshold(image, 3.0)
    found = detect_sources(image, threshold, 10)
    if found is None:
        print("no stars found")
        return
    segm = found
    print("sources:", segm.labels, "areas:", segm.areas)

    n = segm.labels.shape[0]
    xs = Array.zeros(n)
    ys = Array.zeros(n)
    for k in range(n):
        xs[k] = 0.5 * f64(segm.bbox[k].ixmin + segm.bbox[k].ixmax)
        ys[k] = 0.5 * f64(segm.bbox[k].iymin + segm.bbox[k].iymax)
    x, y = centroid_sources(image, xs, ys, box_size=21, centroid_func=centroid_com)

    positions: Array[f64, 2] = Array.zeros((n, 2))
    for k in range(n):
        positions[k, 0] = x[k]
        positions[k, 1] = y[k]
    stats = ApertureStats(image, CircularAperture(positions, 15.0))
    flux = stats.sum
    fwhm = stats.fwhm
    for k in range(n):
        print(f"star {k + 1}: ({x[k]:6.2f}, {y[k]:5.2f})  flux {flux[k]:9.1f}  "
              f"FWHM {fwhm[k]:5.2f} px")

    # Fit the last star, the elongated one, with a two-dimensional Gaussian.
    x0 = 145
    y0 = 55
    columns: Array[f64, 2] = Array.zeros((31, 31))
    rows: Array[f64, 2] = Array.zeros((31, 31))
    cutout: Array[f64, 2] = Array.zeros((31, 31))
    for i in range(31):
        for j in range(31):
            columns[i, j] = f64(x0 + j)
            rows[i, j] = f64(y0 + i)
            cutout[i, j] = image[y0 + i, x0 + j]
    guess = Gaussian2D(amplitude=50.0, x_mean=x[n - 1], y_mean=y[n - 1], x_stddev=3.0,
                       y_stddev=3.0)
    star = LevMarLSQFitter()(guess, columns, rows, cutout)
    print(f"fit: amplitude {star.amplitude.value:.3f} at ({star.x_mean.value:.3f}, "
          f"{star.y_mean.value:.3f})")
    print(f"     sigma {star.x_stddev.value:.3f} by {star.y_stddev.value:.3f} px, "
          f"turned {star.theta.value:.4f} rad")
```

```text
$ baryon run stars
sources: [1 2 3 4] areas: [171 194 833 509]
star 1: (150.00, 25.00)  flux    8474.1  FWHM  7.03 px
star 2: ( 25.01, 40.00)  flux    5577.9  FWHM  9.28 px
star 3: ( 90.00, 60.00)  flux   45951.3  FWHM 13.36 px
star 4: (160.70, 69.59)  flux    8291.9  FWHM 13.98 px
fit: amplitude 49.999 at (160.000, 70.000)
     sigma 15.200 by 2.600 px, turned -0.6109 rad
```

The four stars come back in the order the image is scanned, row by row from the bottom. The fit
finds the Gaussian the image was made from: amplitude 50 at (160, 70), 15.2 by 2.6 pixels,
turned 145°, which is −35° or −0.6109 radians. The centroid of the light in a box, (160.70,
69.59), is pulled off that centre, since the star's long axis runs out of the box.

- **`detect_threshold(image, 3.0)`** is the sky's mean plus three standard deviations, measured
  after sigma clipping, as an image the size of the data; **`detect_sources`** gives a
  `SegmentationImage`, or `None` when nothing is above the threshold, so the program checks.
- **`centroid_sources(..., centroid_func=centroid_com)`** takes the centroid function as a
  value, as Photutils does; any function that takes the data and an optional mask fits.
- **`ApertureStats(image, CircularAperture(positions, 15.0))`** measures every aperture at once.
  `positions` is an `Array[f64, 2]` of x and y, one row per star, and each statistic is an
  array with one value per star.
- **`LevMarLSQFitter()(guess, columns, rows, cutout)`** fits on the pixel grid the program
  builds, as AstroPy's fitter takes `x`, `y` and `z` arrays; the result is a new model whose
  parameters hold the fit.
- **No noise from `make_4gaussians_image()`.** Its noise is drawn by Baryon's own generator,
  not NumPy's, so it would differ from Photutils' image; the ripple is the same in both
  programs.

The Python program that prints the same lines:

```python
import numpy as np
from photutils.aperture import ApertureStats, CircularAperture
from photutils.centroids import centroid_com, centroid_sources
from photutils.datasets import make_4gaussians_image
from photutils.segmentation import detect_sources, detect_threshold

image = make_4gaussians_image(noise=False) - 5.0
i, j = np.indices(image.shape)
image += 1.5 * ((7 * i + 3 * j) % 5 - 2)
threshold = detect_threshold(image, 3.0)
segm = detect_sources(image, threshold, 10)
print("sources:", segm.labels, "areas:", segm.areas)
xs = np.array([0.5 * (b.ixmin + b.ixmax) for b in segm.bbox])
ys = np.array([0.5 * (b.iymin + b.iymax) for b in segm.bbox])
x, y = centroid_sources(image, xs, ys, box_size=21, centroid_func=centroid_com)
stats = ApertureStats(image, CircularAperture(np.transpose([x, y]), 15.0))
for k in range(len(x)):
    print(f"star {k + 1}: ({x[k]:6.2f}, {y[k]:5.2f})  flux {stats.sum[k]:9.1f}  "
          f"FWHM {stats.fwhm[k].value:5.2f} px")

from astropy.modeling.fitting import LevMarLSQFitter
from astropy.modeling.models import Gaussian2D

x0, y0 = 145, 55
rows, columns = np.mgrid[y0:y0 + 31, x0:x0 + 31].astype(float)
cutout = image[y0:y0 + 31, x0:x0 + 31]
guess = Gaussian2D(amplitude=50.0, x_mean=x[-1], y_mean=y[-1], x_stddev=3.0, y_stddev=3.0)
star = LevMarLSQFitter()(guess, columns, rows, cutout)
print(f"fit: amplitude {star.amplitude.value:.3f} at ({star.x_mean.value:.3f}, "
      f"{star.y_mean.value:.3f})")
print(f"     sigma {star.x_stddev.value:.3f} by {star.y_stddev.value:.3f} px, "
      f"turned {star.theta.value:.4f} rad")
```

## 2. Write a log's times in other formats, and a line in other units

An observing log lists when each exposure started. Other tools want those times as Modified
Julian Dates, Unix or GPS seconds, day-of-year text or a decimal year, and a spectrum's line
wants a frequency, an energy or a velocity. One `Time` holds all three start times, and every
format reads all of them at once. A unit equivalency converts between kinds that a plain `.to`
refuses: a wavelength to a frequency, or a parallax to a distance.

File `log/main.byn`:

```python
"""An observing log's times in the formats other tools want, and a spectral line in other units."""

from astrobaryon import units as u
from astrobaryon.time import Time


def main() -> Raises[None, ValueError | u.UnitConversionError]:
    starts = Time(["2025-03-01 03:00:00", "2025-03-01 03:05:30", "2025-03-01 03:11:00.25"])
    print("MJD (UTC):", starts.mjd)
    print("MJD (TDB):", starts.tdb.mjd)
    print("Unix:", starts.unix[1], " GPS:", starts.gps[1])
    print("day of year:", starts.yday[2])
    print(f"decimal year: {starts.decimalyear[0]:.10f}")
    first = starts.at(0)
    print("first, in FITS:", first.fits, " as a Julian epoch:", first.jyear_str)

    # H-alpha, emitted at 656.28 nm, seen at 656.90 nm in a star's spectrum.
    rest = 656.28 * u.nm
    seen = 656.90 * u.nm
    frequency = seen.to(u.THz, equivalencies=u.spectral())
    energy = seen.to(u.eV, equivalencies=u.spectral())
    speed = seen.to(u.km / u.s, equivalencies=u.doppler_optical(rest))
    print(f"frequency: {frequency.value:.10f} THz")
    print(f"photon energy: {energy.value:.10f} eV")
    print(f"velocity: {speed.value:.10f} km / s")
    # The star's parallax, and the distance it gives.
    distance = (4.2 * u.mas).to(u.pc, equivalencies=u.parallax())
    print(f"distance: {distance.value:.10f} pc")
```

```text
$ baryon run log
MJD (UTC): [60735.125      60735.12881944 60735.13264178]
MJD (TDB): [60735.12580076 60735.1296202  60735.13344254]
Unix: 1740798330.0  GPS: 1424833548.0
day of year: 2025:060:03:11:00.250
decimal year: 2025.1619863014
first, in FITS: 2025-03-01T03:00:00.000  as a Julian epoch: J2025.163
frequency: 456.3745745167 THz
photon energy: 1.8874135855 eV
velocity: 283.2195464741 km / s
distance: 238.0952380952 pc
```

The star moves away at 283 km/s, measured from H-alpha's shift of 0.62 nm, and lies 238
parsecs off, by its parallax.

- **`Time([...])`** of a list of texts holds many times, and every member, `mjd`, `unix`,
  `yday`, `tdb` and the rest, gives an array. `starts.at(0)` is one `Time`, AstroPy's
  `starts[0]`.
- **`.to(u.THz, equivalencies=u.spectral())`** converts with AstroPy's arithmetic, so the
  digits are AstroPy's. Without `equivalencies=`, converting nanometres to terahertz is a
  compile error; with them, a pair of units no equivalency joins raises
  `u.UnitConversionError` when the program runs, so `main` lists it.
- **`u.doppler_optical(rest)`** takes the rest wavelength; `u.doppler_radio` and
  `u.doppler_relativistic` are the other two conventions, as in AstroPy.

The AstroPy program:

```python
import astropy.units as u
from astropy.time import Time

starts = Time(["2025-03-01 03:00:00", "2025-03-01 03:05:30", "2025-03-01 03:11:00.25"])
print("MJD (UTC):", starts.mjd)
print("MJD (TDB):", starts.tdb.mjd)
print("Unix:", starts.unix[1], " GPS:", starts.gps[1])
print("day of year:", starts.yday[2])
print(f"decimal year: {starts.decimalyear[0]:.10f}")
first = starts[0]
print("first, in FITS:", first.fits, " as a Julian epoch:", first.jyear_str)
rest = 656.28 * u.nm
seen = 656.90 * u.nm
frequency = seen.to(u.THz, equivalencies=u.spectral())
energy = seen.to(u.eV, equivalencies=u.spectral())
speed = seen.to(u.km / u.s, equivalencies=u.doppler_optical(rest))
print(f"frequency: {frequency.value:.10f} THz")
print(f"photon energy: {energy.value:.10f} eV")
print(f"velocity: {speed.value:.10f} km / s")
distance = (4.2 * u.mas).to(u.pc, equivalencies=u.parallax())
print(f"distance: {distance.value:.10f} pc")
```

## 3. See a star from the Sun, the Earth and the Galaxy's centre

A catalogue gives a star's place as seen from the solar system's barycentre, in ICRS. A
paper may want it as seen from the Sun or the Earth on a given night, on the ecliptic, in an
old catalogue's FK4, in supergalactic coordinates, or as x, y and z from the centre of the
Milky Way. `SkyCoord` reaches each of these frames with `transform_to` or a property.

File `sky/main.byn`:

```python
"""A star's place from the Sun, the Earth and the Galaxy's centre, and in two old catalogues."""

from astrobaryon import units as u
from astrobaryon.coordinates import FK4, GeocentricTrueEcliptic, HCRS, SkyCoord
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    vega = SkyCoord(ra=279.23473479 * u.deg, dec=38.78368896 * u.deg, distance=7.68 * u.pc)
    when = Time("2025-03-01 03:00:00")
    centred = vega.transform_to(HCRS(obstime=when))
    print(f"from the Sun: {centred.ra.degree:.10f} {centred.dec.degree:.10f}")
    seen = vega.transform_to(GeocentricTrueEcliptic(equinox="J2025", obstime=when))
    print(f"ecliptic of date: {seen.lon.degree:.10f} {seen.lat.degree:.10f}")
    old = vega.transform_to(FK4(equinox="B1950"))
    print(f"FK4, B1950: {old.ra.degree:.10f} {old.dec.degree:.10f}")
    print(f"supergalactic: {vega.supergalactic.sgl.degree:.10f}")
    galaxy = vega.galactocentric
    print(f"from the centre: {galaxy.x.value:.4f} {galaxy.y.value:.4f} {galaxy.z.value:.4f} pc")
```

```text
$ baryon run sky
from the Sun: 279.2347350682 38.7836890998
ecliptic of date: 285.6565433787 61.7256667827
FK4, B1950: 278.8147216731 38.7400146261
supergalactic: 35.3424924083
from the centre: -8119.1859 6.6967 23.3233 pc
```

Vega is 7.68 parsecs off, so seen from the Sun it moves by less than a millionth of a degree.
The Sun, and Vega with it, sits about 8.1 kiloparsecs from the centre of the Galaxy, on the
negative x side.

- **`transform_to(HCRS(obstime=when))`** moves the origin to the Sun's centre at that time,
  which only a position with a distance can do; a bare direction stops the program with a
  message saying to give it a distance.
- **`GeocentricTrueEcliptic(equinox="J2025", obstime=when)`** is the ecliptic and equinox of
  date, nutation included, seen from the Earth's centre.
- **`FK4(equinox="B1950")`** carries the E-terms of aberration that old catalogues include.
- **`vega.galactocentric`** uses AstroPy 8's default centre, distance and height of the Sun;
  `Galactocentric(...)` takes others. Its x, y and z are in the unit the distance was given in.

The AstroPy program:

```python
import astropy.units as u
from astropy.coordinates import FK4, GeocentricTrueEcliptic, HCRS, SkyCoord
from astropy.time import Time

vega = SkyCoord(ra=279.23473479 * u.deg, dec=38.78368896 * u.deg, distance=7.68 * u.pc)
when = Time("2025-03-01 03:00:00")
centred = vega.transform_to(HCRS(obstime=when))
print(f"from the Sun: {centred.ra.degree:.10f} {centred.dec.degree:.10f}")
seen = vega.transform_to(GeocentricTrueEcliptic(equinox="J2025", obstime=when))
print(f"ecliptic of date: {seen.lon.degree:.10f} {seen.lat.degree:.10f}")
old = vega.transform_to(FK4(equinox="B1950"))
print(f"FK4, B1950: {old.ra.degree:.10f} {old.dec.degree:.10f}")
print(f"supergalactic: {vega.supergalactic.sgl.degree:.10f}")
galaxy = vega.galactocentric
print(f"from the centre: {galaxy.x.value:.4f} {galaxy.y.value:.4f} {galaxy.z.value:.4f} pc")
```

## Where to go next

- [Photometry with Photutils-Baryon](astronomy-photometry.md) works through Photutils' own tasks:
  uneven skies, touching stars, apertures on the sky, profiles and galaxies.
- [Photutils' source catalogs](../reference/photutils-catalog.md) measures every source of a
  segmentation image at once.
- [Building models](../reference/astrobaryon-modeling.md) lists every model the fitters take.
- [Times and intervals](../reference/astrobaryon-time.md#many-times-at-once) lists what a `Time`
  of many times does and what it does not yet.
- [More sky frames](../reference/sky-frames.md) lists every frame, its attributes and how a
  transform chooses its path.

# Photometry with Photutils-Baryon

This page works through the tasks of Photutils' own user guide in Baryon: find and measure the
sources of an image whose sky is not flat, measure stars given by their place on the sky, follow
a star's light outward, and fit ellipses to a galaxy. It carries on from
[Measuring with AstroBaryon](astronomy-measurements.md). Each Baryon program builds and runs in
CI exactly as shown, and each sits beside the Python program that prints the same lines, run
with AstroPy 8.0.3 and Photutils 3.1.1, or 3.2.0 for the isophotes.

Every image here is made by the program itself, so there is nothing to download, and a small
fixed ripple stands in for noise so that both programs see the same pixels. To read your own
image, start from [FITS files](../reference/fits-headers.md).

Fitting the shape of a star to many stars at once, crowded ones included, has its own page with its
own example: [PSF photometry](../reference/photutils-psf-photometry.md). Building that shape from
the image's own stars is in [Effective PSFs](../reference/photutils-epsf.md).

## 1. Take away the sky and measure every source

Two of the five stars in this image touch, and the sky brightens to the right and upwards. The
program measures the sky in boxes and takes it away, smooths the image a little, finds every
group of at least 10 pixels above one and a half times the noise, splits the groups that hold
more than one star, and measures each star.

File `field/main.byn`:

```python
"""Take the sky from an image, split stars that touch and measure every source."""

from astrobaryon.convolution import KernelSizeError, convolve
from photutils.background import Background2D, MedianBackground
from photutils.datasets import make_model_image
from photutils.psf import CircularGaussianPRF
from photutils.segmentation import SourceCatalog, deblend_sources, detect_sources
from photutils.segmentation import make_2dgaussian_kernel


def main() -> Raises[None, IndexError | KernelSizeError | RuntimeError | ValueError]:
    stars = {
        "x_0": Array([30.2, 37.1, 95.4, 60.0, 101.7]),
        "y_0": Array([28.7, 31.9, 22.3, 80.6, 90.1]),
        "flux": Array([4000.0, 2500.0, 1500.0, 6000.0, 900.0]),
    }
    image = make_model_image(
        (120, 128), CircularGaussianPRF(fwhm=5.0), stars, model_shape=(31, 31),
    )
    for i in range(120):
        for j in range(128):
            image[i, j] += 20.0 + 0.02 * f64(j) + 0.01 * f64(i)  # a sky that is not flat
            image[i, j] += 0.8 * f64((7 * i + 3 * j) % 5 - 2)  # a ripple standing in for noise

    sky = Background2D(image, (30, 32), filter_size=(3, 3), bkg_estimator=MedianBackground())
    print(f"sky: {sky.background_median:.3f}, noise {sky.background_rms_median:.3f}")
    image -= sky.background
    smooth = convolve(image, make_2dgaussian_kernel(3.0, size=5))
    found = detect_sources(smooth, 1.5 * sky.background_rms, 10)
    if found is None:
        print("no sources found")
        return
    split = deblend_sources(smooth, found, 10, n_levels=32, contrast=0.001)
    print("found", found.n_labels, "groups holding", split.n_labels, "sources")
    sources = SourceCatalog(image, split, convolved_data=smooth)
    labels = sources.labels
    x = sources.x_centroid
    y = sources.y_centroid
    segment = sources.segment_flux
    kron = sources.kron_flux
    fwhm = sources.fwhm
    for k in range(split.n_labels):
        print(f"{labels[k]}: ({x[k]:6.2f}, {y[k]:6.2f})  segment {segment[k]:7.1f}  "
              f"Kron {kron[k]:7.1f}  FWHM {fwhm[k]:4.2f} px")
```

```text
$ baryon run field
sky: 21.882, noise 1.161
found 4 groups holding 5 sources
1: ( 95.42,  22.31)  segment  1474.3  Kron  1502.9  FWHM 5.30 px
2: ( 60.00,  80.60)  segment  5978.8  Kron  5986.9  FWHM 5.56 px
3: (101.75,  90.11)  segment   897.7  Kron   952.4  FWHM 5.21 px
4: ( 30.26,  28.68)  segment  4041.8  Kron  4114.8  FWHM 5.41 px
5: ( 37.26,  32.07)  segment  2386.5  Kron  2562.4  FWHM 5.19 px
```

Detection sees the touching pair as one source, so it finds four; deblending makes five. Their
labels are 4 and 5, since a source that is split gives its pieces new labels at the end.

- **`Background2D(image, (30, 32), ...)`** measures the sky in boxes of 30 rows by 32 columns,
  leaving bright pixels out by sigma clipping. `sky.background` is an image the size of the data,
  and `sky.background_rms` the noise at each pixel, which `detect_sources` takes as a threshold
  that varies across the image.
- **`detect_sources` gives `None`** when nothing is above the threshold, so the program checks
  before it uses the result. After the check, `found` is a `SegmentationImage`.
- **`SourceCatalog(image, split, convolved_data=smooth)`** finds shapes and centres on the
  smoothed image and light on the image itself, as Photutils advises. The segment flux is the
  light in the source's own pixels, and the Kron flux the light in an ellipse scaled to the
  source, which misses less of the wings.
- **The errors are declared.** `main` names each kind of error the calls can raise; leave one out
  and the compiler says which.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.convolution import convolve
from astropy.table import QTable
from photutils.background import Background2D, MedianBackground
from photutils.datasets import make_model_image
from photutils.psf import CircularGaussianPRF
from photutils.segmentation import SourceCatalog, deblend_sources, detect_sources
from photutils.segmentation import make_2dgaussian_kernel

stars = QTable({
    "x_0": [30.2, 37.1, 95.4, 60.0, 101.7], "y_0": [28.7, 31.9, 22.3, 80.6, 90.1],
    "flux": [4000.0, 2500.0, 1500.0, 6000.0, 900.0],
})
image = make_model_image((120, 128), CircularGaussianPRF(fwhm=5.0), stars, model_shape=(31, 31))
i, j = np.indices(image.shape)
image += 20.0 + 0.02 * j + 0.01 * i  # a sky that brightens to the right and upwards
image += 0.8 * ((7 * i + 3 * j) % 5 - 2)  # a ripple standing in for noise

sky = Background2D(image, (30, 32), filter_size=(3, 3), bkg_estimator=MedianBackground())
print(f"sky: {sky.background_median:.3f}, noise {sky.background_rms_median:.3f}")
image -= sky.background
smooth = convolve(image, make_2dgaussian_kernel(3.0, size=5))
found = detect_sources(smooth, 1.5 * sky.background_rms, 10)
split = deblend_sources(smooth, found, 10, n_levels=32, contrast=0.001, progress_bar=False)
print("found", found.n_labels, "groups holding", split.n_labels, "sources")
sources = SourceCatalog(image, split, convolved_data=smooth)
for k in range(split.n_labels):
    print(f"{sources.labels[k]}: ({sources.x_centroid[k]:6.2f}, {sources.y_centroid[k]:6.2f})  "
          f"segment {sources.segment_flux[k]:7.1f}  Kron {sources.kron_flux[k]:7.1f}  "
          f"FWHM {sources.fwhm[k].value:4.2f} px")
```

[Backgrounds](../reference/photutils-background.md),
[Segmentation](../reference/photutils-segmentation.md) and [Source
catalogs](../reference/photutils-catalog.md) list every option.

## 2. Measure stars given by their place on the sky

A catalogue gives right ascensions and declinations, and the image's WCS says which pixel each
one falls on. Here the apertures themselves are given on the sky, 1.6 arcseconds in radius, with
a ring from 3 to 5 arcseconds about each star to measure the sky it sits on.

File `sky/main.byn`:

```python
"""Measure two stars through apertures given on the sky, less the sky in a ring about each."""

from math import log10

from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.wcs import WCS
from photutils.aperture import ApertureStats, SkyCircularAnnulus, SkyCircularAperture
from photutils.aperture import aperture_photometry
from photutils.psf import CircularGaussianPRF


def main() -> Raises[None, ValueError]:
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    wcs.wcs.crpix = Array([50.5, 50.5])
    wcs.wcs.crval = Array([150.1163, 2.2055])
    wcs.wcs.cdelt = Array([-0.4 / 3600.0, 0.4 / 3600.0])  # 0.4 arcseconds a pixel
    stars = SkyCoord(
        ra=Array([150.1190, 150.1128]) * u.deg, dec=Array([2.2078, 2.2041]) * u.deg,
    )

    x, y = wcs.world_to_pixel(stars)
    bright = CircularGaussianPRF(flux=5000.0, x_0=x[0], y_0=y[0], fwhm=2.5)
    faint = CircularGaussianPRF(flux=800.0, x_0=x[1], y_0=y[1], fwhm=2.5)
    image: Array[f64, 2] = Array.zeros((100, 100))
    for i in range(100):
        for j in range(100):
            image[i, j] = 12.0 + 0.4 * f64((7 * i + 3 * j) % 5 - 2)  # sky and a ripple
            image[i, j] += bright(f64(j), f64(i)) + faint(f64(j), f64(i))

    circles = SkyCircularAperture(stars, r=1.6 * u.arcsec)
    rings = SkyCircularAnnulus(stars, r_in=3.0 * u.arcsec, r_out=5.0 * u.arcsec)
    table = aperture_photometry(image, circles, wcs=wcs)
    ring_stats = ApertureStats(image, rings, wcs=wcs)
    sky = ring_stats.median
    on_image = circles.to_pixel(wcs)
    area = on_image.area
    for k in range(2):
        flux = table.aperture_sum[k] - sky[k] * area
        magnitude = 25.0 - 2.5 * log10(flux)
        print(f"pixel ({x[k]:.2f}, {y[k]:.2f})  sky {sky[k]:.2f}  flux {flux:.1f}  "
              f"mag {magnitude:.3f}")
```

```text
$ baryon run sky
pixel (25.22, 70.20)  sky 12.00  flux 4989.5  mag 15.755
pixel (80.98, 36.90)  sky 12.00  flux 798.3  mag 17.745
```

The stars were made with 5000 and 800 counts, and both come back within 0.3%.

- **`wcs.world_to_pixel(stars)`** gives the x and y pixels of the positions `stars` holds as two
  arrays. The sky apertures take the same `SkyCoord`, or a list of positions.
- **The median in the ring** is a sky estimate that a faint star in the ring barely moves.
- **`circles.to_pixel(wcs)`** gives the circles in pixels, whose `area` is the sky's share: the
  sky's median times the area comes off the sum.

The Python program that prints the same lines:

```python
import astropy.units as u
import numpy as np
from astropy.coordinates import SkyCoord
from astropy.wcs import WCS
from photutils.aperture import ApertureStats, SkyCircularAnnulus, SkyCircularAperture
from photutils.aperture import aperture_photometry
from photutils.psf import CircularGaussianPRF

wcs = WCS(naxis=2)
wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
wcs.wcs.crpix = [50.5, 50.5]
wcs.wcs.crval = [150.1163, 2.2055]
wcs.wcs.cdelt = [-0.4 / 3600, 0.4 / 3600]  # 0.4 arcseconds a pixel
stars = SkyCoord([150.1190, 150.1128] * u.deg, [2.2078, 2.2041] * u.deg)

x, y = wcs.world_to_pixel(stars)
i, j = np.indices((100, 100))
image = 12.0 + 0.4 * ((7 * i + 3 * j) % 5 - 2)  # a sky of 12 and a ripple standing in for noise
image += CircularGaussianPRF(flux=5000.0, x_0=x[0], y_0=y[0], fwhm=2.5)(j, i)
image += CircularGaussianPRF(flux=800.0, x_0=x[1], y_0=y[1], fwhm=2.5)(j, i)

circles = SkyCircularAperture(stars, r=1.6 * u.arcsec)
rings = SkyCircularAnnulus(stars, r_in=3.0 * u.arcsec, r_out=5.0 * u.arcsec)
light = aperture_photometry(image, circles, wcs=wcs)["aperture_sum"]
sky = ApertureStats(image, rings, wcs=wcs).median
area = circles.to_pixel(wcs).area
for k in range(2):
    flux = light[k] - sky[k] * area
    magnitude = 25.0 - 2.5 * np.log10(flux)
    print(f"pixel ({x[k]:.2f}, {y[k]:.2f})  sky {sky[k]:.2f}  flux {flux:.1f}  mag {magnitude:.3f}")
```

[Sky apertures](../reference/photutils-sky-apertures.md) and [Aperture
statistics](../reference/photutils-aperture-stats.md) list the other shapes and statistics.

## 3. Follow a star's light outward

How wide a star is, and how large an aperture must be to hold its light, come from its profile.
The program centres a star, averages its light in rings, fits its width, and adds the light up
from the centre outward.

File `growth/main.byn`:

```python
"""Measure a star's width and how much of its light each radius holds."""

from astrobaryon.modeling.fitting import NonFiniteValueError
from astrobaryon.modeling.models import Moffat2D
from photutils.centroids import centroid_2dg
from photutils.profiles import CurveOfGrowth, RadialProfile
from photutils.psf import fit_fwhm


def main() -> Raises[None, NonFiniteValueError | RuntimeError | ValueError]:
    model = Moffat2D(amplitude=200.0, x_0=30.4, y_0=29.7, gamma=4.0, alpha=3.0)
    star: Array[f64, 2] = Array.zeros((61, 61))
    for i in range(61):
        for j in range(61):
            star[i, j] = model(f64(j), f64(i))
            star[i, j] += 0.2 * f64((7 * i + 3 * j) % 5 - 2)  # a ripple standing in for noise
    centre = centroid_2dg(star)
    x = centre[0]
    y = centre[1]
    print(f"centre: ({x:.3f}, {y:.3f})")

    edges = Array([f64(k) for k in range(26)])
    profile = RadialProfile(star, (x, y), edges)
    mean = profile.profile
    print(f"mean at 0.5, 5.5 and 10.5 px: {mean[0]:.2f} {mean[5]:.2f} {mean[10]:.2f}")
    width = fit_fwhm(star, fit_shape=(11, 11))
    print(f"FWHM: {width[0]:.2f} px")
    growth = CurveOfGrowth(star, (x, y), Array([f64(k) for k in range(1, 29)]))
    growth.normalize()
    held = growth.profile
    print(f"light within 3, 6 and 12 px: {held[2]:.4f} {held[5]:.4f} {held[11]:.4f}")
    radii = growth.calc_radius_at_ee(Array([0.5, 0.9]))
    print(f"half within {radii[0]:.3f} px, 90% within {radii[1]:.3f} px")
```

```text
$ baryon run growth
centre: (30.400, 29.700)
mean at 0.5, 5.5 and 10.5 px: 179.58 8.55 0.41
FWHM: 4.54 px
light within 3, 6 and 12 px: 0.5854 0.9044 0.9899
half within 2.601 px, 90% within 5.901 px
```

The star is a Moffat profile, 4.08 pixels wide at half its peak. The Gaussian fit gives 4.54: a
Moffat has broader wings than a Gaussian, and the fit widens to reach them. The curve of growth
needs no model, and says that a circle of 5.9 pixels holds 90% of the light.

- **`centroid_2dg(star)`** fits a Gaussian with its own tilt and gives an array of x and y.
- **`RadialProfile(star, (x, y), edges)`** takes the edges of the rings, so 26 edges make 25
  rings, the first a circle one pixel in radius.
- **`growth.normalize()`** divides by the largest value, which is all the light only if the
  largest radius reaches the sky.
- **`calc_radius_at_ee`** (ee is enclosed energy) takes an array of fractions.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.modeling.models import Moffat2D
from photutils.centroids import centroid_2dg
from photutils.profiles import CurveOfGrowth, RadialProfile
from photutils.psf import fit_fwhm

i, j = np.indices((61, 61)).astype(float)
star = Moffat2D(amplitude=200.0, x_0=30.4, y_0=29.7, gamma=4.0, alpha=3.0)(j, i)
star += 0.2 * ((7 * i + 3 * j) % 5 - 2)  # a ripple standing in for noise
x, y = centroid_2dg(star)
print(f"centre: ({x:.3f}, {y:.3f})")
profile = RadialProfile(star, (x, y), np.arange(26))
mean = profile.profile
print(f"mean at 0.5, 5.5 and 10.5 px: {mean[0]:.2f} {mean[5]:.2f} {mean[10]:.2f}")
print(f"FWHM: {fit_fwhm(star, fit_shape=(11, 11))[0]:.2f} px")
growth = CurveOfGrowth(star, (x, y), np.arange(1, 29))
growth.normalize()
held = growth.profile
print(f"light within 3, 6 and 12 px: {held[2]:.4f} {held[5]:.4f} {held[11]:.4f}")
radii = growth.calc_radius_at_ee([0.5, 0.9])
print(f"half within {radii[0]:.3f} px, 90% within {radii[1]:.3f} px")
```

[Profiles](../reference/photutils-profiles.md) lists the profiles for ellipses and squares.

## 4. Fit ellipses to a galaxy

An elliptical galaxy's light is described by ellipses of equal brightness, isophotes. The program
makes a galaxy whose answer is known, ellipticity 0.3 and a tilt of 0.6 radians (34.4 degrees), fits its
isophotes from a rough first guess, and rebuilds the galaxy from them.

File `galaxy/main.byn`:

```python
"""Fit ellipses of equal brightness to a galaxy and rebuild it from them."""

from astrobaryon import units as u
from astrobaryon.modeling.models import Sersic2D
from photutils.isophote import Ellipse, EllipseGeometry, build_ellipse_model


def main() -> Raises[None, IndexError | RuntimeError | ValueError]:
    model = Sersic2D(amplitude=40.0, r_eff=15.0, n=1.5, x_0=60.0, y_0=60.0, ellip=0.3,
                     theta=0.6)
    galaxy: Array[f64, 2] = Array.zeros((121, 121))
    for i in range(121):
        for j in range(121):
            galaxy[i, j] = model(f64(j), f64(i))

    start = EllipseGeometry(60.0, 60.0, 10.0, 0.2, 30.0 * u.deg)
    rings = Ellipse(galaxy, start).fit_image(sma_start=10.0, min_sma=2.0, max_sma=40.0, step=0.3)
    sma = rings.sma
    intensity = rings.intensity
    ellipticity = rings.ellipticity
    angle = rings.orientation.value
    for k in range(0, len(sma), 3):
        print(f"{sma[k]:5.2f} px: {intensity[k]:7.3f}, ellipticity {ellipticity[k]:.3f}, "
              f"angle {angle[k]:.1f} degrees")
    rebuilt = build_ellipse_model((121, 121), rings)
    worst = 0.0
    for i in range(121):
        for j in range(121):
            dx = f64(j) - 60.0
            dy = f64(i) - 60.0
            if 25.0 < dx * dx + dy * dy < 625.0:
                worst = max(worst, abs(rebuilt[i, j] / galaxy[i, j] - 1.0))
    print(f"rebuilt from 5 to 25 px within {100.0 * worst:.1f}%")
```

```text
$ baryon run galaxy
 2.07 px: 281.553, ellipticity 0.276, angle 35.3 degrees
 4.55 px: 172.847, ellipticity 0.294, angle 34.4 degrees
10.00 px:  75.272, ellipticity 0.298, angle 34.4 degrees
21.97 px:  18.437, ellipticity 0.300, angle 34.4 degrees
rebuilt from 5 to 25 px within 3.6%
```

Away from the centre the fit finds the ellipticity and the tilt it should. Nearer in than about
three pixels an ellipse crosses too few pixels to measure its shape as well.

- **`EllipseGeometry(60.0, 60.0, 10.0, 0.2, 30.0 * u.deg)`** is the first guess: the centre, the
  semimajor axis, the ellipticity and the tilt, an angle with its unit.
- **`fit_image(sma_start=10.0, min_sma=2.0, max_sma=40.0, step=0.3)`** starts at 10 pixels and works
  outward, then inward, each ellipse 30% larger or smaller than the last.
- **`rings.sma`, `rings.ellipticity` and the others** are arrays with one value for each ellipse.
- **`build_ellipse_model`** turns the ellipses back into an image. Taken from the data, it leaves
  what is not smooth: a disc, an arm, a cluster. More ellipses, a smaller `step`, rebuild it more
  closely.

The Python program that prints the same lines:

```python
import numpy as np
from astropy import units as u
from astropy.modeling.models import Sersic2D
from photutils.isophote import Ellipse, EllipseGeometry, build_ellipse_model

i, j = np.indices((121, 121)).astype(float)
galaxy = Sersic2D(amplitude=40.0, r_eff=15.0, n=1.5, x_0=60.0, y_0=60.0, ellip=0.3,
                  theta=0.6)(j, i)
start = EllipseGeometry(x_center=60.0, y_center=60.0, sma=10.0, ellipticity=0.2,
                        orientation=30.0 * u.deg)
rings = Ellipse(galaxy, start).fit_image(sma_start=10.0, min_sma=2.0, max_sma=40.0, step=0.3)
for ring in rings[::3]:
    print(f"{ring.sma:5.2f} px: {ring.intensity:7.3f}, ellipticity {ring.ellipticity:.3f}, "
          f"angle {ring.orientation.value:.1f} degrees")
rebuilt = build_ellipse_model(galaxy.shape, rings)
squared = (j - 60) ** 2 + (i - 60) ** 2
near = (squared > 25) & (squared < 625)
worst = np.max(np.abs(rebuilt[near] / galaxy[near] - 1))
print(f"rebuilt from 5 to 25 px within {100 * worst:.1f}%")
```

[Isophotes](../reference/photutils-isophote.md) lists every value of a fitted ellipse.

## Where to go next

- [A Photutils script in Baryon](photutils-stars.md) takes six whole programs over and lists every
  line that has to change.
- [From a raw frame to a catalog](astronomy-survey.md) puts these steps together on one image with
  galaxies, touching stars and bad pixels, and checks the answer.
- [Choosing how to measure](astronomy-choices.md) compares the ways to estimate the sky, centre a star,
  measure its width and match images of different sharpness.
- [Calibrated frames, crowded stars and spectra](astronomy-calibration.md) carries an error with
  every pixel, measures stars that overlap and fits spectral lines with a model of your own.
- [Photutils coverage](../reference/photutils-coverage.md) lists every name in Photutils and
  where it is in Baryon, for moving a program over.
- [PSF photometry](../reference/photutils-psf-photometry.md) fits stars that overlap.
- [The Photutils-Baryon benchmark](../../bench/photutils/README.md) times these steps against
  Photutils on a large image.

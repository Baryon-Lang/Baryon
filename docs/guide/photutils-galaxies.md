# A Photutils script in Baryon: galaxies

Three more whole programs, each in Python and in Baryon, after the three in
[A Photutils script in Baryon: stars](photutils-stars.md). They find the sources of an image by
their pixels and measure them into a table, fit ellipses to a galaxy, and follow a star's light
outward. [What has to change](photutils-stars.md#what-has-to-change) on that page lists the lines
that differ in all six.

Each program builds and runs in CI exactly as shown, and the Python program below it prints the same
lines with AstroPy 8.0.3 and Photutils 3.1.1, or 3.2.0 for the isophotes.

## 1. From pixels to a catalog

Circles need a list of places. *Segmentation* starts from the pixels instead: it marks every pixel
well above the sky, joins neighbours into groups, and *deblending* splits a group that holds more
than one peak. The catalog then measures each source over its own pixels, whatever its shape.

File `segments/main.byn`:

```python
"""Find the sources of an image by their pixels, split those that touch, and measure them."""

from astrobaryon.convolution import KernelSizeError, convolve
from photutils.background import Background2D, MedianBackground
from photutils.datasets import make_model_image
from photutils.psf import CircularGaussianPRF
from photutils.segmentation import SourceCatalog, SourceFinder, deblend_sources
from photutils.segmentation import detect_sources, make_2dgaussian_kernel
from photutils.utils import calc_total_error
from random import Philox


def noise_like(data: Array[f64, 2]) -> Array[f64, 2]:
    """Random numbers from 0 to 1 in the shape of `data`, as NumPy's `Philox(key=2)` draws them."""
    generator = Philox(2)
    noise = Array.zeros(data.size)
    for k in range(data.size):
        noise[k] = generator.uniform()
    return noise.reshape(data.shape).copy()


def main() -> Raises[None, IndexError | KernelSizeError | RuntimeError | ValueError]:
    shape = (120, 160)
    stars = {
        "x_0": Array([30.2, 37.6, 118.9, 50.6, 133.1]),  # the first two touch
        "y_0": Array([28.7, 31.9, 40.3, 90.6, 95.1]),
        "flux": Array([4000.0, 3000.0, 2500.0, 1200.0, 6000.0]),
    }
    rows, columns = Array.indices(shape)
    data = make_model_image(shape, CircularGaussianPRF(fwhm=5.0), stars, model_shape=(31, 31))
    data += 20.0 + 0.05 * columns + 7.0 * (noise_like(data) - 0.5)

    bkg = Background2D(data, (30, 40), filter_size=(3, 3), bkg_estimator=MedianBackground())
    print(f"background {bkg.background_median:.4f}, rms {bkg.background_rms_median:.4f}")
    data -= bkg.background
    threshold = 1.5 * bkg.background_rms
    convolved = convolve(data, make_2dgaussian_kernel(3.0, size=5))

    segment_map = detect_sources(convolved, threshold, n_pixels=10)
    if segment_map is None:
        return
    deblended = deblend_sources(convolved, segment_map, n_pixels=10, n_levels=32, contrast=0.001)
    print(f"{segment_map.n_labels} groups of pixels, {deblended.n_labels} sources")
    finder = SourceFinder(n_pixels=10)
    again = finder(convolved, threshold)
    if again is not None:
        print("in one step, the same:", (again.data == deblended.data).all())

    error = calc_total_error(data, bkg.background_rms, 10.0)
    cat = SourceCatalog(data, deblended, convolved_data=convolved, error=error)
    tbl = cat.to_table()
    for row in tbl.itertuples():
        print(f"{row.label} ({row.x_centroid:6.2f}, {row.y_centroid:5.2f})  "
              f"area {row.area:3.0f}  Kron flux {row.kron_flux:6.1f} "
              f"+- {row.kron_flux_err:.1f}")

    big = cat[cat.area > 100]
    print("larger than 100 pixels:", big.labels)
    flux, flux_err = cat.circular_photometry(5.0)
    print("in circles of 5 pixels:", flux.round(1))
    order = cat.segment_flux.argsort()[::-1].copy()
    for k in order[:2]:
        source = cat[k]
        half = source.flux_radius(0.5)[0]
        print(f"bright: {source.label[0]}, half its light within {half:.3f} pixels")
```

```text
$ baryon run segments
background 23.9793, rms 2.1095
4 groups of pixels, 5 sources
in one step, the same: True
1 (118.90, 40.28)  area 116  Kron flux 2593.4 +- 34.1
2 ( 50.65, 90.61)  area  82  Kron flux 1136.6 +- 28.5
3 (133.13, 95.10)  area 155  Kron flux 6173.2 +- 39.4
4 ( 30.30, 28.66)  area 110  Kron flux 4003.0 +- 35.1
5 ( 37.66, 31.99)  area 103  Kron flux 2956.0 +- 33.0
larger than 100 pixels: [1 3 4 5]
in circles of 5 pixels: [2366.6 1078.  5647.7 3822.1 2800.7]
bright: 3, half its light within 2.579 pixels
bright: 4, half its light within 2.550 pixels
```

- **`SourceFinder` does both steps in one**, and gives the same map.
- **`cat.to_table()`** gives a row for each source. Its areas are plain numbers, where Photutils
  gives a quantity in square pixels.
- **`cat[cat.area > 100]`** chooses sources by a mask. The result is a catalog too, and keeps their
  labels.
- **`source.label[0]`**: a catalog of one source still gives arrays, of one element, where
  Photutils gives single numbers. The type of `source.label` is known when the program is compiled,
  and the number of sources is not.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.convolution import convolve
from astropy.table import QTable
from photutils.background import Background2D, MedianBackground
from photutils.datasets import make_model_image
from photutils.psf import CircularGaussianPRF
from photutils.segmentation import SourceCatalog, SourceFinder, deblend_sources
from photutils.segmentation import detect_sources, make_2dgaussian_kernel
from photutils.utils import calc_total_error

shape = ny, nx = (120, 160)
stars = QTable()
stars["x_0"] = [30.2, 37.6, 118.9, 50.6, 133.1]  # the first two touch
stars["y_0"] = [28.7, 31.9, 40.3, 90.6, 95.1]
stars["flux"] = [4000.0, 3000.0, 2500.0, 1200.0, 6000.0]
rows, columns = np.mgrid[:ny, :nx]
noise = np.random.Generator(np.random.Philox(key=2)).random(shape)
data = make_model_image(shape, CircularGaussianPRF(fwhm=5.0), stars, model_shape=(31, 31))
data += 20.0 + 0.05 * columns + 7.0 * (noise - 0.5)

bkg = Background2D(data, (30, 40), filter_size=(3, 3), bkg_estimator=MedianBackground())
print(f"background {bkg.background_median:.4f}, rms {bkg.background_rms_median:.4f}")
data -= bkg.background
threshold = 1.5 * bkg.background_rms
convolved = convolve(data, make_2dgaussian_kernel(3.0, size=5))

segment_map = detect_sources(convolved, threshold, n_pixels=10)
deblended = deblend_sources(convolved, segment_map, n_pixels=10, n_levels=32, contrast=0.001)
print(f"{segment_map.n_labels} groups of pixels, {deblended.n_labels} sources")
finder = SourceFinder(n_pixels=10)
print("in one step, the same:", np.array_equal(finder(convolved, threshold).data, deblended.data))

error = calc_total_error(data, bkg.background_rms, 10.0)
cat = SourceCatalog(data, deblended, convolved_data=convolved, error=error)
tbl = cat.to_table()
for row in tbl:
    print(f"{row['label']} ({row['x_centroid']:6.2f}, {row['y_centroid']:5.2f})  "
          f"area {row['area'].value:3.0f}  Kron flux {row['kron_flux']:6.1f} "
          f"+- {row['kron_flux_err']:.1f}")

big = cat[cat.area.value > 100]
print("larger than 100 pixels:", big.labels)
flux, flux_err = cat.circular_photometry(5.0)
print("in circles of 5 pixels:", flux.round(1))
order = np.argsort(cat.segment_flux)[::-1]
for k in order[:2]:
    source = cat[k]
    half = source.flux_radius(0.5).value
    print(f"bright: {source.label}, half its light within {half:.3f} pixels")
```

[Image segmentation](../reference/photutils-segmentation.md) and [Source
catalogs](../reference/photutils-catalog.md) list the other measurements.

## 2. Isophotes of a galaxy

An *isophote* is a line of equal brightness. `Ellipse` starts from a rough guess, fits an ellipse
at one distance from the centre, then steps inward and outward. The ellipses give the galaxy's
brightness, shape and direction at each distance, and a smooth model of it. The guess here is wrong
on purpose, 0.5 for an ellipticity of 0.4 and 20 degrees for an angle of 40, and from 10 pixels
outward the fits find the true ones.

File `rings/main.byn`:

```python
"""Fit ellipses to a galaxy's light and rebuild the galaxy from them."""

from astrobaryon import units as u
from astrobaryon.modeling.models import Gaussian2D
from math import log, radians, sqrt
from photutils.isophote import Ellipse, EllipseGeometry, build_ellipse_model
from random import Philox


def noise_like(data: Array[f64, 2]) -> Array[f64, 2]:
    """Random numbers from 0 to 1 in the shape of `data`, as NumPy's `Philox(key=4)` draws them."""
    generator = Philox(4)
    noise = Array.zeros(data.size)
    for k in range(data.size):
        noise[k] = generator.uniform()
    return noise.reshape(data.shape).copy()


def main() -> Raises[None, IndexError | RuntimeError | ValueError]:
    galaxy = Gaussian2D(100.0, 75, 75, 20, 12, theta=radians(40.0))
    y, x = Array.indices((150, 150), dtype=f64)
    data = galaxy(x, y)
    data += 4.0 * (noise_like(data) - 0.5)

    geometry = EllipseGeometry(x_center=75, y_center=75, sma=20, ellipticity=0.5,
                               orientation=20.0 * u.deg)
    ellipse = Ellipse(data, geometry=geometry)
    isolist = ellipse.fit_image()
    print(f"{len(isolist)} ellipses, out to {isolist.sma[-1]:.1f} pixels")

    tbl = isolist.to_table()
    for row in tbl[18:50:8].itertuples():
        print(f"sma {row.sma:6.2f}  intensity {row.intensity:6.2f} +- {row.intensity_err:.2f}  "
              f"ellipticity {row.ellipticity:.3f}  angle {row.orientation:6.2f}")

    iso = isolist.get_closest(20.0)
    print(f"nearest to 20: sma {iso.sma:.3f}, centre ({iso.x_center:.2f}, {iso.y_center:.2f}), "
          f"gradient {iso.gradient:.3f}")
    good = (isolist.sma > 5) & (isolist.sma < 40)
    print(f"mean ellipticity {isolist.ellipticity[good].mean():.4f}, made with {1 - 12 / 20:.4f}")
    half = Array.interp(50.0, isolist.intensity[::-1], isolist.sma[::-1])
    print(f"half the peak at {half:.2f} pixels, made with {20 * sqrt(2 * log(2)):.2f}")

    model_image = build_ellipse_model(data.shape, isolist)
    residual = data - model_image
    print(f"spread left near the middle: {residual[50:100, 50:100].std():.3f}")
```

```text
$ baryon run rings
55 ellipses, out to 83.5 pixels
sma   2.70  intensity  99.55 +- 0.19  ellipticity 0.817  angle  95.63
sma   5.79  intensity  96.09 +- 0.14  ellipticity 0.426  angle  46.78
sma  12.42  intensity  82.75 +- 0.11  ellipticity 0.406  angle  39.91
sma  26.62  intensity  41.12 +- 0.08  ellipticity 0.399  angle  39.85
nearest to 20: sma 20.000, centre (75.05, 75.00), gradient -3.061
mean ellipticity 0.4129, made with 0.4000
half the peak at 23.54 pixels, made with 23.55
spread left near the middle: 1.133
```

- **The ellipse at 2.70 pixels** says nothing of the shape: so near the centre the light falls by
  less than the noise from one side of the ellipse to the other. Its intensity is right.
- **`Array.indices(shape, dtype=f64)`**: a model takes `f64` places, and `np.mgrid` gives whole
  numbers that NumPy converts on the way.
- **`tbl[18:50:8].itertuples()`** takes every eighth row. Angles in the table are plain
  numbers of degrees; `iso.orientation` of a single isophote is an angle with its unit, as in
  Photutils.
- **`Array.interp`** wants rising places, so both columns are read backwards, `[::-1]`, as in NumPy.

The Python program that prints the same lines:

```python
import numpy as np
from astropy import units as u
from astropy.modeling.models import Gaussian2D
from photutils.isophote import Ellipse, EllipseGeometry, build_ellipse_model

galaxy = Gaussian2D(100.0, 75, 75, 20, 12, theta=np.radians(40.0))
y, x = np.mgrid[:150, :150]
noise = np.random.Generator(np.random.Philox(key=4)).random((150, 150))
data = galaxy(x, y) + 4.0 * (noise - 0.5)

geometry = EllipseGeometry(x_center=75, y_center=75, sma=20, ellipticity=0.5,
                           orientation=20.0 * u.deg)
ellipse = Ellipse(data, geometry=geometry)
isolist = ellipse.fit_image()
print(f"{len(isolist)} ellipses, out to {isolist.sma[-1]:.1f} pixels")

tbl = isolist.to_table()
for row in tbl[18:50:8]:
    print(f"sma {row['sma']:6.2f}  "
          f"intensity {row['intensity']:6.2f} +- {row['intensity_err']:.2f}  "
          f"ellipticity {row['ellipticity']:.3f}  angle {row['orientation'].value:6.2f}")

iso = isolist.get_closest(20.0)
print(f"nearest to 20: sma {iso.sma:.3f}, centre ({iso.x_center:.2f}, {iso.y_center:.2f}), "
      f"gradient {iso.gradient:.3f}")
good = (isolist.sma > 5) & (isolist.sma < 40)
print(f"mean ellipticity {isolist.ellipticity[good].mean():.4f}, made with {1 - 12 / 20:.4f}")
half = np.interp(50.0, isolist.intensity[::-1], isolist.sma[::-1])
print(f"half the peak at {half:.2f} pixels, made with {20 * np.sqrt(2 * np.log(2)):.2f}")

model_image = build_ellipse_model(data.shape, isolist)
residual = data - model_image
print(f"spread left near the middle: {residual[50:100, 50:100].std():.3f}")
```

[Isophotes](../reference/photutils-isophote.md) lists every value of a fitted ellipse, and how
closely each matches Photutils.

## 3. A radial profile and a curve of growth

A *radial profile* is the mean brightness in thin rings around a star, and shows how sharp the image
is. A *curve of growth* is the light inside circles of growing radius, and shows how much of a star
a circle of a given size misses.

File `growth/main.byn`:

```python
"""How a star's light falls off with radius, and how much of it a circle holds."""

from astrobaryon.modeling.fitting import NonFiniteValueError
from astrobaryon.modeling.models import Gaussian2D
from math import pi
from photutils.centroids import centroid_2dg, centroid_quadratic
from photutils.profiles import CurveOfGrowth, RadialProfile
from random import Philox


def noise_like(data: Array[f64, 2]) -> Array[f64, 2]:
    """Random numbers from 0 to 1 in the shape of `data`, as NumPy's `Philox(key=3)` draws them."""
    generator = Philox(3)
    noise = Array.zeros(data.size)
    for k in range(data.size):
        noise[k] = generator.uniform()
    return noise.reshape(data.shape).copy()


def main() -> Raises[None, NonFiniteValueError | RuntimeError | ValueError]:
    model = Gaussian2D(42.1, 47.8, 52.4, 4.7, 4.7, 0)
    yy, xx = Array.indices((100, 100), dtype=f64)
    data = model(xx, yy)
    data += 8.0 * (noise_like(data) - 0.5)
    error = Array.zeros(data.shape) + 2.3

    x, y = centroid_2dg(data)
    print(f"centre by a fitted Gaussian ({x:.3f}, {y:.3f})")
    xycen = centroid_quadratic(data)
    print(f"centre by a parabola at the peak ({xycen[0]:.3f}, {xycen[1]:.3f})")

    rp = RadialProfile(data, xycen, Array.arange(21), error=error)
    for radius, value, err in zip(rp.radius[:12:3], rp.profile[:12:3], rp.profile_error[:12:3]):
        print(f"r = {radius:4.1f}  {value:6.2f} +- {err:.2f}")
    fwhm = rp.gaussian_fwhm
    if fwhm is not None:
        print(f"full width at half maximum {fwhm:.3f}")

    cog = CurveOfGrowth(data, xycen, Array.arange(1, 21), error=error)
    total = 2 * pi * 42.1 * 4.7**2
    print(f"light within 20 pixels, over the model's total: {cog.profile[-1] / total:.4f}")
    cog.normalize(method="max")
    shares = cog.calc_ee_at_radius(Array([5.0, 10.0, 15.0]))
    print("share within 5, 10 and 15 pixels:", shares.round(4))
    print("radii of 50 and 80 per cent:", cog.calc_radius_at_ee(Array([0.5, 0.8])).round(3))
```

```text
$ baryon run growth
centre by a fitted Gaussian (47.832, 52.331)
centre by a parabola at the peak (48.057, 52.643)
r =  0.5   41.84 +- 1.05
r =  3.5   31.55 +- 0.48
r =  6.5   16.70 +- 0.36
r =  9.5    5.07 +- 0.30
full width at half maximum 11.048
light within 20 pixels, over the model's total: 0.9965
share within 5, 10 and 15 pixels: [0.4286 0.8905 0.9921]
radii of 50 and 80 per cent: [5.574 8.449]
```

- **`x, y = centroid_2dg(data)`** unpacks the array of two numbers. `xycen` goes into the two
  classes whole.
- **`rp.gaussian_fwhm` can be `None`**, when no Gaussian fits the profile, so the program checks.
- **The whole-number radii** of `Array.arange(21)` are taken as they are.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.modeling.models import Gaussian2D
from photutils.centroids import centroid_2dg, centroid_quadratic
from photutils.profiles import CurveOfGrowth, RadialProfile

model = Gaussian2D(42.1, 47.8, 52.4, 4.7, 4.7, 0)
yy, xx = np.mgrid[:100, :100]
noise = np.random.Generator(np.random.Philox(key=3)).random((100, 100))
data = model(xx, yy) + 8.0 * (noise - 0.5)
error = np.zeros_like(data) + 2.3

x, y = centroid_2dg(data)
print(f"centre by a fitted Gaussian ({x:.3f}, {y:.3f})")
xycen = centroid_quadratic(data)
print(f"centre by a parabola at the peak ({xycen[0]:.3f}, {xycen[1]:.3f})")

rp = RadialProfile(data, xycen, np.arange(21), error=error)
for radius, value, err in zip(rp.radius[:12:3], rp.profile[:12:3], rp.profile_error[:12:3]):
    print(f"r = {radius:4.1f}  {value:6.2f} +- {err:.2f}")
print(f"full width at half maximum {rp.gaussian_fwhm:.3f}")

cog = CurveOfGrowth(data, xycen, np.arange(1, 21), error=error)
total = 2 * np.pi * 42.1 * 4.7**2
print(f"light within 20 pixels, over the model's total: {cog.profile[-1] / total:.4f}")
cog.normalize(method="max")
shares = cog.calc_ee_at_radius(np.array([5, 10, 15]))
print("share within 5, 10 and 15 pixels:", shares.round(4))
print("radii of 50 and 80 per cent:", cog.calc_radius_at_ee(np.array([0.5, 0.8])).round(3))
```

[Radial profiles](../reference/photutils-profiles.md) lists the other methods.

## Where to go next

- [Photometry with Photutils-Baryon](astronomy-photometry.md) explains the same tasks step by step.
- [Choosing how to measure](astronomy-choices.md) compares the ways to estimate the sky, centre a
  star and measure its width.
- [Photutils coverage](../reference/photutils-coverage.md) lists every name in Photutils and where
  it is in Baryon.

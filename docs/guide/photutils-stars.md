# A Photutils script in Baryon: stars

This page and [the next](photutils-galaxies.md) take six whole programs, each written in Python as
Photutils' user guide goes about the task, and give the same program in Baryon with as few changes
as possible. Three are here: photometry in circles with the sky measured around each star, PSF
photometry with a star's shape built from the image itself, and a crowded field. If you have a
Photutils script to bring over, start with [what has to change](#what-has-to-change).

Every Baryon program builds and runs in CI exactly as shown. The Python program below it prints the
same lines with AstroPy 8.0.3 and Photutils 3.1.1. Each makes its own image, with noise from the
generator that both languages share, so there is nothing to download. To read your own image, start
from [FITS files](../reference/fits-headers.md). To learn the steps one by one, read
[Photometry with Photutils-Baryon](astronomy-photometry.md) first.

## What has to change

Most lines carry over as they are: the imports from `photutils`, the classes, their methods and
their keyword arguments. These are the ones that do not, in all six programs:

| In Python | In Baryon | Why |
| --- | --- | --- |
| Statements at the top of the file | Inside `def main():` | A program starts in `main` |
| Nothing | `-> Raises[None, ValueError]` after `main()` | The errors a function lets through are part of its type; leave one out and the compiler names it |
| `sources = finder(data)` | The same, then `if sources is None: return` | A search that finds nothing gives `None`, and the compiler asks for the check that Python leaves to a crash |
| `np.zeros`, `np.mgrid[:ny, :nx]` | `Array.zeros`, `Array.indices((ny, nx))` | Arrays are built in, so nothing is imported. A model takes `f64` places: `Array.indices(shape, dtype=f64)` |
| `np.transpose((x, y))` | `Array.stack([x, y], axis=1)` | |
| `stars = QTable()`, then `stars["x_0"] = ...` | `stars = {"x_0": ..., "flux": ...}` | `make_model_image` takes a dictionary of columns |
| `table["x"] = x` for places to fit or cut out | `PSFInitParams(x, y)` | |
| `for row in phot:` and `row["flux_fit"]` | `for row in phot.itertuples():` and `row.flux_fit` | A table is a `DataFrame`, whose columns the compiler knows |
| `phot["mag"] = mag` | `table = phot.assign(mag=mag)` | A new column gives a table of a new type, so it takes a new name; read it by column, `table.mag[k]` |
| `phot.sort("mag")` | `phot.sort_values("mag")` | |
| `np.unique(x)`, `np.sqrt(x)`, `np.hypot(x, y)` | `x.unique()`, `sqrt(x)`, `hypot(x, y)` | The functions of `math` take arrays |
| `x = peaks["x_peak"]` | `x = peaks["x_peak"].copy()` | A name owns its value, and the table keeps the column |
| The same `finder` in two classes | `finder.copy()` in the first | Each class owns what it is given |
| `xy_bounds=2.0` | `xy_bounds=(2.0, 2.0)` | One number for each axis |
| `epsf, fitted = builder(stars)` | `epsf = builder(stars).epsf` | The result has names: `epsf` and `fitted_stars` |
| `catalog.area.value` | `catalog.area` | Areas and radii in pixels are plain numbers |
| `np.random.Generator(np.random.Philox(key=1))` | `Philox(1)` from `random` | The same numbers, drawn one at a time |

## 1. Circles with a local sky

The sky brightens to the right, so one number for the whole image would favour the stars on that
side. The program finds the stars, adds up the light in a circle around each, takes away the
median of a ring around it, and turns the result into magnitudes and signal-to-noise ratios.

File `aperture/main.byn`:

```python
"""Find the stars of an image and measure each against the sky around it."""

from math import log10

from astrobaryon.stats import SigmaClip, mad_std, sigma_clipped_stats
from photutils.aperture import ApertureStats, CircularAnnulus, CircularAperture
from photutils.aperture import aperture_photometry
from photutils.datasets import make_model_image
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF
from photutils.utils import calc_total_error
from random import Philox


def noise_like(data: Array[f64, 2]) -> Array[f64, 2]:
    """Random numbers from 0 to 1 in the shape of `data`, as NumPy's `Philox(key=1)` draws them."""
    generator = Philox(1)
    noise = Array.zeros(data.size)
    for k in range(data.size):
        noise[k] = generator.uniform()
    return noise.reshape(data.shape).copy()


def main() -> Raises[None, RuntimeError | ValueError]:
    shape = (120, 160)
    stars = {
        "x_0": Array([30.2, 71.4, 118.9, 50.6, 133.1]),
        "y_0": Array([28.7, 81.9, 40.3, 60.6, 95.1]),
        "flux": Array([4000.0, 9000.0, 2500.0, 1200.0, 6000.0]),
    }
    rows, columns = Array.indices(shape)
    data = make_model_image(shape, CircularGaussianPRF(fwhm=4.0), stars, model_shape=(31, 31))
    data += 20.0 + 0.05 * columns + 7.0 * (noise_like(data) - 0.5)  # an uneven sky, and noise

    mean, median, std = sigma_clipped_stats(data, sigma=3.0)
    print(f"mean {mean:.4f}, median {median:.4f}, std {std:.4f}")
    bkg_sigma = mad_std(data)
    daofind = DAOStarFinder(fwhm=4.0, threshold=5.0 * bkg_sigma)
    sources = daofind(data - median)
    if sources is None:
        return

    positions = Array.stack([sources["x_centroid"], sources["y_centroid"]], axis=1)
    aperture = CircularAperture(positions, r=5.0)
    annulus = CircularAnnulus(positions, r_in=10.0, r_out=15.0)
    error = calc_total_error(data - median, Array.fill(shape, bkg_sigma), 10.0)
    phot = aperture_photometry(data, aperture, error=error)

    bkg_stats = ApertureStats(data, annulus, sigma_clip=SigmaClip(sigma=3.0))
    flux = phot["aperture_sum"] - bkg_stats.median * aperture.area
    snr = flux / phot["aperture_sum_err"]
    mag = 25.0 - 2.5 * log10(flux)
    table = phot.assign(flux=flux, snr=snr, mag=mag).sort_values("mag")
    for k in range(len(table)):
        print(f"star {table.id[k]} at ({table.x_center[k]:6.2f}, {table.y_center[k]:5.2f})  "
              f"flux {table.flux[k]:7.1f}  mag {table.mag[k]:.3f}  S/N {table.snr[k]:.0f}")
    print("brighter than S/N 50:", len(table[table["snr"] > 50]))

    masks = aperture.to_mask(method="center")
    cutout = masks[0].multiply(data)
    if cutout is not None:
        print(cutout.shape, f"{cutout.sum():.2f}")
```

```text
$ baryon run aperture
mean 24.0256, median 24.0153, std 3.1013
star 4 at ( 71.42, 81.90)  flux  8832.8  mag 15.135  S/N 214
star 5 at (133.10, 95.08)  flux  5898.3  mag 15.573  S/N 156
star 1 at ( 30.22, 28.71)  flux  3945.0  mag 16.010  S/N 114
star 2 at (118.90, 40.30)  flux  2452.8  mag 16.526  S/N 74
star 3 at ( 50.57, 60.58)  flux  1210.2  mag 17.293  S/N 39
brighter than S/N 50: 4
(11, 11) 5631.08
```

- **`aperture_photometry` gives a table**, as Photutils' does, with `id`, `x_center`, `y_center`,
  `aperture_sum` and, where `error=` is given, `aperture_sum_err`. Without it that column holds
  NaN.
- **`phot.assign(...)` adds the columns.** `table` has eight, and is sorted by the last. Its rows
  are read by column, `table.mag[k]`, since `itertuples` needs a class that names the columns.
- **`masks[0].multiply(data)` can be `None`**, for a circle that misses the image.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.stats import SigmaClip, mad_std, sigma_clipped_stats
from astropy.table import QTable
from photutils.aperture import ApertureStats, CircularAnnulus, CircularAperture
from photutils.aperture import aperture_photometry
from photutils.datasets import make_model_image
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF
from photutils.utils import calc_total_error

shape = ny, nx = (120, 160)
stars = QTable()
stars["x_0"] = [30.2, 71.4, 118.9, 50.6, 133.1]
stars["y_0"] = [28.7, 81.9, 40.3, 60.6, 95.1]
stars["flux"] = [4000.0, 9000.0, 2500.0, 1200.0, 6000.0]
rows, columns = np.mgrid[:ny, :nx]
noise = np.random.Generator(np.random.Philox(key=1)).random(shape)
data = make_model_image(shape, CircularGaussianPRF(fwhm=4.0), stars, model_shape=(31, 31))
data += 20.0 + 0.05 * columns + 7.0 * (noise - 0.5)  # an uneven sky, and noise

mean, median, std = sigma_clipped_stats(data, sigma=3.0)
print(f"mean {mean:.4f}, median {median:.4f}, std {std:.4f}")
bkg_sigma = mad_std(data)
daofind = DAOStarFinder(fwhm=4.0, threshold=5.0 * bkg_sigma)
sources = daofind(data - median)

positions = np.transpose((sources["x_centroid"], sources["y_centroid"]))
aperture = CircularAperture(positions, r=5.0)
annulus = CircularAnnulus(positions, r_in=10.0, r_out=15.0)
error = calc_total_error(data - median, np.full(shape, bkg_sigma), 10.0)
phot = aperture_photometry(data, aperture, error=error)

bkg_stats = ApertureStats(data, annulus, sigma_clip=SigmaClip(sigma=3.0))
phot["flux"] = phot["aperture_sum"] - bkg_stats.median * aperture.area
phot["snr"] = phot["flux"] / phot["aperture_sum_err"]
phot["mag"] = 25.0 - 2.5 * np.log10(phot["flux"])
phot.sort("mag")
for row in phot:
    print(f"star {row['id']} at ({row['x_center']:6.2f}, {row['y_center']:5.2f})  "
          f"flux {row['flux']:7.1f}  mag {row['mag']:.3f}  S/N {row['snr']:.0f}")
print("brighter than S/N 50:", len(phot[phot["snr"] > 50]))

masks = aperture.to_mask(method="center")
cutout = masks[0].multiply(data)
print(cutout.shape, f"{cutout.sum():.2f}")
```

[Apertures](../reference/photutils-aperture.md) and [statistics in
apertures](../reference/photutils-aperture-stats.md) list what else each can do.

## 2. PSF photometry with a shape built from the image

A star's light spreads in the same way everywhere in this image, but the program is not told how.
It cuts out 25 stars, builds their common shape on a grid twice as fine as the pixels, an
*effective PSF*, and fits that shape to every star. The true fluxes are known here, so the last
lines check the answer: 0.26 per cent low on average, with a spread of 0.15 per cent.

File `psf/main.byn`:

```python
"""Build the shape of a star from an image's own stars, then fit it to every one of them."""

from astrobaryon.modeling.fitting import NonFiniteValueError
from astrobaryon.nddata import NDData
from astrobaryon.stats import sigma_clipped_stats
from math import hypot, sqrt
from photutils.background import LocalBackground, MMMBackground
from photutils.datasets import make_model_image
from photutils.detection import DAOStarFinder, find_peaks
from photutils.psf import CircularGaussianPRF, EPSFBuilder, PSFInitParams, PSFPhotometry
from photutils.psf import SourceGrouper, extract_stars
from random import Philox


def drawn(generator: InOut[Philox], count: int) -> Array[f64, 1]:
    """The next `count` numbers from 0 to 1, as NumPy's `random(count)` gives them."""
    numbers = Array.zeros(count)
    for k in range(count):
        numbers[k] = generator.uniform()
    return numbers


def main() -> Raises[None, NonFiniteValueError | RuntimeError | ValueError]:
    shape = (160, 160)
    draw = Philox(5)
    stars = {  # five rows of five stars, each a little off the grid
        "x_0": 22.0 + 29.0 * (Array.arange(25) % 5) + 4.0 * drawn(draw, 25),
        "y_0": 22.0 + 29.0 * (Array.arange(25) // 5) + 4.0 * drawn(draw, 25),
        "flux": 1000.0 + 9000.0 * drawn(draw, 25),
    }
    data = make_model_image(shape, CircularGaussianPRF(fwhm=3.2), stars, model_shape=(25, 25))
    data += 15.0 + 3.0 * (drawn(draw, data.size).reshape(shape) - 0.5)
    mean, median, std = sigma_clipped_stats(data, sigma=2.0)
    data -= median

    size = 25
    half = (size - 1) / 2
    peaks = find_peaks(data, threshold=40.0)
    if peaks is None:
        return
    x, y = peaks["x_peak"].copy(), peaks["y_peak"].copy()
    inside = (x > half) & (x < shape[1] - 1 - half) & (y > half) & (y < shape[0] - 1 - half)
    table = PSFInitParams(x[inside], y[inside])
    cutouts = extract_stars(NDData(data=data), table, size=size)
    builder = EPSFBuilder(oversampling=2, maxiters=5)
    epsf = builder(cutouts).epsf
    print(f"an ePSF of {epsf.data.shape} samples from {len(cutouts)} stars")

    psfphot = PSFPhotometry(
        epsf,
        (7, 7),
        finder=DAOStarFinder(6.0 * std, 3.2),
        grouper=SourceGrouper(min_separation=12),
        local_bkg_estimator=LocalBackground(8, 12, bkg_estimator=MMMBackground()),
        aperture_radius=5,
    )
    error = sqrt(abs(data) / 50.0 + 1.0)
    phot = psfphot(data, error=error)
    if phot is None:
        return
    for row in phot[:4].itertuples():
        print(f"star {row.id} at ({row.x_fit:.3f}, {row.y_fit:.3f})  "
              f"flux {row.flux_fit:.1f} +- {row.flux_err:.1f}")

    ratios: list[f64] = []
    for row in phot.itertuples():
        distance = hypot(stars["x_0"] - row.x_fit, stars["y_0"] - row.y_fit)
        best = distance.argmin()
        ratios.append(row.flux_fit / stars["flux"][best])
    ratio = Array(ratios)
    print(f"{len(ratio)} fluxes over the true ones: {ratio.mean():.4f} +- {ratio.std():.4f}")
    residual = psfphot.make_residual_image(data)
    print(f"spread before {data.std():.3f}, after {residual.std():.3f}")
```

```text
$ baryon run psf
an ePSF of (51, 51) samples from 25 stars
star 1 at (80.829, 22.286)  flux 5046.1 +- 11.7
star 2 at (138.992, 22.544)  flux 5860.7 +- 12.5
star 3 at (53.357, 24.403)  flux 2095.6 +- 8.6
star 4 at (110.772, 25.224)  flux 6729.4 +- 13.2
25 fluxes over the true ones: 0.9974 +- 0.0015
spread before 33.476, after 0.926
```

- **`x, y = peaks[...].copy(), peaks[...].copy()`** copies two columns. The mask `inside` then
  leaves out the stars too close to an edge for a cutout.
- **`drawn` takes the generator as `InOut[Philox]`**, since drawing a number changes it. The
  caller's `draw` goes on from where the function stopped, as in Python.
- **`stars` keeps working after `make_model_image`**, which only reads it.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.nddata import NDData
from astropy.stats import sigma_clipped_stats
from astropy.table import QTable, Table
from photutils.background import LocalBackground, MMMBackground
from photutils.datasets import make_model_image
from photutils.detection import DAOStarFinder, find_peaks
from photutils.psf import CircularGaussianPRF, EPSFBuilder, PSFPhotometry
from photutils.psf import SourceGrouper, extract_stars

shape = (160, 160)
draw = np.random.Generator(np.random.Philox(key=5))
stars = QTable()  # five rows of five stars, each a little off the grid
stars["x_0"] = 22.0 + 29.0 * (np.arange(25) % 5) + 4.0 * draw.random(25)
stars["y_0"] = 22.0 + 29.0 * (np.arange(25) // 5) + 4.0 * draw.random(25)
stars["flux"] = 1000.0 + 9000.0 * draw.random(25)
data = make_model_image(shape, CircularGaussianPRF(fwhm=3.2), stars, model_shape=(25, 25))
data += 15.0 + 3.0 * (draw.random(shape) - 0.5)
mean, median, std = sigma_clipped_stats(data, sigma=2.0)
data -= median

size = 25
half = (size - 1) / 2
peaks = find_peaks(data, threshold=40.0)
x, y = peaks["x_peak"], peaks["y_peak"]
inside = (x > half) & (x < shape[1] - 1 - half) & (y > half) & (y < shape[0] - 1 - half)
table = Table()
table["x"] = x[inside]
table["y"] = y[inside]
cutouts = extract_stars(NDData(data=data), table, size=size)
builder = EPSFBuilder(oversampling=2, maxiters=5)
epsf, fitted = builder(cutouts)
print(f"an ePSF of {epsf.data.shape} samples from {len(cutouts)} stars")

psfphot = PSFPhotometry(
    epsf,
    (7, 7),
    finder=DAOStarFinder(6.0 * std, 3.2),
    grouper=SourceGrouper(min_separation=12),
    local_bkg_estimator=LocalBackground(8, 12, bkg_estimator=MMMBackground()),
    aperture_radius=5,
)
error = np.sqrt(np.abs(data) / 50.0 + 1.0)
phot = psfphot(data, error=error)
for row in phot[:4]:
    print(f"star {row['id']} at ({row['x_fit']:.3f}, {row['y_fit']:.3f})  "
          f"flux {row['flux_fit']:.1f} +- {row['flux_err']:.1f}")

ratios = []
for row in phot:
    distance = np.hypot(stars["x_0"] - row["x_fit"], stars["y_0"] - row["y_fit"])
    best = np.argmin(distance)
    ratios.append(row["flux_fit"] / stars["flux"][best])
print(f"{len(ratios)} fluxes over the true ones: {np.mean(ratios):.4f} +- {np.std(ratios):.4f}")
residual = psfphot.make_residual_image(data)
print(f"spread before {data.std():.3f}, after {residual.std():.3f}")
```

[Effective PSFs](../reference/photutils-epsf.md) and [PSF
photometry](../reference/photutils-psf-photometry.md) list every argument.

## 3. A crowded field

150 stars share 100 by 100 pixels, so many hide in the light of a neighbour. One pass finds 74.
`IterativePSFPhotometry` fits those, subtracts them, searches what is left, and fits the old and
the new together. Three passes find 125, and the spread of what is left falls from 53.55 to 10.25.
Where the places are known from a better image, holding them fixed measures all 150 stars, to
about 11 counts out of 300 to 3000.

File `crowd/main.byn`:

```python
"""Measure stars that overlap: fit them in groups, subtract them, and look again."""

from astrobaryon.modeling.fitting import NonFiniteValueError
from photutils.background import LocalBackground, MADStdBackgroundRMS, MMMBackground
from photutils.datasets import make_model_image
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, IterativePSFPhotometry, PSFInitParams
from photutils.psf import PSFPhotometry, SourceGrouper
from random import Philox


def drawn(generator: InOut[Philox], count: int) -> Array[f64, 1]:
    """The next `count` numbers from 0 to 1, as NumPy's `random(count)` gives them."""
    numbers = Array.zeros(count)
    for k in range(count):
        numbers[k] = generator.uniform()
    return numbers


def main() -> Raises[None, NonFiniteValueError | RuntimeError | ValueError]:
    shape = (100, 100)
    draw = Philox(6)
    stars = {
        "x_0": 8.0 + 84.0 * drawn(draw, 150),
        "y_0": 8.0 + 84.0 * drawn(draw, 150),
        "flux": 300.0 + 2700.0 * drawn(draw, 150),
    }
    psf_model = CircularGaussianPRF(flux=1, fwhm=2.7)
    data = make_model_image(shape, psf_model, stars, model_shape=(15, 15))
    data += 4.0 * (drawn(draw, data.size).reshape(shape) - 0.5)
    error = Array.ones(shape)

    std = MADStdBackgroundRMS()(data)
    finder = DAOStarFinder(6.0 * std, 2.0)
    grouper = SourceGrouper(min_separation=5)
    basic = PSFPhotometry(psf_model, (5, 5), finder=finder.copy(), grouper=grouper,
                          aperture_radius=4, xy_bounds=(2.0, 2.0))
    once = basic(data, error=error)
    if once is None:
        return
    print(f"{len(stars["x_0"])} stars, {len(once)} found in one pass, "
          f"largest group {once["group_size"].max()}")

    psfphot = IterativePSFPhotometry(
        psf_model,
        (5, 5),
        finder=finder,
        grouper=grouper,
        local_bkg_estimator=LocalBackground(5, 10, bkg_estimator=MMMBackground()),
        aperture_radius=4,
        mode="all",
        maxiters=3,
        sub_shape=(9, 9),
        xy_bounds=(2.0, 2.0),
    )
    phot = psfphot(data, error=error)
    if phot is None:
        return
    print(f"{len(phot)} after passes", phot["iter_detected"].unique())
    late = phot[phot["iter_detected"] > 1]
    for row in late[:3].itertuples():
        print(f"found late: ({row.x_fit:.2f}, {row.y_fit:.2f})  flux {row.flux_fit:.0f}")
    residual = psfphot.make_residual_image(data, psf_shape=(9, 9))
    print(f"spread before {data.std():.2f}, after {residual.std():.2f}")

    forced_model = CircularGaussianPRF(flux=1, fwhm=2.7)
    forced_model.x_0.fixed = True
    forced_model.y_0.fixed = True
    places = PSFInitParams(stars["x_0"].copy(), stars["y_0"].copy())
    forced = PSFPhotometry(forced_model, (5, 5), grouper=grouper, aperture_radius=4)
    known = forced(data, error=error, init_params=places)
    if known is None:
        return
    off = known["flux_fit"] - stars["flux"]
    print(f"with the places known, flux less the true flux: {off.mean():.2f} +- {off.std():.2f}")
```

```text
$ baryon run -W ignore crowd
150 stars, 74 found in one pass, largest group 2
125 after passes [1 2 3]
found late: (65.56, 9.37)  flux 776
found late: (36.26, 10.35)  flux 2050
found late: (53.63, 12.88)  flux 1666
spread before 53.55, after 10.25
with the places known, flux less the true flux: 1.70 +- 10.67
```

- **`-W ignore` hides a warning.** A few of the closest pairs do not settle, and both languages
  warn that `One or more fit(s) may not have converged`. The `flags` column says which.
- **`finder.copy()`** goes into the first class because the second needs a finder too.
- **`phot[phot["iter_detected"] > 1]`** takes rows by a mask, as in AstroPy or pandas.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.table import QTable
from photutils.background import LocalBackground, MADStdBackgroundRMS, MMMBackground
from photutils.datasets import make_model_image
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, IterativePSFPhotometry, PSFPhotometry
from photutils.psf import SourceGrouper

shape = (100, 100)
draw = np.random.Generator(np.random.Philox(key=6))
stars = QTable()
stars["x_0"] = 8.0 + 84.0 * draw.random(150)
stars["y_0"] = 8.0 + 84.0 * draw.random(150)
stars["flux"] = 300.0 + 2700.0 * draw.random(150)
psf_model = CircularGaussianPRF(flux=1, fwhm=2.7)
data = make_model_image(shape, psf_model, stars, model_shape=(15, 15))
data += 4.0 * (draw.random(shape) - 0.5)
error = np.ones(shape)

std = MADStdBackgroundRMS()(data)
finder = DAOStarFinder(6.0 * std, 2.0)
grouper = SourceGrouper(min_separation=5)
basic = PSFPhotometry(psf_model, (5, 5), finder=finder, grouper=grouper, aperture_radius=4,
                      xy_bounds=2.0)
once = basic(data, error=error)
print(f"{len(stars)} stars, {len(once)} found in one pass, "
      f"largest group {once['group_size'].max()}")

psfphot = IterativePSFPhotometry(
    psf_model,
    (5, 5),
    finder=finder,
    grouper=grouper,
    local_bkg_estimator=LocalBackground(5, 10, bkg_estimator=MMMBackground()),
    aperture_radius=4,
    mode="all",
    maxiters=3,
    sub_shape=(9, 9),
    xy_bounds=2.0,
)
phot = psfphot(data, error=error)
print(f"{len(phot)} after passes", np.unique(phot["iter_detected"]))
late = phot[phot["iter_detected"] > 1]
for row in late[:3]:
    print(f"found late: ({row['x_fit']:.2f}, {row['y_fit']:.2f})  flux {row['flux_fit']:.0f}")
residual = psfphot.make_residual_image(data, psf_shape=(9, 9))
print(f"spread before {data.std():.2f}, after {residual.std():.2f}")

forced_model = CircularGaussianPRF(flux=1, fwhm=2.7)
forced_model.x_0.fixed = True
forced_model.y_0.fixed = True
places = QTable()
places["x"] = stars["x_0"]
places["y"] = stars["y_0"]
forced = PSFPhotometry(forced_model, (5, 5), grouper=grouper, aperture_radius=4)
known = forced(data, error=error, init_params=places)
off = known["flux_fit"] - stars["flux"]
print(f"with the places known, flux less the true flux: {off.mean():.2f} +- {off.std():.2f}")
```

## Where to go next

- [A Photutils script in Baryon: galaxies](photutils-galaxies.md) has the other three programs.
- [Photutils coverage](../reference/photutils-coverage.md) lists every name in Photutils and where
  it is in Baryon.
- [Baryon for NumPy users](numpy.md) does the same for NumPy.

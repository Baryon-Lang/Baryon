# Photutils' peak and star finding

`photutils.detection` finds the peaks and stars of an image. It is Photutils-Baryon's port of
Photutils 3.1.1's module of the same name (roadmap 4.7.8). Every name and argument is Photutils',
every peak it finds is Photutils' pixel with Photutils' value on every platform, and every star it
measures has Photutils' numbers to the last bit. `find_peaks`, `DAOStarFinder`, `IRAFStarFinder`
and `StarFinder` are built.

```python
from photutils.datasets import make_4gaussians_image
from photutils.detection import find_peaks


def main() -> Raises[None, RuntimeError | ValueError]:
    image = make_4gaussians_image(False)
    peaks = find_peaks(image, 12.0, box_size=11)
    if peaks is not None:
        print(peaks)
```

This prints the four stars of Photutils' example image, the brightest at column 90, row 60:

```text
   id  x_peak  y_peak  peak_value
0   1     150      25       155.0
1   2      25      40        75.0
2   3      90      60       215.0
3   4     160      70        55.0
```

## `find_peaks`

`find_peaks(data, threshold, *, box_size=3, footprint=None, mask=None, border=None,
n_peaks=None, min_separation=None)` returns the pixels that are the largest in their
neighbourhood and above `threshold`, as a [`DataFrame[Peak]`](dataframes.md), or `None` when it
finds none.

- **The neighbourhood** of a pixel is the `box_size` box about it, `(rows, columns)` or one
  number for a square, or the True pixels of `footprint` about it, which takes the place of the
  box. A pixel is a peak when it equals the largest pixel of its neighbourhood, SciPy's
  [`maximum_filter`](ndimage.md) with `mode="constant"`, so past the image counts as 0. Equal
  pixels in one neighbourhood are all peaks.
- **`threshold`** is one number, or an image of `data`'s shape with a threshold for each pixel.
  A peak must be strictly above it.
- **`mask`**, True where a pixel is left out, and NaN and infinite pixels are first set to the
  smallest other pixel, so they neither are peaks nor hide a peak beside them.
- **`border`** leaves out that many rows and columns at each edge; `(rows, columns)` gives each its
  own number, without `centroid_func` and `wcs`.
- **`n_peaks`** keeps only that many peaks, the largest, largest first. Without it the peaks
  are in row order: by row, then by column.
- **`min_separation`** makes the neighbourhood the circle of that radius instead, and thins
  equal peaks so that every two peaks are further apart than `min_separation`. Each connected
  plateau of equal peak pixels, such as a saturated star, becomes its pixel nearest the
  plateau's centroid; then, of equal peaks `min_separation` or closer, the one of the largest
  plateau is kept, the first in row order for plateaus of one size. Photutils' Notes give the
  whole rule.

The frame has Photutils' columns:

| Column | Holds |
| --- | --- |
| `id` | `1, 2, 3, ...` in the frame's order, `int` |
| `x_peak`, `y_peak` | The peak pixel's column and row, `int` |
| `peak_value` | The peak pixel's value, `f64`; a masked, NaN or infinite pixel is never a peak |

It returns `None` for an image whose pixels are all equal. It raises `ValueError` for an empty
image, a mask or threshold image not of `data`'s shape, a negative `border` or
`min_separation`, or `n_peaks` below 1, each with Photutils' message, and
[`maximum_filter`'s](ndimage.md) errors for a box size below 1 or an all-False footprint.

### A centroid beside each peak

A peak is a whole pixel; the star's centre rarely is. With `centroid_func`, `find_peaks` also
measures a centroid about each peak and returns a `DataFrame[CentroidedPeak]`, the same rows with
two more columns, `x_centroid` and `y_centroid`:

```python
from math import exp

from photutils.centroids import centroid_2dg
from photutils.detection import find_peaks


def main() -> Raises[None, RuntimeError | ValueError]:
    image: Array[f64, 2] = Array.zeros((40, 60))
    for y in range(40):
        for x in range(60):
            first = (float(x) - 20.3) ** 2 + (float(y) - 14.8) ** 2
            second = (float(x) - 41.6) ** 2 + (float(y) - 27.45) ** 2
            image[y, x] = 90.0 * exp(-first / 8.0) + 50.0 * exp(-second / 8.0)
    peaks = find_peaks(image, 10.0, box_size=11, centroid_func=centroid_2dg)
    if peaks is not None:
        for k in range(len(peaks)):
            print(f"{peaks.x_peak[k]} {peaks.y_peak[k]} "
                  f"{peaks.x_centroid[k]:.3f} {peaks.y_centroid[k]:.3f}")
```

```text
20 15 20.300 14.800
42 27 41.600 27.450
```

- **`centroid_func`** is a function of an image and a mask, such as `centroid_com`, or of an image,
  its errors and a mask, such as `centroid_1dg` and `centroid_2dg`, that returns `(x, y)`. For
  `centroid_quadratic`, or a centroid with arguments of its own, write a small function that calls
  it, as [`centroid_sources`](photutils-centroids.md) takes it too. Any function of your own, one
  that only calls ours included, runs on one core, for one peak after the other.
- **`error`** is each pixel's 1-sigma error, for a `centroid_func` that takes errors. With one that
  does not, it is a compile error.
- **The pixels** are those of the `footprint` about the peak, or of the `box_size` square, which
  must be odd. That holds with `min_separation` too, whose circle only finds the peaks, so give a
  `box_size` as wide as the star: the default is 3 pixels. For an oblong box, give its
  `footprint`. Masked and NaN pixels are masked in the centroid.
- **A centroid that fails** is NaN for both, with an `AstropyUserWarning` that says why.

It raises `ValueError` also for an even `box_size`, an `error` not of `data`'s shape, and a peak
whose whole footprint is masked.

### A position beside each peak

With `wcs`, a [world coordinate system](astrobaryon-wcs.md) of the image, `find_peaks` also says
where each peak is on the sky. It returns a `DataFrame[SkyPeak]`, the same rows with the column
`skycoord_peak`, a [column of positions](astrobaryon-table.md#columns-of-positions) that
transforms, matches and is saved like any other:

```python
from math import exp

from astrobaryon.wcs import WCS
from photutils.detection import find_peaks


def main() -> Raises[None, RuntimeError | ValueError]:
    image: Array[f64, 2] = Array.zeros((40, 60))
    for y in range(40):
        for x in range(60):
            first = (float(x) - 20.3) ** 2 + (float(y) - 14.8) ** 2
            second = (float(x) - 41.6) ** 2 + (float(y) - 27.45) ** 2
            image[y, x] = 90.0 * exp(-first / 8.0) + 50.0 * exp(-second / 8.0)
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([30.5, 20.5])
    w.wcs.crval = Array([10.68, 41.27])
    w.wcs.cdelt = Array([-0.001, 0.001])
    peaks = find_peaks(image, 10.0, box_size=11, wcs=w)
    if peaks is not None:
        for peak in peaks.itertuples():
            place = peak.skycoord_peak
            print(f"{peak.x_peak} {peak.y_peak} {place.ra.degree:.6f} {place.dec.degree:.6f}")
```

```text
20 15 10.692639 41.265499
42 27 10.663367 41.277499
```

- **The frame** is the one `wcs` names: ICRS, FK5 or Galactic. The position is that of the pixel's
  centre, through the distortion where the system has one.
- **With a `centroid_func`** too, the frame is a `DataFrame[CentroidedSkyPeak]`, and also has
  `skycoord_centroid`, the position of the centroid.
- **A position is NaN** for a peak outside the projection, and for a centroid that failed.

It raises `ValueError` also for a `wcs` without celestial axes, or in a frame that is not built.

### Cost

As a rule few pixels lie above the threshold, and only those are looked at: one reading of the
image, on every core, and for each pixel above the threshold a comparison with its neighbours until
one is brighter. 4096 by 4096 pixels with 5,600 stars take 44 ms on one core and 14 on four;
Photutils 3.2.0 takes 880 ms.

When many pixels lie above it, more than about 4 comparisons for each pixel of the image, the whole
image is filtered instead, with the same peaks, so a threshold within the noise costs more. That is
one [maximum filter](ndimage.md#cost), on every core for a box: two comparisons per pixel each time
the box's width doubles and one for each of its rows, and for a footprint one per footprint pixel
per pixel. A `min_separation` of 4 or more then takes two box filters and checks the circle only at
the few pixels they leave unsettled, as Photutils does; below 4 it filters with the circle itself.

Thinning the ties of `min_separation` reads 25 entries of a small table for each peak. A
`centroid_func` is then called once per peak.

## Star finders

`DAOStarFinder(threshold, fwhm)` and `IRAFStarFinder(threshold, fwhm)` find the stars of an
image. Each convolves the image with a Gaussian kernel of `fwhm` pixels, cut at
`sigma_radius` sigmas and shifted to sum to zero inside the cut, so that each pixel of the
convolved image is the height of the best-fitting Gaussian there above a flat sky. The peaks
of the convolved image above `threshold` are the candidates, searched within `min_separation`
pixels, 2.5 times `fwhm` by default (0 searches the kernel's own footprint). Each candidate is
measured in a cutout the kernel's size about its peak, and kept if its measures pass the
filters. Calling the finder, `finder(image)`, is `finder.find_stars(image)`. Baryon adds
`finder.find_centroids(image)`, the centroids alone, which has one form for the three finders;
[`PSFPhotometry`](photutils-psf-photometry.md) finds its stars with it.

```python
from photutils.datasets import make_100gaussians_image
from photutils.detection import DAOStarFinder, IRAFStarFinder


def main() -> Raises[None, RuntimeError | ValueError]:
    image = make_100gaussians_image(False) - 5.0
    stars = DAOStarFinder(10.0, 3.0)(image)
    if stars is not None:
        x = stars.x_centroid[0]
        y = stars.y_centroid[0]
        print(f"{len(stars)} stars, the first at {x:.2f}, {y:.2f}")
    moments = IRAFStarFinder(10.0, 3.0)(image)
    if moments is not None:
        print(f"{len(moments)} stars, the first {moments.fwhm[0]:.3f} pixels wide")
```

This prints:

```text
14 stars, the first at 441.28, 31.16
11 stars, the first 2.062 pixels wide
```

The arguments both take, after `threshold` and `fwhm`, each by keyword:

| Argument | Default | Means |
| --- | --- | --- |
| `threshold` | | The detection threshold, one number or an image of the data's shape |
| `fwhm` | | The kernel Gaussian's full width at half maximum, pixels |
| `sigma_radius` | `1.5` | Where the kernel is cut, in sigmas; the cut keeps at least a circle of 2 pixels |
| `exclude_border` | `False` | Leave out peaks within half a kernel of the edge |
| `n_brightest` | `None` | Keep only this many, the brightest by flux, brightest first |
| `peak_max` | `None` | Drop stars whose peak is above this, such as saturated ones |
| `xycoords` | `None` | An N by 2 array of `x, y` positions to measure, in place of the search |
| `min_separation` | `2.5 * fwhm` | The least distance between two stars, pixels |
| `sharpness_range` | `(0.2, 1.0)` DAO, `(0.5, 2.0)` IRAF | The sharpness kept, ends included; `None` keeps all |
| `roundness_range` | `(-1.0, 1.0)` DAO, `(0.0, 0.2)` IRAF | The roundness kept; `None` keeps all |

Both raise `ValueError` with Photutils' messages for `fwhm` or `sigma_radius` not above 0,
`n_brightest` below 1, a negative `min_separation`, `xycoords` not N by 2, or, when the stars
are found, a given position half a pixel or more off the image.

### `DAOStarFinder`

DAOFIND's algorithm (Stetson 1987). Its kernel may be elliptical: `ratio`, the minor axis
over the major, in (0, 1], and `theta`, the major axis's angle from the x axis in degrees.
With `scale_threshold=True`, the default, the threshold is multiplied by the kernel's
`rel_err`, so that it is in the units of the image rather than of the convolved image. A
star is measured as DAOFIND measures it:

| Column | Holds |
| --- | --- |
| `id` | `1, 2, 3, ...` |
| `x_centroid`, `y_centroid` | The centre, from a Gaussian fitted to the cutout summed along each axis with DAOFIND's triangular weights |
| `sharpness` | The peak above the mean of the other pixels inside the cut, over the convolved peak |
| `roundness1` | From the four quadrants of the convolved cutout: 0 for a round star |
| `roundness2` | From the heights of the two fitted Gaussians: 0 for a round star |
| `n_pixels` | The kernel's pixels, the same for every star |
| `peak` | The peak pixel of the image |
| `flux` | The image summed inside the kernel's cut |
| `mag` | `-2.5 * log10(flux)` |
| `daofind_mag` | `-2.5 * log10(convolved peak / threshold)`, DAOFIND's own magnitude |

A star is dropped when a measure is not finite, its centre is off the image, its sharpness or
either roundness is outside its range, or its peak is above `peak_max`.

### `IRAFStarFinder`

IRAF's `starfind`, with a round kernel. The sky of each star is the mean of its cutout outside
the kernel's cut; the cutout less the sky, cut by the kernel, with negative pixels set to 0,
gives the star's image moments, and they give its measures. `min_n_pixels`, 5 by default, is
the fewest pixels above the sky a star may have.

| Column | Holds |
| --- | --- |
| `id` | `1, 2, 3, ...` |
| `x_centroid`, `y_centroid` | The centre, from the first moments |
| `fwhm` | `2 * sqrt(ln 2 * (mu20 + mu02))`, from the second central moments, pixels |
| `sharpness` | `fwhm` over the kernel's |
| `roundness` | `sqrt((mu20 - mu02)**2 + 4 * mu11**2) / (mu20 + mu02)`: 0 for a round star |
| `orientation` | The major axis's angle from the x axis, a plain number of degrees: write `theta=stars.orientation[0] * u.deg` for an aperture, which reads a plain number as radians |
| `n_pixels` | The pixels above the sky inside the cut |
| `peak` | The largest pixel above the sky |
| `flux` | The sum of the pixels above the sky |
| `mag` | `-2.5 * log10(flux)` |

A star is dropped when it has fewer than `min_n_pixels` pixels, a measure is not finite, its
centre is off the image, its sharpness or roundness is outside its range, or its peak is above
`peak_max`.

### `StarFinder`

`StarFinder(threshold, kernel)` finds stars with a kernel of your own, such as an image of a
star from the same exposure. The kernel is scaled to a peak of 1 and, unless that leaves it
flat, shifted to sum to zero and divided by its variance, as Photutils prepares it. The peaks
of the image convolved with it above `threshold` are the candidates, searched within
`min_separation` pixels, 2.5 times half the kernel's smaller side by default. Each is measured
from the image moments of a cutout the kernel's size, negative pixels set to 0, as
`IRAFStarFinder` measures, but with no sky taken off. It takes `min_separation`,
`exclude_border`, `n_brightest` and `peak_max`, each by keyword, as the other two do, and
raises Photutils' `ValueError` for a kernel with a value that is not finite or no positive
value.

```python
from math import exp

from photutils.datasets import make_100gaussians_image
from photutils.detection import StarFinder


def main() -> Raises[None, RuntimeError | ValueError]:
    image = make_100gaussians_image(False) - 5.0
    kernel: Array[f64, 2] = Array.zeros((11, 11))
    for i in range(11):
        for j in range(11):
            kernel[i, j] = exp(-f64((i - 5) * (i - 5) + (j - 5) * (j - 5)) / 8.0)
    stars = StarFinder(30.0, kernel)(image)
    if stars is not None:
        x = stars.x_centroid[0]
        y = stars.y_centroid[0]
        print(f"{len(stars)} stars, the first at {x:.2f}, {y:.2f}, {stars.fwhm[0]:.3f} wide")
```

This prints:

```text
10 stars, the first at 290.82, 113.54, 4.227 wide
```

| Column | Holds |
| --- | --- |
| `id` | `1, 2, 3, ...` |
| `x_centroid`, `y_centroid` | The centre, from the first moments |
| `fwhm` | `2 * sqrt(ln 2 * (mu20 + mu02))`, pixels |
| `roundness` | `sqrt((mu20 - mu02)**2 + 4 * mu11**2) / (mu20 + mu02)`: 0 for a round star |
| `orientation` | The major axis's angle from the x axis, a plain number of degrees: write `theta=stars.orientation[0] * u.deg` for an aperture, which reads a plain number as radians |
| `max_value` | The largest pixel of the cutout |
| `flux` | The cutout's sum |
| `mag` | `-2.5 * log10(flux)` |

A star is dropped when a measure is not finite or its largest pixel is above `peak_max`.

### Cost of the star finders

One convolution of the image with the kernel, about one multiply-add per kernel pixel per
image pixel, one peak search, then a few sums over a cutout the kernel's size for each
candidate. A kernel of `fwhm` 3 is 7 by 7 pixels. The convolution and the peak search run on
every core. `IRAFStarFinder` and `DAOStarFinder` find 5,600 stars in 4096 by 4096 pixels in 0.17 s
on one core and 0.06 on four; Photutils 3.2.0 takes 2.3 s.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.detection import find_peaks` | The same | None |
| `find_peaks(data, 5.0, box_size=11)` | The same | None: the same peaks, to the bit; with infinite pixels, and on an image constant but for masked pixels, [as Photutils 3.2.0](photutils-coverage.md#faults-fixed-in-photutils-320) |
| `find_peaks(data, threshold_image, footprint=..., mask=..., min_separation=4.0)` | The same | None |
| A `QTable` | A `DataFrame[Peak]` | The same columns; read them as `peaks.x_peak` |
| `n_peaks=np.inf` | `n_peaks=None`, the default | All peaks |
| `border=(ny, nx)` | The same | With `centroid_func` or `wcs`, one number for both axes |
| Equal peak values cut by `n_peaks` | Largest first, equal values in reverse row order | Photutils orders equal values as NumPy's default sort leaves them, which can differ; the values, and which pixels have them, are the same |
| `centroid_func=centroid_2dg, error=error` | The same | A `DataFrame[CentroidedPeak]`. `centroid_quadratic` goes in a function of your own; `error=` only with a `centroid_func` that takes it, where Photutils ignores it; a square `box_size` only, or a `footprint` |
| `find_peaks(data, 5.0, wcs=w)` | The same | A `DataFrame[SkyPeak]`, or a `DataFrame[CentroidedSkyPeak]` with a `centroid_func`; axes that are not on the sky raise `ValueError` with a message that says so |
| `Quantity` data and threshold | Not taken | Plain numbers, in `data`'s units |
| `NoDetectionsWarning` when nothing is found | The same, from `photutils.utils` | `None` is returned, as in Photutils |
| `DAOStarFinder(5.0, 3.0, sharpness_range=(0.3, 0.9))` | The same | The same stars and measures. A sum over the kernel that is 0 counts as 0, where Photutils adds its rounding, some 1e-17: a place agrees to about 1e-13 pixels for stars of a height near 0.01, and near 1e-17 Photutils is off by up to 1.4 pixels |
| `DAOStarFinder(threshold, fwhm, 1.0, 0.0, ...)`, the later arguments by position | By keyword only | Photutils 3 already warns when they are given by position |
| `min_separation` past the image, `inf` too | The brightest pixel, of any separation that holds the image | Photutils raises `MemoryError`, `ValueError` or `OverflowError` |
| A kernel past any array: `fwhm=1e20`, `sigma_radius=inf`, `fwhm=inf` | `ValueError`, `Maximum allowed dimension exceeded` | Photutils raises it, or `OverflowError`; for `fwhm=inf` it makes a kernel of NaN |
| `sharplo=`, `sharphi=`, `roundlo=`, `roundhi=`, `minsep_fwhm=` | Not taken | Deprecated in Photutils 3; use `sharpness_range`, `roundness_range` and `min_separation` |
| The finder's table, a `QTable` | `DataFrame[DAOStar]`, `DataFrame[IRAFStar]` | The default columns, read as `stars.flux`; `orientation` is a plain number of degrees, so an aperture needs `theta=stars.orientation[0] * u.deg` |
| Stars of equal flux cut by `n_brightest` | Brightest first, equal fluxes in reverse order | As for `n_peaks` |
| A smoothed value that equals the threshold but for rounding, as in an image of one constant value and a threshold of 0 | A star or none | The smoothed image is 0 to about 17 digits, and the last bit decides in both |
| `StarFinder(threshold, kernel, min_separation=5.0)` | The same | None: the same stars, to the bit; the later arguments by keyword only, as for the other two |
| The `StarFinder` table, a `QTable` | `DataFrame[Star]` | The same columns, read as `stars.max_value` |
| `StarFinderBase`, `StarFinderCatalogBase`, `to_table(columns=...)`, the catalog's other properties | Not provided | Each finder returns its table; the catalog object is not exposed |
| `Quantity` data and threshold | Not taken | Plain numbers |

[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

## Validation

`crates/driver/tests/build/detection.rs` checks `find_peaks` against 200 cases that
`tests/fixtures/detection/record_peaks.py` recorded with Photutils 3.1.1: images of 1 to 39
pixels a side with stars on a noisy sky, some rounded to whole numbers or cut at a saturation
level so that equal pixels and plateaus occur, some with NaN pixels; masks, footprints,
square and oblong boxes, borders, threshold images, `n_peaks`, every kind of `min_separation`
from 0.5 to 8 pixels, 32 cases Photutils refuses, and 29 in which it finds nothing. Every
table has Photutils' rows, ids and values on every platform, since finding a peak takes only
comparisons. Under `n_peaks`, the peaks of one value are compared as a set.
`peaks_of_wide_images_match_photutils` checks 100 more searches of images of 300 by 500 pixels,
which the cores share, against Photutils 3.2.0: `wide.py` prints them.

`centroided_peaks_match_photutils` checks `centroid_func` against 60 more, which
`record_centroids.py` recorded: the four centroids with boxes, footprints, separations, borders,
`n_peaks`, errors, masks, NaN pixels and threshold images. The peaks are Photutils', each
`centroid_com` has its bits, and the others agree to 1e-12 of the value, or of 1 when it is
smaller, as [their own page](photutils-centroids.md#validation) says; on macOS the test allows
1e-9. Three fits that stopped before they converged are not compared.

`star_finders_match_photutils` checks `DAOStarFinder` and `IRAFStarFinder` against 200 cases, 100
each, that `tests/fixtures/detection/record_finders.py` recorded: images of 8 to 33 pixels a side
with stars of random widths, shapes and angles on a noisy sky; random kernels, elliptical ones for
DAOFIND; thresholds and threshold images, borders, separations, `n_brightest`, `peak_max`, random
sharpness and roundness ranges or none, given positions and masks; and 45 cases Photutils refuses.
Every value has the bits of Photutils on Baryon's [correctly rounded
functions](array-functions.md#correct-rounding), NaN matching NaN: the kernel goes through `exp`,
`sin` and `cos`, and the magnitudes and orientation through `log`, `log10` and `atan2`. Photutils
forms `IRAFStarFinder`'s moments as matrix products, which NumPy hands to its BLAS library; Baryon
takes each sum in order with a fused multiply-add at each step, as OpenBLAS's kernels do for such
small matrices, and every recorded case agrees, but NumPy with another BLAS, such as Apple's
Accelerate, may round a last bit differently.

`star_finder_matches_photutils` checks `StarFinder` the same way against 100 cases that
`tests/fixtures/detection/record_starfinder.py` recorded: kernels of odd sides from 3 to 11,
Gaussians of random widths, flat boxes and Gaussians with negative wings; thresholds and threshold
images, separations, borders, `n_brightest`, `peak_max` and masks; 26 cases with no stars and 11
Photutils refuses. Its moments are the same matrix products, taken the same way.

`peaks_with_positions_match_photutils` runs every form of the call with `wcs=` on one image and four
systems, in ICRS, FK5 and Galactic, one with its axes the other way round and one whose corners are
off the sky, against what `tests/fixtures/detection/record_sky.py` recorded: the same peaks to the
bit, and positions equal to 11 decimals of a degree.

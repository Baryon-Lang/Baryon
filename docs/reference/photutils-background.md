# Photutils' background estimation

`photutils.background` maps the sky under the sources of an image, so that it can be subtracted
before stars and galaxies are found and measured. It is Photutils-Baryon's port of the
`Background2D` and `LocalBackground` classes of Photutils 3.1.1's module of the same name, with
their background and RMS estimators (roadmap 4.7.3 and 4.7.27), and of 3.2.0's source masks by
Moran's I (roadmap 4.7.78). Every name and argument is
Photutils', and every number it gives is Photutils 3.2.0's: to the last bit, or within rounding
where boxes equally near an empty box fill it (see [Validation](#validation)).

```python
from photutils.background import Background2D
from photutils.datasets import make_100gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_100gaussians_image()
    bkg = Background2D(image, (50, 50))
    print(f"{bkg.background_median:.4f} {bkg.background_rms_median:.4f}")
    stars = image - bkg.background
```

[`sky_map.byn`](../examples/sky_map.byn) maps the sky under a small star field and counts the
pixels 5 sigma above it, and is run in CI.

## How a background is made

`Background2D(data, box_size)` takes five steps, Photutils' steps in Photutils' order:

1. **Boxes.** The image is cut into boxes of `box_size` pixels, `(rows, columns)` or one number
   for square boxes, starting at the top left. Boxes that would run past the bottom or right
   edge are cut short. NaN and infinite pixels and pixels under `mask` or `coverage_mask` are
   left out. A box with fewer good pixels than `(1 - exclude_percentile / 100)` of a full box
   is left out whole: the threshold counts a full box even for a box cut short at the edge, as
   Photutils does. A box with just that many is used, [as in Photutils
   3.2.0](photutils-coverage.md#faults-fixed-in-photutils-320).
2. **Statistics.** Each box's good pixels are sigma clipped by `sigma_clip`, and
   `bkg_estimator` and `bkg_rms_estimator` give its background and its noise. These make the
   background mesh and the RMS mesh, one value per box.
3. **Filling.** A box left out takes the inverse-distance weighted mean of the 10 nearest boxes
   that were not, found with [`KDTree`](spatial.md), and of any others exactly as near as the
   tenth, as in Photutils 3.2.0. Photutils 3.1.1 and Baryon 0.5.0 took one of those that tie, so a
   filled box, and the map around it, can differ by a few percent from theirs.
4. **Filtering.** The meshes are median filtered over `filter_size` boxes, with NaN outside the
   mesh, as [`generic_filter`](ndimage.md) with `nanmedian` does. `filter_size=3` is
   `filter_size=(3, 3)`. With `filter_threshold`, only
   the boxes whose background is above it are filtered. `filter_size=(1, 1)` skips the step.
5. **Resampling.** The meshes are resampled to every pixel by a cubic spline,
   [`zoom`](ndimage.md) with `order=3`, `mode="reflect"` and `grid_mode=True`, then cut to the
   image and kept within the range of the mesh. Pixels under `coverage_mask` take
   `fill_value`.

The first four steps are taken when the object is made. A map is made when it is first read and
then kept, so a program that needs only the medians or the meshes does not pay for the maps
([Cost](#cost)). A mesh whose boxes all hold one value gives a map of that value.

## `Background2D`

| Form | Gives |
| --- | --- |
| `Background2D(data, box_size, mask=None, coverage_mask=None, fill_value=0.0, exclude_percentile=10.0, filter_size=(3, 3), filter_threshold=None, sigma_clip=SigmaClip(3.0, maxiters=10), bkg_estimator=SExtractorBackground(), bkg_rms_estimator=StdBackgroundRMS())` | The background of `data`, an `Array[f64, 2]`; `box_size` is `(rows, columns)` or one `int`; `mask` and `coverage_mask` are `Array[bool, 2]` of the image's shape, true where a pixel is to be left out |
| `Background2D(data, box_size, sigma_clip, ...)` | The same with the clipper `sigma_clip`, a [`SigmaClip`](astrobaryon-stats.md), or `None` for no clipping |
| `bkg.background` | The background at every pixel, an `Array[f64, 2]` of the image's shape |
| `bkg.background_rms` | The noise of the background at every pixel |
| `bkg.background_median`, `bkg.background_rms_median` | The medians of the filtered meshes |
| `bkg.background_mesh`, `bkg.background_rms_mesh` | The filled and filtered meshes, one value per box |
| `bkg.n_pixels_mesh` | The good pixels of each box, an `Array[int, 2]` |
| `bkg.n_pixels_map` | Each pixel's box's count, at every pixel |
| `bkg.box_size` | The box size, `(rows, columns)` |
| `bkg.plot_meshes(ax, marker="+", markersize=36.0, color="b", outlines=False, lw=1.0)` | Marks the centre of each measured box on `ax`, and with `outlines=True` draws its edge, `lw` points wide |

`plot_meshes` shows whether the boxes suit the image: a box filled from its neighbours gets no
mark, so gaps show where the sky was not measured.

```python
import byplot as plt
from photutils.background import Background2D
from photutils.datasets import make_100gaussians_image


def main() -> Raises[None, ValueError | OSError]:
    image = make_100gaussians_image()
    bkg = Background2D(image, 50, filter_size=3)
    ax = plt.axes()
    ax.imshow(image, origin="lower")
    bkg.plot_meshes(ax, color="w", outlines=True)
    ax.savefig("meshes.png")
```

The arrays are copies: changing one changes nothing in `bkg`.

It raises `ValueError` with Photutils' messages when the image has no finite pixel, a mask has
another shape, a box size or filter size is below 1, a filter size is even, `exclude_percentile`
is outside 0 to 100, every pixel is masked, or every box has too few good pixels.

## `LocalBackground`

The sky level about one source: the background of the pixels in a ring around it, to subtract
from what an aperture measured.

```python
from photutils.aperture import CircularAperture, aperture_photometry
from photutils.background import LocalBackground
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False)
    for i in range(100):
        for j in range(200):
            image[i, j] += 0.01 * float(j)
    sky = LocalBackground(25.0, 35.0)(image, 150.0, 25.0)
    circle = CircularAperture((150.0, 25.0), 20.0)
    table = aperture_photometry(image, circle)
    total = table.aperture_sum[0]
    print(f"sky {sky:.4f} per pixel, flux {total - sky * circle.area:.3f}")
```

It prints `sky 6.5000 per pixel, flux 8482.300`, as Photutils does: the sky rises across the
image, and the ring's median finds its level at the source.

| Form | Gives |
| --- | --- |
| `LocalBackground(inner_radius, outer_radius)` | Rings from `inner_radius` to `outer_radius` pixels, measured by `MedianBackground()`, the sigma-clipped median |
| `LocalBackground(inner_radius, outer_radius, bkg_estimator)` | Rings measured by any background or RMS estimator, clipped by the estimator's own clipper |
| `local(data, x, y, mask=None)` | The background in the ring about `(x, y)`, a number |
| `local(data, xs, ys, mask=None)` | The background about each `(xs[i], ys[i])`, an `Array[f64, 1]`; `xs` and `ys` are lists or arrays. The rings are shared among every core |
| `local.to_aperture(x, y)`, `local.to_aperture(xs, ys)` | The rings as a [`CircularAnnulus`](photutils-aperture.md#circularannulus) |
| `local.inner_radius`, `local.outer_radius` | The radii |

A ring takes the pixels whose centres it covers, leaving out masked and non-finite ones. A ring
with no such pixel, as one off the image, gives NaN. It raises `ValueError` with Photutils'
messages for a radius not above zero, an outer radius not above the inner one, `xs` and `ys` of
different lengths, and a mask of another shape.

## Estimators

An estimator is a setting: it says how `Background2D` turns a box's clipped pixels into one
value. Each is made with Photutils' default clipper, 3 sigma and 10 passes, or with a clipper
given first, `None` for no clipping; `ModeEstimatorBackground` takes the clipper and its factors
by name, as in `ModeEstimatorBackground(sigma_clip=None, median_factor=2.5, mean_factor=1.5)`.
`Background2D` clips with its own `sigma_clip` only and ignores the estimator's, as Photutils
does; `LocalBackground` and the estimator called on its own clip with the estimator's own.

| Background estimator | A box's background |
| --- | --- |
| `MeanBackground()` | The mean |
| `MedianBackground()` | The median |
| `ModeEstimatorBackground(*, median_factor=3.0, mean_factor=2.0)` | `median_factor * median - mean_factor * mean`, Pearson's estimate of the mode |
| `MMMBackground()` | DAOPHOT's `3 * median - 2 * mean` |
| `SExtractorBackground()` | SExtractor's rule: the mean when the standard deviation is 0; the median when the mean and median differ by 0.3 standard deviations or more; `2.5 * median - 1.5 * mean` otherwise |
| `BiweightLocationBackground(c=6.0, M=None)` | The biweight location about `M`, or about the median for `None` |

| RMS estimator | A box's noise |
| --- | --- |
| `StdBackgroundRMS()` | The standard deviation |
| `MADStdBackgroundRMS()` | The median absolute deviation times 1.4826..., the standard deviation of a normal distribution with that deviation |
| `BiweightScaleBackgroundRMS(c=9.0, M=None)` | The biweight midvariance's square root about `M`, or about the median for `None` |

`BackgroundEstimator` and `RMSEstimator` are the unions of the two kinds, the types of
`bkg_estimator` and `bkg_rms_estimator`.

An estimator can also be called on a line or an image of its own, as Photutils'
`calc_background` and `calc_background_rms`: it clips the values with its own clipper, then
measures what is left, NaN ignored. With `axis`, it gives one estimate per line of the image:
`axis=0` measures each column, `axis=1` each row, as for the bias level of a detector's rows
from its overscan.

```python
from astrobaryon.stats import SigmaClip
from photutils.background import MADStdBackgroundRMS, MedianBackground


def main() -> Raises[None, ValueError]:
    counts = Array([10.0, 11.0, 9.5, 10.5, 10.2, 250.0, 9.8, 10.1])
    print(f"{MedianBackground()(counts):.4f}")
    print(f"{MADStdBackgroundRMS(SigmaClip(sigma=3.0)).calc_background_rms(counts):.4f}")
    overscan = Array([[500.0, 502.0, 501.0, 499.0], [510.0, 511.0, 509.0, 510.0]])
    print(MedianBackground().calc_background(overscan, axis=1))
```

It prints `10.1000`, `0.4448` and `[500.5 510. ]`, as Photutils does: the clipper drops the 250
before the median and the spread are taken.

| Form | Gives |
| --- | --- |
| `estimator.calc_background(data)`, `estimator(data)` | A background estimator's estimate of every value of `data`, an `Array[f64, 1]` or `Array[f64, 2]`: NaN when no value is left |
| `estimator.calc_background_rms(data)`, `estimator(data)` | An RMS estimator's estimate of the same |
| `estimator.calc_background(image, axis=1)`, `estimator(image, axis=1)`, and for an RMS estimator `calc_background_rms(image, axis=1)` | One estimate per row, or per column with `axis=0`, an `Array[f64, 1]`; -1 and -2 count from the last axis. The lines are shared among every core |
| `estimator.calc_background(line, axis=0)` | A line's estimate, a number, clipped by AstroPy's [clipping along an axis](astrobaryon-stats.md#two-ways-of-clipping), which can differ from the plain form in the last bit |

An `axis` the data does not have raises `ValueError` with NumPy's message.

The mean and standard deviation sum the values in NumPy's pairwise order, and the median takes
NumPy's, so the estimates are Photutils' to the last bit.

### An estimator of your own

`bkg_estimator` and `bkg_rms_estimator` also take a function of your own, as in Photutils: one
that takes the good pixels, an `Array[f64, 1]`, and gives a number. Here the background is the
35th percentile, a level that the light of faint stars lifts less than the median, and the noise
is the distance between two percentiles:

```python
from photutils.background import Background2D, LocalBackground
from photutils.datasets import make_100gaussians_image
from stats import percentile


def low_level(values: Array[f64, 1]) -> f64:
    """The value that 35 pixels in 100 lie below."""
    return percentile(values, 35.0)


def spread(values: Array[f64, 1]) -> f64:
    """Half the range of the middle 68 pixels in 100."""
    return (percentile(values, 84.0) - percentile(values, 16.0)) / 2.0


def main() -> Raises[None, ValueError]:
    image = make_100gaussians_image(noise=False)
    for i in range(300):
        for j in range(500):
            image[i, j] += 0.25 * f64((37 * i + 61 * j) % 23 - 11)
    bkg = Background2D(image, 50, bkg_estimator=low_level, bkg_rms_estimator=spread)
    print(f"background {bkg.background_median:.5f}, noise {bkg.background_rms_median:.5f}")
    ring = LocalBackground(8.0, 15.0)
    print(f"in a ring {ring(image, 200.0, 100.0, bkg_estimator=low_level):.5f}")
```

It prints, as Photutils does:

```text
background 4.25004, noise 2.00000
in a ring 4.25000
```

- `Background2D` calls the function with the pixels of each box that its mask and `sigma_clip`
  leave, so the values hold no NaN and there is always at least one. The boxes are shared among
  the cores. Without `bkg_rms_estimator`, the noise is the standard deviation.
- `bkg_rms_estimator` takes a function only beside a function for `bkg_estimator`. The functions of
  [`stats`](statistics.md) fit as they are, as in
  `Background2D(image, 50, bkg_estimator=median, bkg_rms_estimator=spread)`.
- `LocalBackground` takes the function when it is called, `local(data, x, y, bkg_estimator=f)`, with
  `x` and `y` two numbers or two arrays, and in place of the estimator it was made with. The ring's
  pixels are not clipped first, as in Photutils.

## A mask of the sources before the sky is known

Sources raise the estimate of the sky in the boxes they fill, so they are best masked first. Most
ways of finding them need the sky, or at least its noise, which is what is being looked for.
`make_morans_i_mask`, new in Photutils 3.2.0, needs neither. It asks how alike neighbouring pixels
are. In noise a pixel says nothing about the next one; in a source both are bright.

```python
from photutils.background import Background2D, make_morans_i_map, make_morans_i_mask
from photutils.datasets import make_100gaussians_image


def main() -> Raises[None, ValueError | RuntimeError]:
    image = make_100gaussians_image()
    alike = make_morans_i_map(image)
    print(f"{alike[42, 330]:.2f} {alike[205, 345]:.2f}")
    sources = make_morans_i_mask(image)
    print(f"{100.0 * sources.mean():.1f} percent of the pixels are sources")
    plain = Background2D(image, (50, 50))
    masked = Background2D(image, (50, 50), mask=sources, exclude_percentile=50.0)
    print(f"{plain.background_median:.3f} {masked.background_median:.3f}")
```

It prints

```text
-0.00 0.41
38.5 percent of the pixels are sources
5.097 4.981
```

The first number is of a patch of sky and the second of one with sources. The image was made on a
sky of 5, and masking the sources brings the estimate closer to it. Photutils' program is the same
without the types, and prints the same.

`make_morans_i_map(data, *, patch_size=21, mask=None, weights=None)` gives the statistic, Moran's
I of the `patch_size` by `patch_size` pixels about each pixel:

`I = sum(w * (x - mean(x)) * (n - mean(n))) / sum(w * (x - mean(x))**2)`

`x` are the pixels of the patch, `w` their weights, 1 without `weights`, and `n` the mean of the
eight neighbours of each. The means are weighted too. Noise gives values near 0, scattered by
about `0.5 / patch_size`; a source gives up to about 1. Adding a number to the image or
multiplying it changes nothing. The map holds 32-bit numbers, as Photutils' does, and NaN where a
pixel is left out, has no usable neighbour, has less than a quarter of its patch usable, or lies
among equal values.

`make_morans_i_mask` turns the map into a mask, with these further arguments:

| Argument | Meaning |
| --- | --- |
| `n_sigma=3.0` | How many deviations above the sky's value a pixel must lie. Both are read off the lowest peak of the map's values. Where a patch has fewer usable pixels, at the edges of the image or beside masked ones, the limit is higher |
| `percent=None` | Flags this percentage of the pixels, the highest, instead. It flags them even in an image without a source |
| `opening_iterations=None` | Takes away flagged regions narrower than about twice this many pixels. `patch_size // 2 - 2` for None; 0 keeps them all |

Holes in the flagged regions are filled before the narrow ones are taken away.

- **Bad pixels** go in `mask`. They are left out and not flagged, so give `Background2D` both:
  `mask=sources | bad`. One hot pixel that is not masked decides every patch it lies in, and hides
  the sources there.
- **Blank parts** of a mosaic, filled with zeros, belong in `mask` too. Their edges would be
  flagged, and what the edges enclose filled.
- **`weights`**, such as one over the variance, count each pixel by its weight. A pixel whose weight
  is not a number above 0 is left out.
- The mask reaches about half a patch past each source. It covers much of a crowded image, so raise
  `Background2D`'s `exclude_percentile`, as the example does.
- **Warnings**, with Photutils' texts, come when the sky's value cannot be told because sources
  fill nearly every patch, when no pixel has a statistic, and when filling the holes flags nearly
  the whole image.

The cost of a pixel does not depend on `patch_size`. An image of 4 million pixels takes 0.42 s on
one core and 0.20 s on four; Photutils 3.2.0 takes 0.47 s.

## Cost

An estimator of a whole image, `MMMBackground()(image)`, clips it and adds it up on every core from
200,000 pixels on: 4096 by 4096 pixels take 0.37 s on four cores and 1.27 s on one; Photutils 3.2.0
takes 1.71 s.

The rows of boxes, and then the rows of the maps, are shared among every core. Each box's pixels
are copied and sorted once, so making the meshes costs about `N log b` for an
image of `N` pixels in boxes of `b`, and one copy of a box at a time. Filling, filtering and
resampling work on the mesh, `N / b` values, and the resampling on its spline's coefficients.
The finished object holds three full-size maps, the background, the noise and the counts, so it
takes about three times the image's memory. Photutils makes its maps when they are first asked
for; Baryon makes them at once.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `Background2D(nddata, 50)` | `Background2D(nddata.data, 50, mask=nddata.mask)` | Photutils takes the `NDData` but does not read its mask, so its bad pixels count; leave `mask=` out for the same numbers |
| `from photutils.background import Background2D, MedianBackground` | The same | None |
| `Background2D(data, (50, 50), filter_size=(3, 3), bkg_estimator=MedianBackground())` | The same | None: the same meshes and maps, to the bit |
| `Background2D(data, 50)` | The same | None |
| `filter_size=3` | The same | None |
| `sigma_clip=SigmaClip(sigma=3.0)` | `sigma_clip=SigmaClip(3.0)` | None |
| `SigmaClip(cenfunc="biweight", stdfunc="biweight")` as the clipper | Not taken | AstroPy 8.0.3 refuses it too; it comes with AstroPy 8.1 |
| `SigmaClip(grow=...)` as the clipper | The same | None. In `Background2D` a box is clipped as one unrolled line, so growth runs along its rows and from the end of one into the next, as Photutils' does |
| `MedianBackground()(data)`, `calc_background(data)`, `calc_background(data, axis=1)` | The same | None |
| `calc_background(data, masked=True)`, a `MaskedArray` | Not provided | Baryon has no masked arrays; put NaN where a value is to be left out |
| `bkg_estimator=f`, `f(data, axis)` a function of your own | `bkg_estimator=f`, `f(values)` | `f` gets one box's good pixels and gives a number, where Photutils' gets many boxes at once with NaN for the pixels left out |
| `bkg_rms_estimator=f` alone | `bkg_estimator=median, bkg_rms_estimator=f` | A function for the noise needs one for the background beside it |
| `LocalBackground(5, 10, bkg_estimator=f)` | `LocalBackground(5.0, 10.0)(data, x, y, bkg_estimator=f)` | A struct cannot keep a function yet, so the call takes it |
| `BackgroundBase`, `BackgroundRMSBase`, subclassing them | `BackgroundEstimator`, `RMSEstimator` | Unions of the given estimators; for one of your own, give a function |
| `interpolator=BkgZoomInterpolator()`, `BkgIDWInterpolator` | Not provided | Deprecated in Photutils 3.0; the spline is the only resampling |
| `n_threads=` | Not provided | One thread |
| `bkg.plot_meshes(ax=ax, outlines=True, lw=2)` | `bkg.plot_meshes(ax, outlines=True, lw=2.0)` | `ax` must be given; no `alpha` or other matplotlib patch settings |
| `make_morans_i_mask(data)`, `make_morans_i_map(data)` (3.2.0) | The same | An `NDData` or `CCDData` works too, with its own mask. Photutils takes the level off an image of 32-bit numbers in 32 bits; Baryon counts in 64, so the last digits of its map may differ |
| `bkg.background_mesh_masked` | Not provided | Gone from Photutils 3 too |
| `AstropyUserWarning` for data that hold NaN or infinity | The same | Photutils' text |
| `Background2D` maps computed when first used | Computed at once | Same values; the cost is paid when the object is made |
| `LocalBackground(5, 10, bkg_estimator=MeanBackground())` | `LocalBackground(5.0, 10.0, MeanBackground())` | `bkg_estimator` may be given by position, which Photutils 3 warns against; no `n_threads` |
| `local_bkg(data, [30, 50], [40, 60])` | `local(data, [30.0, 50.0], [40.0, 60.0])` | None |

[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

## Side by side with Photutils

```python
# Photutils
from math import exp

import numpy as np
from photutils.background import Background2D, MedianBackground

image = np.zeros((60, 80))
stars = [(12.0, 15.0, 800.0), (40.0, 22.0, 300.0), (65.0, 48.0, 1200.0), (30.0, 50.0, 150.0),
         (70.0, 8.0, 500.0), (73.0, 42.0, 400.0)]
for i in range(60):
    for j in range(80):
        sky = 100.0 + 0.4 * float(j) + 0.2 * float(i)
        image[i, j] = sky + 0.5 * float((37 * i + 61 * j) % 23 - 11)
        for x, y, flux in stars:
            r2 = (float(j) - x) ** 2 + (float(i) - y) ** 2
            image[i, j] += flux * exp(-r2 / (2.0 * 1.5 * 1.5))
bkg = Background2D(
    image, (10, 10), filter_size=(3, 3), exclude_percentile=50.0,
    bkg_estimator=MedianBackground(),
)
print(f"mesh: {bkg.background_mesh.shape[0]} by {bkg.background_mesh.shape[1]} boxes")
print(f"median background {bkg.background_median:.4f}, rms {bkg.background_rms_median:.4f}")
background, rms = bkg.background, bkg.background_rms
for i, j in [(0, 0), (30, 40), (59, 79)]:
    true_sky = 100.0 + 0.4 * float(j) + 0.2 * float(i)
    print(f"pixel ({i}, {j}): background {background[i, j]:.4f}, sky {true_sky:.4f}")
bright = int(np.count_nonzero(image - background > 5.0 * rms))
print(f"{bright} pixels 5 sigma above the background")
```

```python
# Photutils-Baryon
from math import exp
from photutils.background import Background2D, MedianBackground


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((60, 80))
    stars = [
        (12.0, 15.0, 800.0), (40.0, 22.0, 300.0), (65.0, 48.0, 1200.0), (30.0, 50.0, 150.0),
        (70.0, 8.0, 500.0), (73.0, 42.0, 400.0),
    ]
    for i in range(60):
        for j in range(80):
            sky = 100.0 + 0.4 * float(j) + 0.2 * float(i)
            image[i, j] = sky + 0.5 * float((37 * i + 61 * j) % 23 - 11)
            for x, y, flux in stars:
                r2 = (float(j) - x) ** 2 + (float(i) - y) ** 2
                image[i, j] += flux * exp(-r2 / (2.0 * 1.5 * 1.5))
    bkg = Background2D(
        image, (10, 10), filter_size=(3, 3), exclude_percentile=50.0,
        bkg_estimator=MedianBackground(),
    )
    print(f"mesh: {bkg.background_mesh.shape[0]} by {bkg.background_mesh.shape[1]} boxes")
    print(f"median background {bkg.background_median:.4f}, rms {bkg.background_rms_median:.4f}")
    background = bkg.background
    rms = bkg.background_rms
    for i, j in [(0, 0), (30, 40), (59, 79)]:
        true_sky = 100.0 + 0.4 * float(j) + 0.2 * float(i)
        print(f"pixel ({i}, {j}): background {background[i, j]:.4f}, sky {true_sky:.4f}")
    bright = 0
    for i in range(60):
        for j in range(80):
            if image[i, j] - background[i, j] > 5.0 * rms[i, j]:
                bright += 1
    print(f"{bright} pixels 5 sigma above the background")
```

Both print:

```text
mesh: 6 by 8 boxes
median background 121.9892, rms 3.6229
pixel (0, 0): background 106.0250, sky 100.0000
pixel (30, 40): background 122.5184, sky 122.0000
pixel (59, 79): background 139.1320, sky 143.4000
272 pixels 5 sigma above the background
```

## Cost

Making a `Background2D` sorts the pixels of every box once and adds up those that clipping keeps,
pass by pass. A map costs a cubic spline at every pixel. The boxes and the lines of the maps are
shared among the cores. For an image of 4096 × 4096 pixels with the default settings, in
milliseconds:

| Read | Boxes | Baryon 1.0.0, one core | Now, one core | Now, four cores | Photutils 3.2.0, one core |
| --- | --- | --- | --- | --- | --- |
| `background_median` | 128 × 128 | 1,560 | 310 | 98 | 435 |
| `background_median` | 32 × 32 | 1,210 | 300 | 96 | 915 |
| `background` | 128 × 128 | 1,580 | 460 | 188 | 1,840 |
| `background` | 32 × 32 | 1,230 | 490 | 199 | 2,250 |

`bkg.background` and `bkg.background_rms` give a copy of the map that is kept; keep it in a variable
to read it many times.

## Validation

`crates/driver/tests/build/background.rs` checks the port against Photutils 3.2.0 in values that
`tests/fixtures/background/record.py` recorded, in 120 cases: random images of 1 to 90 pixels a
side with gradients, stars, NaN and infinite pixels, masks and coverage masks; square and
oblong boxes, some larger than the image; every background and RMS estimator, with and without
clipping; Photutils' default clipper, none, and random clippers; filter sizes from 1 to 5, with
and without a threshold; and 26 cases Photutils refuses, each with its message. Each case checks
both meshes, the counts, both medians and both maps at 25 pixels.

The header of each case says how its distances tie, and the test checks it accordingly:

- **40 cases with no tied distances** at any filled box: every value agrees to the last bit. Each
  box's statistics take the steps of Photutils' Cython batch statistics in its order, and the
  filling, filtering and resampling are [SciPy's own algorithms](ndimage.md).
- **54 cases where some boxes that fill another are equally near it**: the same boxes are taken,
  but summed in the order of their index rather than of SciPy's tree (the chief designer,
  2026-12-14), so values may stray by 1e-14 of themselves.

The fixtures were recorded with NumPy and SciPy on Baryon's [correctly rounded
functions](array-functions.md#correct-rounding).

`LocalBackground` is checked in `local_background_matches_photutils` against 150 cases that
`tests/fixtures/background/record_local.py` recorded: random images with NaN and infinite
pixels and masks, rings of random radii about positions on, at the edge of and off the image,
every estimator with Photutils' default clipper, none, or a random one, biweight estimators
with other constants, which Photutils measures on its slower path, and Photutils' errors. Every
value has Photutils' bits on every system: the ring's statistics need only sums, products and
square roots.

The estimators called on their own are checked in `estimators_on_their_own_match_photutils` against
200 cases that `tests/fixtures/background/record_calc.py` recorded: lines of up to 700 values and
images, with NaN and infinite values, every estimator with Photutils' default clipper, none or a
random one. Every estimate has Photutils' bits.

Functions of a program's own are checked in `functions_of_your_own_match_photutils` against
`tests/fixtures/own_functions/`: meshes, counts and maps after four clippers and two sizes of box,
and rings, agree to the ten digits printed.

The source masks are checked in `source_masks_by_morans_i_match_photutils` against what Photutils
3.2.0 prints for the same program (`record_morans.py`): 30 cases of narrow and wide images, one of
1.1 million pixels, patches of 5 to 41 pixels, NaN, infinite, masked, equal and extreme values and
weights. Every value of every map has Photutils' bits, and every mask its pixels.

Three more tests cover the rest. `estimators_along_an_axis_match_photutils` checks 240 cases that
`record_axis.py` recorded, every estimator along either axis of images and lines, to the last bit.
`clippers_that_grow_match_photutils` checks 80 cases from `record_grown.py`: maps, rings and
aperture statistics with a clipper that grows, in images whose every box is measured, since the
filling is checked above. `plot_meshes_marks_the_measured_boxes` checks the marks against
the centres Photutils marks.

## Coming

- The biweight as a clipper's `cenfunc` and `stdfunc`, which AstroPy 8.1 adds.

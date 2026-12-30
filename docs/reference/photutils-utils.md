# Photutils' morphology and utilities

`photutils.morphology` and `photutils.utils` are Photutils-Baryon's ports of Photutils 3.1.1's
morphology of one source and its utilities (roadmap 4.7.14): the Gini coefficient, the
properties of a whole image as one source, each pixel's total error, a circular footprint, a
cutout of an image, inverse-distance-weighted interpolation, an image's limiting depth, a table
of random colours, and the areas of pixels on the sky. This page describes each, what it costs,
and what differs from Photutils. [Photutils-Baryon coverage](photutils-coverage.md) lists every
public name of Photutils and what Baryon has for it.

```python
from math import exp

from astrobaryon.nddata import NoOverlapError, PartialOverlapError
from photutils.morphology import data_properties, gini
from photutils.utils import CutoutImage, calc_total_error, circular_footprint


def main() -> Raises[None, ValueError | NoOverlapError | PartialOverlapError]:
    image: Array[f64, 2] = Array.zeros((21, 21))
    for i in range(21):
        for j in range(21):
            r2 = (f64(j) - 9.6) ** 2 / 6.0 + (f64(i) - 11.2) ** 2 / 3.0
            image[i, j] = 80.0 * exp(-r2) + 1.0
    error = calc_total_error(image, Array.zeros((21, 21)) + 0.5, 4.0)
    print(f"total error at the peak: {error[11, 10]:.4f}")
    cutout = CutoutImage(image, (11.2, 9.6), (7, 9))
    print(f"cutout {cutout.shape} from pixel {cutout.xyorigin}")
    print(f"gini of the cutout: {gini(cutout.data):.4f}")
    properties = data_properties(cutout.data)
    print(f"centroid ({properties.x_centroid[0]:.3f}, {properties.y_centroid[0]:.3f})")
    print(circular_footprint(2))
```

It prints, as Photutils does:

```text
total error at the peak: 4.4402
cutout (7, 9) from pixel [6 8]
gini of the cutout: 0.5765
centroid (3.649, 3.182)
[[0 0 1 0 0]
 [0 1 1 1 0]
 [1 1 1 1 1]
 [0 1 1 1 0]
 [0 0 1 0 0]]
```

## `gini` and `data_properties`

`gini(data, mask=None)` is the Gini coefficient of the light (Lotz, Primack and Madau 2004): 0
when every pixel holds the same flux and near 1 when one pixel holds it all. It is computed from
the sorted absolute values of the finite pixels `mask` does not mark, `sum((2k - n - 1) v_k) /
(mean(v) n (n - 1))`. It is NaN with no pixels, and 0 with one pixel or when every value is 0.
Cost: a sort of the pixels, on every core for a large image.

`data_properties(data, mask=None, background=None, wcs=None)` measures the whole image as one
source: it makes a [`SourceCatalog`](photutils-catalog.md) whose one source covers every pixel
`mask` does not mark, so every property of the catalog is an array of one value, such as
`properties.x_centroid[0]`. `background` is the background that was subtracted, an image. With
`wcs`, a [world coordinate system](astrobaryon-wcs.md), the catalog's
[sky properties](photutils-catalog.md#sky-properties) are filled in:

```python
from math import exp

from astrobaryon.wcs import WCS
from photutils.morphology import data_properties


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((21, 21))
    for i in range(21):
        for j in range(21):
            r2 = (f64(j) - 9.6) ** 2 / 6.0 + (f64(i) - 11.2) ** 2 / 3.0
            image[i, j] = 80.0 * exp(-r2) + 1.0
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([10.5, 10.5])
    w.wcs.crval = Array([150.1163, 2.2055])
    w.wcs.cdelt = Array([-0.0002, 0.0002])
    properties = data_properties(image, wcs=w)
    centroid = properties.sky_centroid
    angle = properties.sky_orientation
    if centroid is None or angle is None:
        return
    print(
        f"RA {centroid[0].ra.degree:.6f}, Dec {centroid[0].dec.degree:.6f}, "
        + f"orientation {angle[0]:.2f}"
    )
```

It prints, as Photutils does:

```text
RA 150.116257, Dec 2.205770, orientation 82.99 deg
```

## `calc_total_error`

`calc_total_error(data, bkg_error, effective_gain)` is each pixel's total 1-sigma error: the
background error and the source's Poisson error added in quadrature,

```text
sqrt(max(data / effective_gain, 0) + bkg_error**2)
```

`effective_gain` is the number of counts, electrons or photons, per unit of `data`: a number for
the whole image or an image of one per pixel. Where it is 0 the source adds nothing. Negative
data adds nothing either, and NaN data gives NaN.

## `circular_footprint`

`circular_footprint(radius)` is a square image of side `2 radius + 1` holding 1 on the pixels
within `radius` of the centre and 0 elsewhere, a footprint for `find_peaks` or a local filter.

## `CutoutImage`

`CutoutImage(data, position, shape, mode="trim", fill_value=nan)` is the rectangle of `data` of
`shape` (`rows`, `columns`) centred at `position` (`y`, `x`), copied into `cutout.data`. Its
first pixel on each axis is `ceil(position - shape / 2)`, as AstroPy's `overlap_slices` rounds
it, so an odd side is centred on the pixel nearest the position. Where the cutout leaves the
image, `"trim"` mode cuts it to the image, `"partial"` mode keeps its shape and puts
`fill_value` outside, and `"strict"` mode raises AstroPy's `PartialOverlapError`. In
every mode a cutout wholly off the image raises `NoOverlapError`. Both come from
[`astrobaryon.nddata`](astrobaryon-nddata.md#cutout2d), and `except ValueError` does not catch
them.

| Property | Gives |
| --- | --- |
| `data` | The cutout |
| `shape` | Its shape, `(rows, columns)` |
| `position`, `input_shape`, `mode`, `fill_value` | What it was made with |
| `slices_original`, `slices_cutout` | Its pixels on the image and in the cutout, as `ObjectSlice`s |
| `bbox_original`, `bbox_cutout` | The same as `BoundingBox`es |
| `xyorigin` | The image pixel `(x, y)` of its first pixel, outside the image in `"partial"` mode where it starts beyond the edge |

## `ShepardIDWInterpolator`

`ShepardIDWInterpolator(coordinates, values, weights=None, leafsize=10)` interpolates `values`
known at the rows of `coordinates` (Shepard 1968). Calling it on `positions`, one per row, gives
at each the mean of its `n_neighbors` nearest known values, each weighted by
`1 / (distance**power + regularization)` and by its own weight:

```python
interpolated = idw(positions, n_neighbors=8, eps=0.0, power=1.0, regularization=0.0,
                   conf_dist=1e-12)
```

For values known along a line, `coordinates` is an array of numbers, and the interpolator is called
on one number or an array of them: `ShepardIDWInterpolator(x, y)(0.4)`.

A position within `conf_dist` of a known point takes that point's value. The neighbours come
from a k-d tree ([`spatial`](spatial.md)), built once when the interpolator is made: each call
costs one query per position, about `log n` steps, on every core: 100,000 positions among 10,000
known points take 87 ms on one core of a 2.3 GHz Xeon, where Photutils takes 110, and 24 on four
(roadmap 3.22.18). Every known point exactly as near
as the last neighbour is used too, as in Photutils 3.2.0, so the order of the points does not change
the result. With `eps` above 0 none is added, and with `n_neighbors=1` the first of equally near
points gives the value.

`idw.n_coords` is how many known points there are and `idw.coords_ndim` how many numbers place one.
`idw.coordinates`, `idw.values` and `idw.weights` are the arguments, and `idw.kdtree` is the tree.

## `ImageDepth`

`ImageDepth(aper_radius, n_sigma=5.0, mask_pad=0.0, n_apertures=1000, n_iters=10, overlap=True,
rng=None, zeropoint=0.0)` measures how faint a source an image can show. Calling it on an
image and a mask of its sources (or None) places `n_apertures` circles of radius `aper_radius`
at random on the unmasked sky, measures their fluxes, sigma clips them, and takes `n_sigma`
times their standard deviation; it does this `n_iters` times and returns the mean of those
flux limits and that flux as a magnitude, `-2.5 log10(flux) + zeropoint`:

```python
depth = ImageDepth(3.0, n_apertures=200, n_iters=5, rng=1, zeropoint=25.0)
flux_limit, mag_limit = depth(image, sources)
```

Each aperture is centred within a random pixel at least `ceil(aper_radius + mask_pad)` from the
image's edges and from every masked pixel, shifted by up to half a pixel each way. With
`overlap=False`, no two apertures of an iteration are within two radii of each other, and fewer than
`n_apertures` may fit. The fluxes are clipped by Photutils' default clipper, 3 sigma and at most 10
passes; pass a `SigmaClip`, or None for no clipping, as the second argument:
`ImageDepth(3.0, None)`. A clipper that grows measures the fluxes it keeps, where Photutils 3.1.1
gives NaN for both limits once a flux is clipped. After a call, `apertures`, `n_apertures_used`,
`fluxes`, `flux_limits` and `mag_limits` hold each iteration's. `dilate_radius` is the whole number
of pixels named above, and `dilate_footprint` the disc of that radius that the mask is grown by.

The apertures come from NumPy's `default_rng(rng)`, as in Photutils, so a seed places the same
apertures and every number has Photutils' bits. Without a seed, the system picks one. Cost: growing
the mask by a disc once, then each iteration's photometry, and with `overlap=False` a k-d tree of
fifteen times as many candidates.

## `make_random_cmap`

`make_random_cmap(n_colors=256, rng=None)` is a table of `n_colors` random colours, one row of
red, green, blue and alpha (1) from 0 to 1 each, for labelling the sources of a segmentation
image: hues uniform in [0, 1), saturations in [0.2, 0.7) and values in [0.5, 1), converted from
HSV to RGB. The colours come from NumPy's `default_rng(rng)`, so a seed gives Photutils' colours.

## Pixel areas

`compute_pixel_areas(wcs, x, y)` is the area on the sky, in square arcseconds, of the pixel at
each 0-based position `(x, y)` through a [world coordinate system](astrobaryon-wcs.md): one
number for one position, or an array for an array of positions. It is the absolute
determinant of the system's Jacobian there, found from the sky positions half a pixel either
side, as Photutils finds it for its sky apertures, so it follows the projection and any
distortion. It is NaN for a position that is not finite or where the system is not defined.

`compute_pixel_area_map(wcs, shape, *, interpolate=True, step=None)` is the area of every pixel of
an image of `shape` `(ny, nx)`, for turning a surface brightness image into fluxes with each
pixel's own area. By default it finds the areas on a coarse grid of nodes `step` pixels apart,
64 when not given, padded two steps beyond each edge, and draws a bicubic spline through them,
SciPy's `RectBivariateSpline`; the areas change slowly across an image, so the spline loses
nothing that matters and saves most of the work. The step is at most `min(shape) // 8`, so the
grid spans at least eight steps. With `interpolate=False`, a step of 1, or a node outside the
projection, it finds every pixel's area itself.

```python
from astrobaryon.wcs import WCS
from photutils.utils import compute_pixel_area_map, compute_pixel_areas


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([50.5, 50.5])
    w.wcs.crval = Array([150.1163, 2.2055])
    w.wcs.cdelt = Array([-0.05, 0.05])
    print(f"centre {compute_pixel_areas(w, 49.5, 49.5):.4f} arcsec2")
    areas = compute_pixel_area_map(w, (100, 100))
    print(f"corner {areas[0, 0]:.4f}, centre {areas[49, 49]:.4f}")
```

It prints, as Photutils does:

```text
centre 32399.9938 arcsec2
corner 32219.4639, centre 32399.9753
```

A gnomonic (`TAN`) projection shrinks the pixels away from its centre, here by half a percent
at the corner of a 5 degree field.

A map of 2048 by 2048 pixels takes 7 ms on four cores and 22 on one, built with `--release`, where
Photutils takes 39.

## Errors of positions on the sky

`pixel_to_sky_covariance(wcs, x, y, covariance)` says how well a position is known on the sky, from
how well its pixel is known. `covariance` is `[[xx, xy], [xy, yy]]`, square pixels: the squares of
the errors along `x` and `y`, and how far the two go together. The result has the same form, in
square arcseconds, along longitude and latitude in the system's frame; both are angles on the sky.
Give numbers for one position, or arrays for many, with one matrix for all or an array of one each.

```python
from astrobaryon.wcs import WCS
from photutils.utils import pixel_to_sky_covariance


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([50.5, 50.5])
    w.wcs.crval = Array([150.1163, 2.2055])
    w.wcs.cd = Array([[-0.00002, 0.00003], [0.00003, 0.00002]])
    # Errors of 0.1 and 0.2 pixels, half going together.
    pixels = Array([[0.01, 0.01], [0.01, 0.04]])
    sky = pixel_to_sky_covariance(w, 20.0, 70.0, pixels)
    lon_err, lat_err = sky[0, 0] ** 0.5, sky[1, 1] ** 0.5
    print(f"errors {lon_err:.4f} and {lat_err:.4f} arcsec, covariance {sky[0, 1]:.6f}")
```

It prints, as Photutils 3.2.0 does:

```text
errors 0.0190 and 0.0219 arcsec, covariance 0.000298
```

The errors must be small beside the scale on which the distortion changes. A result is NaN where the
position or matrix is not finite or the system is not defined, and a matrix that no errors can have
raises `ValueError`. [PSF photometry](photutils-psf-photometry.md#stars-on-the-sky) and
[the source catalog](photutils-catalog.md#sky-properties) use it for their own errors.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.utils import calc_total_error` | The same | None |
| `data_properties(data)` | A one-source `SourceCatalog` | Each property is an array of one value: `properties.x_centroid[0]`; Photutils gives the catalog's first source, with plain values |
| `data_properties(data, background=2.0)` | `background=Array.zeros(data.shape) + 2.0` | An image only |
| `data_properties(data, wcs=wcs)` | The same | The sky properties are arrays of one value, as every property; a list of one `SkyCoord` |
| `gini(np.ma.masked_array(data, mask=m))`, `data_properties` of one | `gini(data, mask=m)` | A mask is its own argument |
| `calc_total_error` with `Quantity` inputs | Plain numbers | No units |
| `circular_footprint(3.0, dtype=bool)` | `circular_footprint(3)` | A whole number, and an image of whole numbers |
| `except ValueError` around `CutoutImage(...)` | `except (ValueError, NoOverlapError, PartialOverlapError)` | The overlap errors are not kinds of `ValueError` |
| `CutoutImage(..., copy=True)` | Always a copy | No view of the image |
| `np.asarray(cutout)` | `cutout.data` | The array itself |
| `idw(position)` of one position or a 1-D one | `idw(Array([[x, y]]))` | Positions always one per row, and the result always an array |
| `idw(positions)` with the wrong number of columns | `ValueError` | Photutils reshapes them |
| Ties among a position's nearest neighbours | Summed in the order of their index | Differs by rounding alone from Photutils 3.2.0; 3.1.1 left out some of the points that tie for the last place |
| `idw(..., dtype=...)` | Floats | No `dtype` |
| `ImageDepth(..., rng=1)` | The same | The same apertures and depth |
| `ImageDepth(..., sigma_clip=None)` | `ImageDepth(radius, None, ...)` | The clipper is the second argument |
| `ImageDepth(..., progress_bar=True)` | No progress bar | Baryon prints nothing it was not asked to |
| Photutils' warnings (too few apertures fit, a flux limit of 0) | The same | `n_apertures_used` says how many fit |
| `compute_pixel_area_map(wcs, shape, step=s)` with `s` too large | The same, cut to `min(shape) // 8`, with the same warning | None |
| `compute_pixel_area_map(wcs, shape, interpolate=1)` | A `bool` only | Photutils raises `TypeError`; Baryon's types catch it when the program is built |
| `compute_pixel_areas(wcs, x, y)` | One number or a 1-D or 2-D array | No other shapes; within 1e-8 of Photutils' areas |
| `pixel_to_sky_covariance(wcs, x, y, covariance)` | The same, square arcseconds | Plain numbers; one position, or a 1-D array of them |
| `make_random_cmap(n, rng)` | The colour table | An array of `n` RGBA rows, which `byplot`'s `imshow` takes as `cmap`; other colours for a seed, as `ImageDepth` |

## Validation

`crates/driver/tests/build/photutils_utils.rs` checks these against 196 cases that
`tests/fixtures/utils/record.py` recorded with Photutils 3.1.1: `gini` of 40 images with masks,
NaN, infinite and negative pixels, and all zeros; `data_properties` of 20 noisy sources with
masks and background images; `calc_total_error` of 30 images with a number or an image of gains,
zeros among them; `circular_footprint` of radius 1 to 6; 60 cutouts in every mode, partly or
wholly off the image; and 40 interpolations of up to 30 points with weights, powers,
regularization and confusion distances. Every value has Photutils' bits. Photutils' error
messages are checked too, and the page's example runs and prints what the page shows.

`crates/driver/tests/build/photutils_depth.rs` checks `ImageDepth` and `make_random_cmap` against 56
cases that `tests/fixtures/depth/record.py` recorded with Photutils 3.1.1: 20 colour tables and 36
depths of noisy images with and without masked sources, with padding, overlapping and separated
apertures, and the default clipper, none or another. Every value has the bits of Photutils on
Baryon's [correctly rounded functions](array-functions.md#correct-rounding); an ordinary Photutils
can round a magnitude's last bit differently.

`crates/driver/tests/build/sky_apertures.rs` checks `compute_pixel_areas` and
`compute_pixel_area_map` against 20 systems that `tests/fixtures/sky_apertures/areas.py` recorded
with Photutils 3.1.1: tangent-plane systems with shear, `SIN` in FK5, Galactic `TAN`, `ZEA` with a
`PC` matrix and `TAN` with SIP distortion, six positions each, one not finite, and a map of each
with every kind of step. Every area is within 1e-8 of itself (8e-10 seen), the bound the chief
designer approved (2026-12-20): the Jacobian's half-pixel differences magnify the systems' last-bit
differences. Photutils' error messages are checked too, and the page's pixel area example prints
what Photutils prints.

The same file checks `pixel_to_sky_covariance` at six positions in each system, recorded with
Photutils 3.2.0, one with errors that go wholly together and one not finite: every entry is within
1e-8 of the product of its two errors.

## Coming

Nothing: everything in Photutils 3.1.1's `photutils.morphology` and `photutils.utils` is built; the
[coverage page](photutils-coverage.md) lists what is mapped differently.

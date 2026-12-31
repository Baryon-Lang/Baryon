# Photutils' aperture photometry

`photutils.aperture` measures the light inside apertures, shapes laid over an image at the
positions of sources. It is Photutils-Baryon's port of Photutils 3.1.1's module of the same name
(roadmap 4.7.4). So far it has circular, elliptical and rectangular apertures and annuli,
polygon and pill apertures, their masks and bounding boxes, `aperture_photometry`, and
`AperturePhotometry` with its quality flags, `plot` to draw them over an image, and sky
apertures, placed on the sky and carried to pixels through a world coordinate system.
[`ApertureStats`](photutils-aperture-stats.md), the statistics of each aperture's pixels, has a
page of its own. Every name and argument is Photutils'.

```python
from photutils.aperture import CircularAperture, aperture_photometry
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0
    aperture = CircularAperture((150.0, 25.0), 20.0)
    table = aperture_photometry(image, aperture)
    print(f"{table.aperture_sum[0]:.3f}")
```

It prints `8482.300`, the flux of the round source at `(150, 25)`.
[`aperture_photometry.byn`](../examples/aperture_photometry.byn) measures all four sources of the
image with errors, and is run in CI.

## Pixels and positions

A position is `(x, y)` in pixels: `x` counts columns and `y` rows, so the pixel at `(x, y)` is
`data[y, x]`. A pixel's centre sits on whole numbers, so pixel `(0, 0)` covers `x` and `y` from
-0.5 to 0.5. These are Photutils' conventions, and the same as NumPy indexing with the axes
named.

An aperture of many positions is indexed as they are: `apertures[0]` is the aperture at the first,
`apertures[-1]` at the last, `apertures[2:5]` those of a slice, `apertures[[4, 0]]` those of a list
or array of places, and `apertures[mask]` those where a mask is True, such as `apertures[flux >
100.0]`. `len(apertures)` counts them and `for one in apertures:` goes through them. This holds for
all eighteen shapes, on pixels and on the sky. A place past the ends panics, as an array's does.

## `CircularAperture`

| Form | Gives |
| --- | --- |
| `CircularAperture(positions, r)` | Circles of radius `r` pixels about each row `(x, y)` of `positions`, an `N` by 2 `Array[f64, 2]` |
| `CircularAperture((x, y), r)` | One circle; `(30, 40)` as well as `(30.0, 40.0)` |
| `CircularAperture(xycen, r)` | One circle about the two numbers of an array, as [`centroid_2dg`](photutils-centroids.md) gives; every aperture here takes one |
| `CircularAperture([(x1, y1), (x2, y2)], r)` | Circles about a list of positions, as every aperture here takes; write the numbers as floats, `30.0` |
| `aperture.positions` | The positions, `N` by 2 |
| `aperture.r` | The radius |
| `aperture.area` | The circle's exact area, `pi * r**2`, in square pixels |

It raises `ValueError` with Photutils' messages when `r` is not above zero (NaN included), a
position is NaN or infinite, or `positions` does not have two columns.

## `CircularAnnulus`

A ring between two radii: the usual aperture for the sky around a source.

| Form | Gives |
| --- | --- |
| `CircularAnnulus(positions, r_in, r_out)` | Rings from `r_in` to `r_out` pixels about each row `(x, y)` of `positions` |
| `CircularAnnulus((x, y), r_in, r_out)` | One ring |
| `annulus.r_in`, `annulus.r_out` | The radii |
| `annulus.area` | The ring's exact area, `pi * (r_out**2 - r_in**2)` |

It raises `ValueError` with Photutils' messages when a radius is not above zero, `r_out` is not
above `r_in`, or a position is bad as for `CircularAperture`. A pixel counts by the fraction of
it between the circles: the outer circle's fraction less the inner's, never below 0.

The background per pixel is the ring's sum over its area, and the source's flux is its circle's
sum less that background times the circle's area:

```python
from photutils.aperture import CircularAnnulus, CircularAperture, aperture_photometry
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False)
    circle = CircularAperture((150.0, 25.0), 10.0)
    ring = CircularAnnulus((150.0, 25.0), 15.0, 20.0)
    total = aperture_photometry(image, circle)
    sky = aperture_photometry(image, ring)
    background = sky.aperture_sum[0] / ring.area
    flux = total.aperture_sum[0] - background * circle.area
    print(f"background {background:.3f} per pixel, flux {flux:.3f}")
```

It prints `background 5.000 per pixel, flux 8447.630`, as Photutils does. Use the ring's full
area only when the ring lies wholly on the image and nothing in it is masked.

## `EllipticalAperture` and `EllipticalAnnulus`

| Form | Gives |
| --- | --- |
| `EllipticalAperture(positions, a, b, theta=0.0)` | Ellipses of semi-axes `a` (along `x` before turning) and `b`, turned `theta` radians counterclockwise, about each position; `(x, y)` for one |
| `EllipticalAnnulus(positions, a_in, a_out, b_out, b_in=None, theta=0.0)` | Rings between the ellipse `a_in` by `b_in` and the ellipse `a_out` by `b_out`, turned `theta` radians; without `b_in`, the inner ellipse has the outer's shape, `b_in = b_out * a_in / a_out` |
| `.a`, `.b`, `.a_in`, `.a_out`, `.b_in`, `.b_out`, `.theta` | The sizes, and the angle as a `Quantity` in `rad` |
| `.area` | `pi * a * b`, or `pi * (a_out * b_out - a_in * b_in)` |

They raise `ValueError` with Photutils' messages for an axis that is not above zero, an outer
axis not above its inner one, or a bad position. `theta` is a plain number of radians, or an angle
with a unit, such as `theta=30.0 * u.deg`; the field `.theta` is an angle in
`rad` either way, which goes as it is into another aperture or a
[Gaussian PSF](photutils-psf.md). An annulus
takes an angle with a unit by its name only.

An ellipse's pixel fractions follow Photutils' method: each pixel is mapped into the frame where
the ellipse is the unit circle, split into two triangles, and each triangle's overlap with the
circle is found from where its sides cross it.

## `RectangularAperture` and `RectangularAnnulus`

| Form | Gives |
| --- | --- |
| `RectangularAperture(positions, w, h, theta=0.0)` | Rectangles `w` (along `x` before turning) by `h` pixels, turned `theta` radians counterclockwise about their centres, centred on each position; `(x, y)` for one |
| `RectangularAnnulus(positions, w_in, w_out, h_out, h_in=None, theta=0.0)` | Frames between the `w_in` by `h_in` rectangle and the `w_out` by `h_out` one; without `h_in`, the inner rectangle has the outer's shape, `h_in = w_in * h_out / w_out` |
| `.w`, `.h`, `.w_in`, `.w_out`, `.h_in`, `.h_out`, `.theta` | The sizes, and the angle as a `Quantity` in `rad` |
| `.area` | `w * h`, or `w_out * h_out - w_in * h_in` |

They raise `ValueError` with Photutils' messages for a side that is not above zero, an outer side
not above its inner one, or a bad position. A rectangle's exact pixel fractions come from
clipping the rectangle to each pixel's four sides in turn and measuring what is left.

## `PolygonAperture`

An aperture of any shape, given by its corners, has a page of its own,
[Photutils' polygon apertures](photutils-polygon-apertures.md).

## `PillAperture` and `PillAnnulus`

Rectangles with round ends, for the trails of satellites, asteroids and badly tracked stars, have a
page of their own, [Photutils' pill apertures](photutils-pill-apertures.md).

## Masks and bounding boxes

Every aperture has `bbox`, the `BoundingBox` of each of its apertures, and `to_mask(method="exact",
subpixels=5)`, an `ApertureMask` for each: the weight of every pixel of the box, the fraction of
it inside the aperture, found by `method` as `aperture_photometry` finds it. Both are lists in
the order of the positions; for an aperture of one position, `aperture.to_mask().pop()` is its
mask.

```python
from photutils.aperture import CircularAperture
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0
    mask = CircularAperture((150.0, 25.0), 10.0).to_mask().pop()
    print(mask.bbox.ixmin, mask.bbox.ixmax, mask.bbox.iymin, mask.bbox.iymax)
    weighted = mask.multiply(image)
    if weighted is not None:
        print(f"{weighted.sum():.3f}")
```

It prints `140 161 15 36` and `8447.650`, the same sum `aperture_photometry` gives. When only the
area on the image is wanted, `aperture.area_overlap(image, mask=None, method="exact", subpixels=5)`
gives it for each position: the sum of the weights on pixels that `mask` does not mark, NaN where
the aperture misses the image.

| `BoundingBox` | Gives |
| --- | --- |
| `BoundingBox(ixmin, ixmax, iymin, iymax)` | Columns `ixmin` up to but not including `ixmax`, rows `iymin` up to but not including `iymax`; `ValueError` when a minimum is above its maximum |
| `BoundingBox.from_float(xmin, xmax, ymin, ymax)` | The smallest box holding a rectangle given in fractions of a pixel; `ValueError` when a minimum is above its maximum or an edge is not finite |
| `BoundingBox((x1, x2, y1, y2))` | The same, each pair in either order, so it never raises |
| `.ixmin`, `.ixmax`, `.iymin`, `.iymax` | The bounds |
| `.shape` | `(rows, columns)` |
| `.center` | `(y, x)`, NumPy's order, as Photutils gives it |
| `.extent` | `(left, right, bottom, top)`, the pixel edges, for drawing |
| `.get_overlap_slices((rows, columns))` | The pixels it shares with an image of that shape, as two `ObjectSlice`s: on the image, and counted from the box's corner. `None` when it misses the image |
| `.union(other)` | The smallest box holding both |
| `.intersection(other)` | The pixels both hold, or `None` |
| `a == b` | Whether they cover the same pixels |

| `ApertureMask` | Gives |
| --- | --- |
| `ApertureMask(data, bbox)` | Weights `data` over `bbox`; `ValueError` when their shapes differ |
| `.data`, `.bbox`, `.shape` | The weights, the box and its shape |
| `.get_overlap_slices(shape)` | That of its box |
| `.to_image(shape)` | An image of `shape`, 0 but for the weights in their place, or `None` when the box misses it |
| `.cutout(data, fill_value=0.0)` | The pixels of `data` under the box, `fill_value` where the box runs off it, or `None`; always a copy |
| `.multiply(data, fill_value=0.0)` | The cutout times the weights, `fill_value` where a weight is 0, or `None` |
| `.get_values(data, mask=None)` | `data * weight` for each pixel with a positive weight that `mask` does not mark, row by row |

## Drawing apertures

`aperture.plot(ax, origin=(0.0, 0.0), color="", lw=1.0, fill=False)` draws each aperture's
outline on a [`byplot`](plotting.md) axes as a [patch](plot-patches.md), shifted by
`-origin`; `bbox.plot(...)`, with the same arguments, draws a `BoundingBox` along its pixels'
outer edges. As in Photutils, an aperture is drawn unfilled in black, 1 point wide, unless
`color`, `lw` or `fill` say otherwise; a ring or frame drawn with `fill=True` keeps its hole.

```python
import byplot as plt
from photutils.aperture import CircularAnnulus, CircularAperture
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, OSError | ValueError]:
    image = make_4gaussians_image(noise=False)
    ax = plt.axes()
    ax.imshow(image, origin="lower")
    CircularAperture((150.0, 25.0), 10.0).plot(ax, color="w", lw=1.5)
    CircularAnnulus((150.0, 25.0), 14.0, 20.0).plot(ax, color="r", lw=1.5)
    ax.savefig("apertures.png")
```

## Sky apertures

Sky apertures are placed at [`SkyCoord`](sky-coordinates.md) positions, sized in angles and
carried to pixels through a world coordinate system. They have a page of their own,
[Photutils' sky apertures](photutils-sky-apertures.md).

## `aperture_photometry`

`aperture_photometry(data, apertures, error=None, mask=None, method="exact", subpixels=5,
*, wcs=None)` sums `data`, an `Array[f64, 2]` with its background already subtracted, inside
each aperture. `apertures` is any of the nine apertures above, or a
[sky aperture](#sky-apertures) with `wcs=`, the system that carries it into the image. Each
pixel counts by the fraction of it the aperture covers, found by `method`:

| `method` | The fraction of a pixel |
| --- | --- |
| `"exact"` | The exact area of the pixel inside the aperture |
| `"center"` | 1 when the pixel's centre is inside the aperture, else 0 |
| `"subpixel"` | The share of `subpixels` by `subpixels` points spread over the pixel that are inside |

`error` is each pixel's 1-sigma error, an image of `data`'s shape that should include every
source of noise, the sources' own Poisson noise too. `mask` is an `Array[bool, 2]` of `data`'s
shape; pixels marked `True` are left out of the sums.

It returns a [data frame](dataframes.md) of `ApertureRow`s, one per position, so
`table["aperture_sum"]` and `table.aperture_sum` are a column, `print(table)` shows it, and
`table.assign(flux=...)` adds one:

| Column | Holds |
| --- | --- |
| `id` | `1, 2, 3, ...` |
| `x_center`, `y_center` | Each aperture's position |
| `sky_center` | With `wcs`, whose rows are `SkyApertureRow`s: each centre on the sky, a `SkyCoord`, a sky aperture's own positions or the pixel centres |
| `aperture_sum` | The sum of `data * fraction` over the aperture's pixels |
| `aperture_sum_err` | The square root of the sum of `(error * fraction)**2`; NaN without `error` |

An aperture with no covered pixel on the image has a NaN sum. A NaN or infinite pixel inside an
aperture makes its sum NaN or infinite, as in Photutils; mask such pixels to leave them out.
`aperture_photometry` raises `ValueError` with Photutils' messages for an unknown method,
`subpixels` below 1 with `"subpixel"`, or an `error` or `mask` whose shape is not `data`'s.

Cost: one pass over each aperture's bounding box, `(2r + 2)**2` pixels or fewer, with `r` the outer
radius or semi-axis. The positions are shared among the cores, and the sums have the same bits on
any number of them: 100,000 circles of 4 pixels take 0.12 s on 4 cores and 0.40 s on one. The exact
method does the geometry only for the pixels an edge crosses.

## `AperturePhotometry` and quality flags

`AperturePhotometry(data, apertures, error=None, mask=None, method="exact", subpixels=5,
segmentation_image=None, labels=None, mask_method="none", wcs=None)` is Photutils' newer
interface. It takes the same apertures, and `sky_center`, as `aperture_photometry`, and
measures as it does, with three differences:
NaN and infinite data pixels are left out instead of spoiling the sum, every aperture gets the
area that counted, and every aperture gets quality flags saying what went wrong.

```python
from math import nan

from photutils.aperture import AperturePhotometry, CircularAperture
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0
    image[25, 150] = nan
    error: Array[f64, 2] = Array.zeros((100, 200)) + 5.0
    positions: Array[f64, 2] = Array.zeros((2, 2))
    positions[0, 0] = 150.0
    positions[0, 1] = 25.0
    positions[1, 0] = 195.0
    positions[1, 1] = 40.0
    phot = AperturePhotometry(image, CircularAperture(positions, 10.0), error=error)
    flux = phot.flux
    flux_err = phot.flux_err
    area = phot.area
    flags = phot.flags
    for k in range(2):
        print(f"{flux[k]:.3f} {flux_err[k]:.3f} {area[k]:.3f} {flags[k]}")
    print(phot.decode_flags())
```

It prints `8297.650 86.868 313.159 16`, `78.017 76.896 243.942 2` and
`{1: ['non_finite_data'], 2: ['partial_overlap']}`, as Photutils does: the first source lost
its NaN centre pixel, and the second aperture runs off the image's right edge.

| Property or method | Gives |
| --- | --- |
| `.flux` | The sum of `data * fraction` over each aperture's pixels that counted; NaN for an aperture with no overlap |
| `.flux_err` | The square root of the summed `(error * fraction)**2`; NaN without `error` |
| `.area` | The summed fractions of the pixels that counted, in square pixels: masked, NaN and off-image pixels do not count |
| `.flags` | Each aperture's flag bits, `Array[int, 1]` |
| `.id`, `.x_center`, `.y_center`, `.n_positions` | As in `aperture_photometry`'s table, and the count |
| `.method`, `.subpixels`, `.mask_method` | The arguments |
| `.decode_flags()` | The names of each aperture's flags, a `dict` by `id`; with several apertures, a list for each |
| `.to_table()` | A `DataFrame` of `id`, `x_center`, `y_center`, `flux`, `flux_err`, `area` and `flags`, a row per position, for a photometry of one aperture |

| Flag | Bit | Set when |
| --- | --- | --- |
| `no_overlap` | 1 | No weighted pixel of the aperture is on the image; the flux, error and area are NaN |
| `partial_overlap` | 2 | Some weighted pixels are on the image and some off it |
| `no_pixels` | 4 | No weighted pixel is on the image, as for an aperture off the image or one so small that no pixel centre is inside with `"center"` |
| `masked_pixels` | 8 | `mask` marks a weighted pixel |
| `non_finite_data` | 16 | A weighted pixel's data is NaN or infinite |
| `non_finite_error` | 32 | A weighted pixel's error is NaN or infinite, so the error is too |
| `neighbor_pixels` | 64 | Segmentation masking left out or corrected a weighted pixel of another source |
| `uncorrected_pixels` | 128 | With `mask_method="correct"`, a neighbour's pixel could not be corrected and was left out |
| `all_masked` | 256 | Every weighted pixel on the image was left out |

`decode_aperture_flags(flags)` names the bits of one flag value, lowest first, or of each value
of a list or an `Array[int, 1]`, and raises `ValueError` for a negative value. The other bits of
Photutils' flag table, 512 to 16384, belong to
[`ApertureStats`](photutils-aperture-stats.md); it names them too. With `return_bit_values=True` it
gives the bits as numbers: `decode_aperture_flags(10, return_bit_values=True)` is `[2, 8]`.

### Images that carry their own mask and errors

`AperturePhotometry` and [`ApertureStats`](photutils-aperture-stats.md) take an [`NDData` or a
`CCDData`](astrobaryon-nddata.md) in place of an array, and read the rest from it: its mask, its
errors where they are a `StdDevUncertainty`, and its world coordinate system, which also places
sky apertures. So an image calibrated with `CCDData`'s arithmetic, or read from a FITS file, is
measured as it is:

```python
from astrobaryon import units as u
from astrobaryon.nddata import CCDData, StdDevUncertainty
from photutils.aperture import AperturePhotometry, EllipticalAperture
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0
    dead: Array[bool, 2] = Array.zeros((100, 200), dtype=bool)
    dead[25, 150] = True
    error = StdDevUncertainty(Array.zeros((100, 200)) + 5.0)
    frame = CCDData(image, unit="adu", uncertainty=error, mask=dead)
    ellipse = EllipticalAperture((150.0, 25.0), 10.0, 6.0, theta=30.0 * u.deg)
    phot = AperturePhotometry(frame, ellipse)
    print(f"{phot.flux[0]:.3f} {phot.flux_err[0]:.3f} {phot.area[0]:.3f} {phot.unit}")
    print(phot.decode_flags())
```

```text
7800.801 66.722 187.496 adu
{1: ['masked_pixels']}
```

The measurements are plain numbers in the image's unit, where Photutils gives a `Quantity`, and
`phot.unit` is that unit's name, as `stats.unit` is. It is the image's own text, `""` for an
array. The unit of an image is known only when the program runs, and a
[quantity's](units.md) when it is compiled, so a program that wants one names the unit itself:
`flux = phot.flux * u.adu`. Nothing checks that it is the image's; compare `phot.unit == "adu"`
first where files may differ. As in
Photutils, a `VarianceUncertainty` or an `InverseVariance` gives no errors here;
[PSF photometry](photutils-psf-photometry.md) turns them into standard deviations. `error=`, `mask=`
and `wcs=` are not arguments of this form: Photutils ignores them with a warning. It costs a copy of
the image and what it carries. For a function that takes only an array, pass `frame.data` and
`mask=frame.mask`, as in `Background2D(frame.data, 50, mask=frame.mask)`.

### Several apertures at once

A list of apertures at the same positions is measured in one call, as in Photutils: circles of
several radii for a curve of growth, or a circle and a ring for the sky around it. Then `flux`,
`flux_err`, `area` and `flags` have a row per position and a column per aperture, in the list's
order.

```python
from photutils.aperture import AperturePhotometry, CircularAperture
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0
    stars = [(150.0, 25.0), (90.0, 60.0)]
    circles = [CircularAperture(stars, r) for r in [5.0, 10.0, 20.0]]
    flux = AperturePhotometry(image, circles).flux
    for k in range(2):
        print(f"{flux[k, 0]:.1f} {flux[k, 1]:.1f} {flux[k, 2]:.1f}")
```

It prints, as Photutils does:

```text
6334.9 8447.6 8482.3
13736.2 35026.7 49357.2
```

A list of different shapes is declared `list[AnyPixelAperture]`, or `list[AnySkyAperture]` for
sky apertures with `wcs=`:

```python
from photutils.aperture import AnyPixelAperture, AperturePhotometry
from photutils.aperture import CircularAnnulus, CircularAperture
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False)
    star = (150.0, 25.0)
    shapes: list[AnyPixelAperture] = []
    shapes.append(CircularAperture(star, 10.0))
    shapes.append(CircularAnnulus(star, 15.0, 20.0))
    phot = AperturePhotometry(image, shapes)
    sky = phot.flux[0, 1] / phot.area[0, 1]
    print(f"{phot.flux[0, 0] - sky * phot.area[0, 0]:.3f}")
```

It prints, as Photutils does:

```text
8447.630
```

Unlike a ring's full `area`, `phot.area` counts only the pixels measured,
so this holds for a ring that the image's edge cuts or a mask covers in part.

An empty list, and apertures whose positions are not all the same, raise `ValueError` with
Photutils' messages. In a function's signature, the type with several apertures is
`AperturePhotometry[Array[f64, 2], Array[int, 2]]`, and with one it is `AperturePhotometry`.

A function of your own takes any aperture through the traits `PixelAperture` and `SkyAperture`:
`def flux[A: PixelAperture](image: Array[f64, 2], aperture: A)`.

### Masking neighbouring sources

A segmentation image, from
[`detect_sources` or `deblend_sources`](photutils-segmentation.md), says which source each pixel
belongs to. Given one as `segmentation_image`, with `labels`, one source label per position,
`AperturePhotometry` keeps other sources' light out of each aperture. `mask_method` says how:

| `mask_method` | Pixels that count |
| --- | --- |
| `"none"` | Every pixel; the segmentation image is not read |
| `"mask"` | All but other sources' pixels |
| `"source_only"` | Only the position's own source's pixels |
| `"background_only"` | Only pixels of no source, as for a sky annulus; `labels` is not needed |
| `"correct"` | Every pixel, but another source's pixel reads the data and error of the pixel mirrored across the aperture's centre pixel; when that pixel is off the aperture's box on the image, another source's, or masked, the pixel is left out and flagged `uncorrected_pixels` |

A label of 0 turns masking off for its aperture, except with `"background_only"`. Masked and
NaN pixels are left out before the segmentation image is read, so they never count as
neighbours. The arguments are checked in Photutils' order with its messages: an unknown
`mask_method`; `labels` that are not one per position; no `segmentation_image`, or one of
another shape, when `mask_method` is not `"none"`; no `labels` when it is not `"none"` or
`"background_only"`; and labels the image does not have, listed in increasing order.

`AperturePhotometry` measures when it is made, so its arguments' errors are raised there:
`ValueError` with Photutils' messages for an `error` or `mask` whose shape is not `data`'s, an
unknown method, `subpixels` below 1 with `"subpixel"`, or segmentation arguments that do not
fit. Cost: as `aperture_photometry` for each aperture, plus,
outside `"exact"`, a pass over the off-image pixels of each box the image's edge cuts.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.aperture import CircularAperture, CircularAnnulus, aperture_photometry` | The same | None |
| `CircularAnnulus((30, 40), r_in=5, r_out=8)` | `CircularAnnulus((30.0, 40.0), 5.0, 8.0)` | None |
| `EllipticalAperture((30, 40), a=6, b=3, theta=Angle(30, "deg"))` | `EllipticalAperture((30.0, 40.0), 6.0, 3.0, theta=30.0 * u.deg)` | `aperture.theta` is in `rad`, also for an angle given in degrees |
| `EllipticalAnnulus((30, 40), a_in=6, a_out=9, b_out=5)` | `EllipticalAnnulus((30.0, 40.0), 6.0, 9.0, 5.0)` | None |
| `RectangularAperture((30, 40), w=8, h=4, theta=0.5)` | `RectangularAperture((30.0, 40.0), 8.0, 4.0, theta=0.5)` | None |
| `RectangularAnnulus((30, 40), w_in=8, w_out=12, h_out=6)` | `RectangularAnnulus((30.0, 40.0), 8.0, 12.0, 6.0)` | None |
| `PolygonAperture`, `to_polygon` | The same | On [their own page](photutils-polygon-apertures.md#for-photutils-users) |
| `CircularAperture([(30, 40), (50, 60)], r=3)` | `CircularAperture([(30.0, 40.0), (50.0, 60.0)], r=3)` | Positions are floats: a tuple of whole numbers is a compile error |
| `aperture.area` | The same | None |
| `apertures[0]`, `apertures[2:5]`, `apertures[mask]`, `len(apertures)`, `for one in apertures` | The same | `apertures[0]` keeps a list of one position and can be indexed, where Photutils raises `TypeError` |
| `aperture_photometry(data, aperture, error=error, mask=mask, method="subpixel", subpixels=5)` | The same | None: the same sums and errors, to the bit |
| `table["aperture_sum"]`, `print(table)` | The same | A `DataFrame`, not a `QTable`: no metadata |
| `table["aperture_sum_err"]` | The same | NaN without `error`, where Photutils leaves the column out |
| A list of apertures, `aperture_photometry(data, [a1, a2])` | `AperturePhotometry(data, [a1, a2])`, or one call per aperture | `AperturePhotometry`'s `flux[k, j]` is `aperture_sum_j` of row `k`; columns named when the program runs, `aperture_sum_0`, ..., wait for idea I.89 |
| `aperture_photometry(data, sky_aperture, wcs=w)`, `AperturePhotometry(data, sky_aperture, wcs=w)` | The same | `wcs` is needed with a sky aperture: leaving it out is a compile error, where Photutils raises `ValueError` |
| `aperture_photometry(data, aperture, wcs=w)` with a pixel aperture; `table["sky_center"]`, `phot.sky_center` | The same | A column of `SkyCoord`, there only with `wcs=`, which is a keyword; of `AperturePhotometry` one `SkyCoord` of every aperture, or `None` without `wcs` or a sky aperture |
| `AperturePhotometry(nddata, aperture)` | The same, for an `NDData` or a `CCDData` | [Plain numbers in its unit](#images-that-carry-their-own-mask-and-errors); `error=`, `mask=` and `wcs=` beside it are a compile error, where Photutils ignores them with a warning |
| `aperture_photometry(nddata, aperture)` | `AperturePhotometry(nddata, aperture)` | None |
| `Quantity` data; `phot.flux.unit` | An `NDData` or a `CCDData` with its unit; `phot.unit` | [Plain numbers and the unit's name](#images-that-carry-their-own-mask-and-errors); `phot.flux * u.electron` makes a quantity |
| `aperture.to_mask()` for one position | `aperture.to_mask().pop()` | Baryon always gives a list, one mask per position |
| `aperture.bbox` for one position | `aperture.bbox[0]` | A list, as for masks |
| `BoundingBox.from_float(xmin, xmax, ymin, ymax)` | The same | An edge that is not finite raises `ValueError`, also where Photutils raises `OverflowError` |
| `aperture.area_overlap(data, mask=mask)` for one position | `aperture.area_overlap(data, mask=mask)[0]` | An array, one area per position |
| `large, small = mask.get_overlap_slices(data.shape)` | The same once it is known not to be `None`; `data[large.row_start:large.row_stop, large.column_start:large.column_stop]` | `None` in place of `(None, None)`, and `ObjectSlice`s in place of pairs of slices; as for `bbox` |
| `mask.cutout(data, copy=False)` | `mask.cutout(data)` | Always a copy |
| `aperture.plot(ax=ax, color="white", lw=1.5)` | `aperture.plot(ax, color="w", lw=1.5)` | `ax` is needed, as `byplot` has no current axes; only `color`, `lw` and `fill` are taken; nothing is returned, where Photutils returns the patches; color names are `byplot`'s |
| `bbox.plot(ax=ax)` | `bbox.plot(ax)` | As for apertures |
| `AperturePhotometry(data, aperture, error=error, mask=mask)` | The same | None: the same fluxes, errors, areas and flags, to the bit |
| `phot.flux` for an aperture of one position | `phot.flux[0]` | Always an array; Photutils gives a number for a single position |
| `phot.area` | The same | A number of square pixels, not a `Quantity` |
| `phot.to_table()` | The same, for one aperture | A `DataFrame`, without `sky_center`: add it as a [column of positions](astrobaryon-table.md#columns-of-positions), with `sky = phot.sky_center` and, under `if sky is not None:`, `table.assign(sky_center=sky.copy())`; with several apertures read the properties |
| `AperturePhotometry(..., segmentation_image=segm, labels=labels, mask_method="mask")` | The same, with `labels` a `list[int]` | `labels` is always a list, even for one position; `.segmentation_image` and `.labels` are not kept on the result |
| `AperturePhotometry(data, [a1, a2])` | The same; a list of different shapes is declared `list[AnyPixelAperture]` | None: the same shape of result, to the bit |
| `AperturePhotometry(..., n_threads=4)` | Nothing to pass | Every core is used, with the same bits |
| `decode_aperture_flags(flags, return_bit_values=True)` | The same | `return_bit_values` is written out as `True` or `False`, since the type of the result depends on it |
| `phot.decode_flags(return_bit_values=True)` | `decode_aperture_flags(phot.flags, return_bit_values=True)` | A list for each aperture, not a `dict` |

[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

## Side by side with Photutils

```python
# Photutils
import numpy as np
from photutils.aperture import CircularAperture, aperture_photometry
from photutils.datasets import make_4gaussians_image

image = make_4gaussians_image(noise=False) - 5.0
aperture = CircularAperture([(160, 70), (25, 40), (150, 25), (90, 60)], r=20.0)
table = aperture_photometry(image, aperture, error=np.full(image.shape, 5.0))
for row in table:
    print(f"{row['aperture_sum']:.3f} +- {row['aperture_sum_err']:.3f}")
```

```python
# Photutils-Baryon
from photutils.aperture import CircularAperture, aperture_photometry
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0
    error: Array[f64, 2] = Array.zeros((100, 200)) + 5.0
    positions = [(160.0, 70.0), (25.0, 40.0), (150.0, 25.0), (90.0, 60.0)]
    table = aperture_photometry(image, CircularAperture(positions, r=20.0), error=error)
    for row in table.itertuples():
        print(f"{row.aperture_sum:.3f} +- {row.aperture_sum_err:.3f}")
```

Both print `10028.785 +- 175.680`, `5607.155 +- 175.680`, `8482.300 +- 175.680` and
`49357.192 +- 175.680`.

## Validation

`crates/driver/tests/build/photutils.rs` checks the port against Photutils 3.1.1 in values that
`tests/fixtures/photutils/record.py` recorded:

- The fraction of each pixel a circle covers, from `circular_overlap_grid`, on 120 random grids,
  exactly and with 1 to 7 subpixels.
- `to_mask` of 84 random apertures, 12 of each shape: every bounding box and weight.
- `aperture_photometry` in 60 calls of five random positions each for every shape, circles,
  ellipses and rectangles and their rings at random angles, and polygons of 3 to 20 corners,
  convex or star-shaped, given either way round, some partly or wholly off the image, with every
  method, sizes from 0.02 to 28 pixels, and with and without an error image and a mask: 2,100
  sums and 1,050 errors.
- A polygon's area, perimeter, corner count, bounding box and stored corners.
- `AperturePhotometry` in 20 calls of five random positions for every shape on images with NaN
  and infinite data pixels and NaN error pixels, with every method and with and without an
  error image and a mask: 700 fluxes, errors and areas, and 700 flags, every one Photutils'.
- `AperturePhotometry` with a list of apertures in 48 calls: one to four circles, or a circle, a
  ring, an ellipse and a rectangle, with every method and `mask_method`. Each circle alone gives
  the same bits.
- `AperturePhotometry` with segmentation masking, in the segmentation tests: 80 calls, sixteen
  of each `mask_method`, on deblended blends of stars with NaN pixels, with circles, rings,
  ellipses and rectangles, every method, some masks and error images, positions on sources, off
  them and partly off the image, and labels of 0 or none. Every flux, error and area has
  Photutils' bits, and every flag is Photutils'.

Every value agrees to the last bit with Photutils running on Baryon's [correctly rounded
functions](array-functions.md#correct-rounding): the port visits the same pixels in the same order
with the same arithmetic as Photutils' Cython driver. The tests also check Photutils' thirty-three
error messages and what `BoundingBox` and `ApertureMask` print for a mask that runs off the image.

The measurements of an `NDData` and a `CCDData`, with each kind of uncertainty, a mask and a world
coordinate system, by every form of `AperturePhotometry` and `ApertureStats` and by `PSFPhotometry`,
and of apertures and models whose angle has a unit, print the ten digits Photutils prints
(`tests/fixtures/nddata_photometry/`).

## Coming

- `aperture_photometry` with a list of apertures, whose columns are named when the program runs.

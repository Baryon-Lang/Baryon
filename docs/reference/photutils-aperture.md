# Photutils' aperture photometry

`photutils.aperture` measures the light inside apertures, shapes laid over an image at the
positions of sources. It is Photutils-Baryon's port of Photutils 3.1.1's module of the same name
(roadmap 4.7.4). So far it has circular, elliptical and rectangular apertures and annuli,
polygon apertures, their masks and bounding boxes, `aperture_photometry`, and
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

## `CircularAperture`

| Form | Gives |
| --- | --- |
| `CircularAperture(positions, r)` | Circles of radius `r` pixels about each row `(x, y)` of `positions`, an `N` by 2 `Array[f64, 2]` |
| `CircularAperture((x, y), r)` | One circle |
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
| `.a`, `.b`, `.a_in`, `.a_out`, `.b_in`, `.b_out`, `.theta` | The sizes and the angle |
| `.area` | `pi * a * b`, or `pi * (a_out * b_out - a_in * b_in)` |

They raise `ValueError` with Photutils' messages for an axis that is not above zero, an outer
axis not above its inner one, or a bad position. `theta` is a plain number of radians, as
Photutils takes a number; an angle with units is not taken yet.

An ellipse's pixel fractions follow Photutils' method: each pixel is mapped into the frame where
the ellipse is the unit circle, split into two triangles, and each triangle's overlap with the
circle is found from where its sides cross it.

## `RectangularAperture` and `RectangularAnnulus`

| Form | Gives |
| --- | --- |
| `RectangularAperture(positions, w, h, theta=0.0)` | Rectangles `w` (along `x` before turning) by `h` pixels, turned `theta` radians counterclockwise about their centres, centred on each position; `(x, y)` for one |
| `RectangularAnnulus(positions, w_in, w_out, h_out, h_in=None, theta=0.0)` | Frames between the `w_in` by `h_in` rectangle and the `w_out` by `h_out` one; without `h_in`, the inner rectangle has the outer's shape, `h_in = w_in * h_out / w_out` |
| `.w`, `.h`, `.w_in`, `.w_out`, `.h_in`, `.h_out`, `.theta` | The sizes and the angle |
| `.area` | `w * h`, or `w_out * h_out - w_in * h_in` |

They raise `ValueError` with Photutils' messages for a side that is not above zero, an outer side
not above its inner one, or a bad position. A rectangle's exact pixel fractions come from
clipping the rectangle to each pixel's four sides in turn and measuring what is left.

## `PolygonAperture`

| Form | Gives |
| --- | --- |
| `PolygonAperture(positions, vertex_offsets)` | Polygons whose corners lie `vertex_offsets`, an `n` by 2 array of `(dx, dy)` rows, from each position; `(x, y)` for one |
| `.vertex_offsets` | The corners, counterclockwise: corners given clockwise are stored reversed |
| `.area` | The exact area, by the shoelace formula |
| `.perimeter` | The length of the sides |
| `.n_vertices` | The number of corners |

The polygon may be convex or not, and need not be centred on its position: its bounding box is
the corners' extent. It raises `ValueError` with Photutils' messages for corners that are not
`n` by 2, fewer than 3 corners, a corner that is not finite, no area, a corner repeated next to
itself, sides that cross, or a bad position.

```python
from math import cos, pi, sin

from photutils.aperture import PolygonAperture, aperture_photometry
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0
    corners: Array[f64, 2] = Array.zeros((6, 2))
    for k in range(6):
        angle = float(k) * (2.0 * pi / 6.0)
        corners[k, 0] = 20.0 * cos(angle)
        corners[k, 1] = 20.0 * sin(angle)
    hexagon = PolygonAperture((150.0, 25.0), corners)
    table = aperture_photometry(image, hexagon)
    print(f"{hexagon.area:.3f} {table.aperture_sum[0]:.3f}")
```

It prints `1039.230 8482.299`: the hexagon of corner radius 20 holds nearly all of the source the
circle of radius 20 measured above. A convex polygon's exact pixel fractions come from clipping
it to each pixel that its sides cross; a pixel wholly inside or outside it is decided by its
sides' inward normals, without clipping. Any other polygon is clipped at every pixel of its box.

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

It prints `140 161 15 36` and `8447.650`, the same sum `aperture_photometry` gives.

| `BoundingBox` | Gives |
| --- | --- |
| `BoundingBox(ixmin, ixmax, iymin, iymax)` | Columns `ixmin` up to but not including `ixmax`, rows `iymin` up to but not including `iymax`; `ValueError` when a minimum is above its maximum |
| `BoundingBox((x1, x2, y1, y2))` | The same, each pair in either order, so it never raises |
| `.ixmin`, `.ixmax`, `.iymin`, `.iymax` | The bounds |
| `.shape` | `(rows, columns)` |
| `.center` | `(y, x)`, NumPy's order, as Photutils gives it |
| `.extent` | `(left, right, bottom, top)`, the pixel edges, for drawing |
| `.union(other)` | The smallest box holding both |
| `.intersection(other)` | The pixels both hold, or `None` |
| `a == b` | Whether they cover the same pixels |

| `ApertureMask` | Gives |
| --- | --- |
| `ApertureMask(data, bbox)` | Weights `data` over `bbox`; `ValueError` when their shapes differ |
| `.data`, `.bbox`, `.shape` | The weights, the box and its shape |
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

A sky aperture is placed at positions on the sky, [`SkyCoord`](sky-coordinates.md)s,
and sized in angles: `SkyCircularAperture(positions, r)`, `SkyCircularAnnulus(positions, r_in,
r_out)`, `SkyEllipticalAperture(positions, a, b, theta=0.0 * u.deg)`,
`SkyEllipticalAnnulus(positions, a_in, a_out, b_out, b_in=None, theta=0.0 * u.deg)`,
`SkyRectangularAperture(positions, w, h, theta=0.0 * u.deg)` and
`SkyRectangularAnnulus(positions, w_in, w_out, h_out, h_in=None, theta=0.0 * u.deg)`.
`positions` is one `SkyCoord` or a list of them. Sizes are angles, held in arcseconds, and
`theta` is a position angle, east of north, held in degrees.

`sky.to_pixel(wcs)` carries a sky aperture into an image through a
[world coordinate system](astrobaryon-wcs.md), and `aperture.to_sky(wcs)` carries any of the
six pixel shapes back. The positions go through the system one by one, distortion included,
from the system's frame or into it. The size and angle go through the system's Jacobian, its
local stretch and turn, at the first position only, so every position of one aperture shares
one shape, as in Photutils. A circle keeps its shape with its radius scaled by the mean pixel
scale; an ellipse or rectangle becomes the ellipse or rectangle that best matches its image; an
annulus carries its outer shape and keeps the inner one in proportion. A position angle given
in another frame than the system's, such as a Galactic angle through an ICRS system, is turned
by the angle between the two frames' norths. A circle or ring carried with `as_ellipse=True`,
`circle.to_sky(wcs, as_ellipse=True)` or `sky_circle.to_pixel(wcs, as_ellipse=True)`, becomes
instead its image under the Jacobian, an ellipse or elliptical ring whose axes are the
Jacobian's stretches along its principal axes. The result's type is a union of the circle's and
the ellipse's, as Photutils returns either; read it with `match`.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.wcs import WCS
from photutils.aperture import CircularAperture, SkyEllipticalAperture


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([512.5, 512.5])
    w.wcs.crval = Array([150.1163, 2.2055])
    w.wcs.cdelt = Array([-0.0002, 0.0002])
    star = SkyCoord(ra=150.12 * u.deg, dec=2.21 * u.deg)
    sky = SkyEllipticalAperture(star, 3.0 * u.arcsec, 1.5 * u.arcsec, theta=30.0 * u.deg)
    pixels = sky.to_pixel(w)
    x = pixels.positions[0, 0]
    y = pixels.positions[0, 1]
    print(f"({x:.3f}, {y:.3f}) a {pixels.a:.4f} b {pixels.b:.4f} theta {pixels.theta:.6f}")
    back = CircularAperture((x, y), 5.0).to_sky(w)
    print(f"r {back.r.value:.4f} arcsec, RA {back.positions[0].ra.degree:.6f}")
```

It prints what Photutils prints for the same system:

```text
(493.014, 534.000) a 4.1667 b 2.0833 theta 2.094393
r 3.6000 arcsec, RA 150.120000
```

With 0.72 arcseconds a pixel, the 3 by 1.5 arcsecond ellipse is 4.17 by 2.08 pixels, and its
position angle of 30 degrees east of north is 120 degrees from the pixel `x` axis, as east is
to the left. A sky size that is not above zero, or an outer size not above its inner one,
raises Photutils' `ValueError`; so does a position the system cannot place, such as one on the
far side of a `SIN` projection, and a pixel outside the projection.

`SkyPolygonAperture(positions, vertex_offsets)` is a polygon of one shape at each position on
the sky, its corners `vertex_offsets` an `n` by 2 array of angles, `Array([[d_lon, d_lat],
...]) * u.arcsec`, each a spherical offset from the position: east along the great circle
through it, then north. The corners are held in arcseconds, anticlockwise, and checked as
`PolygonAperture` checks its corners. `n_vertices`, `perimeter` (arcseconds, in the offset
plane) and `vertices()`, the corners on the sky about each position, describe it. A polygon
goes to pixels corner by corner, not through the Jacobian: `to_pixel` carries the corners
about the first position through the system and takes their pixel offsets from that
position's pixel as the shape at every position; `PolygonAperture.to_sky` does the reverse.
`aperture_photometry`, `AperturePhotometry` and `ApertureStats` take it with `wcs=` as they take
the other sky apertures.

## `aperture_photometry`

`aperture_photometry(data, apertures, error=None, mask=None, method="exact", subpixels=5,
wcs=None)` sums `data`, an `Array[f64, 2]` with its background already subtracted, inside
each aperture. `apertures` is any of the seven apertures above, or a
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

It returns a `PhotometryTable`, one entry per position:

| Field | Holds |
| --- | --- |
| `id` | `1, 2, 3, ...`, `Array[int, 1]` |
| `x_center`, `y_center` | Each aperture's position |
| `aperture_sum` | The sum of `data * fraction` over the aperture's pixels |
| `aperture_sum_err` | The square root of the sum of `(error * fraction)**2`, or `None` without `error` |
| `sky_center` | Each centre on the sky, a `list[SkyCoord]`: a sky aperture's own positions, or the pixel centres through `wcs`; `None` with neither |

An aperture with no covered pixel on the image has a NaN sum. A NaN or infinite pixel inside an
aperture makes its sum NaN or infinite, as in Photutils; mask such pixels to leave them out.
`aperture_photometry` raises `ValueError` with Photutils' messages for an unknown method,
`subpixels` below 1 with `"subpixel"`, or an `error` or `mask` whose shape is not `data`'s.

`aperture_sum_err` is optional, so name it and test it before use. Copy any other column you
still need first, as the example does: taking a field moves the table.

Cost: one pass over each aperture's bounding box, `(2r + 2)**2` pixels or fewer, with `r` the
outer radius or semi-axis. The exact method does the geometry only for the pixels an edge
crosses.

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
| `.decode_flags()` | The names of each aperture's flags, a `dict` by `id` |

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
of an `Array[int, 1]`, and raises `ValueError` for a negative value. The other bits of
Photutils' flag table, 512 to 16384, belong to
[`ApertureStats`](photutils-aperture-stats.md); it names them too.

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
fit. Cost: as `aperture_photometry`, plus,
outside `"exact"`, a pass over the off-image pixels of each box the image's edge cuts.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.aperture import CircularAperture, CircularAnnulus, aperture_photometry` | The same | None |
| `CircularAnnulus((30, 40), r_in=5, r_out=8)` | `CircularAnnulus((30.0, 40.0), 5.0, 8.0)` | None |
| `EllipticalAperture((30, 40), a=6, b=3, theta=Angle(30, "deg"))` | `EllipticalAperture((30.0, 40.0), 6.0, 3.0, theta=radians(30.0))` | `theta` is in radians; an angle with units is not taken yet |
| `EllipticalAnnulus((30, 40), a_in=6, a_out=9, b_out=5)` | `EllipticalAnnulus((30.0, 40.0), 6.0, 9.0, 5.0)` | None |
| `RectangularAperture((30, 40), w=8, h=4, theta=0.5)` | `RectangularAperture((30.0, 40.0), 8.0, 4.0, theta=0.5)` | None |
| `RectangularAnnulus((30, 40), w_in=8, w_out=12, h_out=6)` | `RectangularAnnulus((30.0, 40.0), 8.0, 12.0, 6.0)` | None |
| `PolygonAperture((30, 40), [(0, 0), (4, 0), (4, 3)])` | `PolygonAperture((30.0, 40.0), corners)` with `corners` a 3 by 2 array | A list of tuples is not taken yet |
| `PolygonAperture.from_vertices`, `from_regular_polygon`; `is_regular`, `side_length` and the other regular-polygon properties | Not yet built | Baryon has no class methods yet; the properties come with them |
| `CircularAperture([(30, 40), (50, 60)], r=3)` | `CircularAperture(positions, 3.0)` with `positions` an `N` by 2 array, or `CircularAperture((30.0, 40.0), 3.0)` for one | A list of tuples is not taken yet |
| `aperture.area` | The same | None |
| `aperture_photometry(data, aperture, error=error, mask=mask, method="subpixel", subpixels=5)` | The same | None: the same sums and errors, to the bit |
| `table["aperture_sum"]` | `table.aperture_sum` | A struct of arrays, not a `QTable`; no metadata |
| `table["aperture_sum_err"]` | `table.aperture_sum_err` | `None` without `error`, where Photutils leaves the column out |
| A list of apertures, `aperture_photometry(data, [a1, a2])` | One call per aperture | Columns `aperture_sum_0`, ... are not made yet |
| `SkyCircularAperture(positions, r=1.5 * u.arcsec)` with `positions` one `SkyCoord` holding many | `SkyCircularAperture(positions, 1.5 * u.arcsec)` with `positions` a `list[SkyCoord]`, or one `SkyCoord` | Baryon's `SkyCoord` holds one position; `aperture.positions` is always a list |
| `sky.r`, `sky.a`, `sky.w` and the other sizes | The same, as a `Quantity` in arcseconds; `sky.theta` in degrees | Photutils keeps the unit given; convert with `.to(...)` |
| `sky.to_pixel(wcs)`, `aperture.to_sky(wcs)` | The same, with an [`astrobaryon.wcs.WCS`](astrobaryon-wcs.md) | The positions within 1e-11 degrees or 1e-8 pixels, sizes within 1e-8 of themselves and angles within 1e-6 degrees of Photutils' (see Validation) |
| `to_pixel(wcs, as_ellipse=True)`, `to_sky(wcs, as_ellipse=True)` on circles and rings | The same: a union of the circle's and the ellipse's type, read with `match` | `as_ellipse` is a keyword without a default; the angle of a nearly round image can differ, see Validation |
| `aperture_photometry(data, sky_aperture, wcs=w)`, `AperturePhotometry(data, sky_aperture, wcs=w)` | The same | `wcs` is needed with a sky aperture: leaving it out is a compile error, where Photutils raises `ValueError` |
| `aperture_photometry(data, aperture, wcs=w)` with a pixel aperture; `table["sky_center"]`, `phot.sky_center` | `table.sky_center`, `phot.sky_center` | A `list[SkyCoord]`, or `None` without `wcs` or a sky aperture |
| `SkyPolygonAperture(positions, offsets)` | The same, `offsets` an `Array` times an angle unit | Offsets held in arcseconds |
| `sky_polygon.vertices` | `sky_polygon.vertices()`, a list of corners per position | A method, as it can raise; always one list per position |
| `SkyPolygonAperture.from_vertices`, `from_regular_polygon` and the regular-polygon properties | Not yet built | Baryon has no class methods yet, as for `PolygonAperture` |
| `NDData` input, `Quantity` data | Not yet built | None |
| `aperture.to_mask()` for one position | `aperture.to_mask().pop()` | Baryon always gives a list, one mask per position |
| `aperture.bbox` for one position | `aperture.bbox[0]` | A list, as for masks |
| `BoundingBox.from_float(xmin, xmax, ymin, ymax)` | Not yet built | Baryon has no class methods yet |
| `mask.cutout(data, copy=False)` | `mask.cutout(data)` | Always a copy |
| `aperture.plot(ax=ax, color="white", lw=1.5)` | `aperture.plot(ax, color="w", lw=1.5)` | `ax` is needed, as `byplot` has no current axes; only `color`, `lw` and `fill` are taken; nothing is returned, where Photutils returns the patches; color names are `byplot`'s |
| `bbox.plot(ax=ax)` | `bbox.plot(ax)` | As for apertures |
| `AperturePhotometry(data, aperture, error=error, mask=mask)` | The same | None: the same fluxes, errors, areas and flags, to the bit |
| `phot.flux` for an aperture of one position | `phot.flux[0]` | Always an array; Photutils gives a number for a single position |
| `phot.area` | The same | A number of square pixels, not a `Quantity` |
| `phot.to_table()` | The properties | No table type yet |
| `AperturePhotometry(..., segmentation_image=segm, labels=labels, mask_method="mask")` | The same, with `labels` a `list[int]` | `labels` is always a list, even for one position; `.segmentation_image` and `.labels` are not kept on the result |
| `AperturePhotometry(..., n_threads=)`, a list of apertures | Not yet built | Row 4.7.4 |
| `decode_aperture_flags(flags, return_bit_values=True)` | Not yet built | Test the bits with `&` |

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
    positions: Array[f64, 2] = Array.zeros((4, 2))
    centres = [(160.0, 70.0), (25.0, 40.0), (150.0, 25.0), (90.0, 60.0)]
    for k in range(4):
        x, y = centres[k]
        positions[k, 0] = x
        positions[k, 1] = y
    table = aperture_photometry(image, CircularAperture(positions, 20.0), error=error)
    sums = table.aperture_sum.copy()
    errors = table.aperture_sum_err
    if errors is not None:
        for k in range(4):
            print(f"{sums[k]:.3f} +- {errors[k]:.3f}")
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
- `AperturePhotometry` with segmentation masking, in the segmentation tests: 80 calls, sixteen
  of each `mask_method`, on deblended blends of stars with NaN pixels, with circles, rings,
  ellipses and rectangles, every method, some masks and error images, positions on sources, off
  them and partly off the image, and labels of 0 or none. Every flux, error and area has
  Photutils' bits, and every flag is Photutils'.

On Linux every value agrees to the last bit: the port visits the same pixels in the same order
with the same arithmetic as Photutils' Cython driver. Elsewhere the C library's `asin` and `sin`
can round a last bit differently, so the tests allow 1e-14 of the value, or of 1 when it is
smaller. The tests also check Photutils' thirty-three error messages and what `BoundingBox` and
`ApertureMask` print for a mask that runs off the image.

`crates/driver/tests/build/sky_apertures.rs` checks the sky apertures against 40 random
systems that `tests/fixtures/sky_apertures/record.py` recorded with Photutils 3.1.1: `TAN` with
a sheared matrix, `SIN` in FK5, Galactic `TAN`, `ZEA` with unequal pixel sides and a turn, and
`TAN` with a SIP distortion. At three positions in each, `to_sky` of all six pixel shapes and
`to_pixel` of all six sky shapes, from ICRS positions in half the systems and Galactic ones in
the other half, agree within 1e-11 degrees on the sky (seen 4e-14), 1e-8 pixels (seen 6e-10,
from the SIP iteration), 1e-8 of each size (seen 6e-10) and 1e-6 degrees of each angle (seen
3e-7). They are not bit-exact because [`astrobaryon.wcs`](astrobaryon-wcs.md) is written from
the FITS papers rather than from wcslib, and Photutils finds sizes and angles from differences
over a pixel or an arcsecond, about 1e-4 degrees, which magnify the systems' last-bit
differences ten thousand times; angles of near-round shapes magnify them most. The tests also
check Photutils' eleven sky aperture error messages. With `wcs=`, `aperture_photometry`,
`AperturePhotometry` and `ApertureStats` measure an image through sky apertures in 20 of the
systems within 1e-8 of each sum, flux and area (seen 3e-10), with the sky centres and centroids
within 1e-11 degrees. `SkyPolygonAperture` in 20 systems, pentagons and notched squares with
corners in either order, keeps Photutils' offsets and perimeter within 1e-9 arcseconds (seen
2e-10), its corners on the sky within 1e-11 degrees, its pixels within 1e-8 (seen 4e-10) and
its sums within 1e-8; `PolygonAperture.to_sky` agrees as closely. With `as_ellipse=True`, circles
and rings through all 40 systems keep their sizes within 1e-8 of Photutils' (seen 6e-10). The
image of a circle is often round to within a millionth, where its angle means nothing: the
Jacobian's last-bit differences turn it by up to a quarter of a degree. So the test checks how
far the angle moves the ellipse's edge, within 1e-8 of the major axis (seen 3e-10), and the
angle itself, within 1e-6 degrees, only for ellipses more than 1% from round. An angle 180
degrees from Photutils' is the same ellipse.

## Not built yet

- `PolygonAperture.from_vertices`, `from_regular_polygon` and the regular-polygon properties.
- `BoundingBox.from_float`.
- `AperturePhotometry`'s `to_table`, a list of apertures and threads.
- `SkyPolygonAperture.from_vertices`, `from_regular_polygon` and the regular-polygon properties.

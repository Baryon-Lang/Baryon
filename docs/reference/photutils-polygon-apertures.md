# Photutils' polygon apertures

`PolygonAperture` measures the light inside a shape given by its corners: a galaxy outlined by
hand, a detector's masked corner, a hexagon. It is Photutils-Baryon's port of the class of the
same name of Photutils 3.1.1's `photutils.aperture` (roadmap 4.7.4 and 4.7.29). What it shares
with every aperture, positions, masks, drawing and photometry, is on [Photutils' aperture
photometry](photutils-aperture.md).

## Making one

| Form | Gives |
| --- | --- |
| `PolygonAperture(positions, vertex_offsets)` | Polygons whose corners lie `vertex_offsets` from each position: a list of `(dx, dy)`, or an `n` by 2 array of such rows. `positions` is `(x, y)` for one, a list of them or an array |
| `PolygonAperture.from_vertices(vertices)` | One polygon with its corners at the pixels `vertices`, a list of `(x, y)` or an array: the way to use an outline drawn on an image. Its position is the centroid of its area |
| `PolygonAperture.from_regular_polygon(positions, n_vertices, radius, theta=0.0)` | Regular polygons, their corners `radius` pixels from each position, the first straight up, turned `theta` radians counterclockwise |
| `circle.to_polygon(n_vertices=100)`, `ellipse.to_polygon(n_vertices=100)` | The aperture as a polygon with corners on its edge, so a little smaller than it |
| `rectangle.to_polygon()` | The rectangle, exactly, as a polygon |

The polygon may be convex or not, and need not be centred on its position: its bounding box is
the corners' extent. It raises `ValueError` with Photutils' messages for corners that are not
`n` by 2, fewer than 3 corners, a corner that is not finite, no area, a corner repeated next to
itself, sides that cross, or a bad position. Checking for sides that cross compares every pair of
sides, so the time grows as the square of the number of corners. `to_polygon` skips that check.

```python
from math import pi

from photutils.aperture import CircularAperture, PolygonAperture, aperture_photometry
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False) - 5.0
    hexagon = PolygonAperture.from_regular_polygon((150.0, 25.0), 6, 20.0, theta=pi / 6.0)
    corners = [(130.0, 10.0), (168.0, 8.0), (171.0, 41.0), (140.0, 44.0)]
    drawn = PolygonAperture.from_vertices(corners)
    print(f"{hexagon.area:.3f} {hexagon.side_length:.3f} {hexagon.theta:.1f}")
    print(f"{drawn.positions[0, 0]:.3f} {drawn.positions[0, 1]:.3f} {drawn.is_regular}")
    print(f"{aperture_photometry(image, drawn).aperture_sum[0]:.3f}")
    circle = CircularAperture((150.0, 25.0), 20.0)
    print(f"{circle.area:.3f} {circle.to_polygon().area:.3f}")
    print(f"{CircularAperture((0.0, 0.0), 20.0).area_overlap(image)[0]:.3f}")
```

It prints, as Photutils does:

```text
1039.230 20.000 30.0 deg
152.017 25.216 False
8482.296
1256.637 1255.810
334.407
```

The last line is a circle about the image's corner pixel: a quarter of it, and the half pixel past
that pixel's centre on each side, lies on the image. Every pixel aperture has `area_overlap`, on the
[aperture page](photutils-aperture.md#masks-and-bounding-boxes).

## Its measures

| Property | Gives |
| --- | --- |
| `.vertex_offsets` | The corners from the position, counterclockwise: corners given clockwise are stored reversed |
| `.vertices` | The corners in the image, `vertices[i, k]` the `(x, y)` of corner `k` about position `i` |
| `.area` | The exact area, by the shoelace formula |
| `.perimeter` | The length of the sides |
| `.n_vertices` | The number of corners |
| `.is_regular` | Whether the corners are equally far from the position and evenly spaced round it, to 1 part in 10 million |
| `.outer_radius`, `.inner_radius` | From the position to a corner, and to the middle of a side, in pixels |
| `.side_length` | One side, in pixels |
| `.interior_angle`, `.exterior_angle` | The angle inside each corner, and the turn from one side to the next, in degrees with their unit |
| `.theta` | The angle from straight up to the first stored corner, counterclockwise, from 0 up to 360 degrees, with its unit |

The last six are for a regular polygon. Reading one of any other polygon raises `ValueError`, so
the code that reads it catches that or passes it on. `theta` names the first corner stored, and the
same hexagon can start at any of its six, so it is known only to within a turn of one side.

## Corners about a position

This hexagon's corners are worked out by hand, in an array:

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

It prints `1039.230 8482.299`: the hexagon of corner radius 20 holds nearly all of the source,
8482.300 counts in a circle of radius 20. A convex polygon's exact pixel fractions come from
clipping it to each pixel that its sides cross; a pixel wholly inside or outside it is decided by
its sides' inward normals, without clipping. Any other polygon is clipped at every pixel of its
box.

## On the sky

[`SkyPolygonAperture`](photutils-sky-apertures.md#polygons-on-the-sky) is the same shape in angles
about a position on the sky. `to_sky` and `to_pixel` turn one into the other.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `PolygonAperture((30, 40), [(0, 0), (4, 0), (4, 3)])` | `PolygonAperture((30.0, 40.0), [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0)])` | Numbers in pairs are written with their point |
| `PolygonAperture.from_vertices(vertices)` | The same | None |
| `from_regular_polygon(positions, 6, 5, theta=30 * u.deg)` | `from_regular_polygon(positions, 6, 5.0, theta=radians(30.0))` | `theta` in radians, as for the other pixel apertures; the property `theta` has its unit, as in Photutils |
| `polygon.vertices` | The same, always three-dimensional | `vertices[0, :, :]` for one position |
| `aperture.to_polygon(n_vertices=50)` | The same | None |

## Validation

`crates/driver/tests/build/photutils_polygons.rs` runs each way of making a polygon on 12 random
cases that `tests/fixtures/polygons/record.py` recorded from Photutils 3.1.1, polygons of 3 to 14
corners, clockwise in half of them: 144 cases, in pixels and on the sky. The corners, positions and
measures are within 1e-14 of Photutils', and `SkyPolygonAperture.from_vertices` within 1e-9
arcseconds. The overlap with an image is checked for an ellipse by every method, with and without a
mask, and for all seven shapes against their exact area. The tests also check 13 errors. What the
polygon measures is checked with [the other apertures](photutils-aperture.md#validation).

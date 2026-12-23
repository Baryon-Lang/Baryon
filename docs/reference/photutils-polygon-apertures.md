# Photutils' polygon apertures

`PolygonAperture` measures the light inside a shape given by its corners: a galaxy outlined by
hand, a detector's masked corner, a hexagon. It is Photutils-Baryon's port of the class of the
same name of Photutils 3.1.1's `photutils.aperture` (roadmap 4.7.4). What it shares with every
aperture, positions, masks, drawing and photometry, is on [Photutils' aperture
photometry](photutils-aperture.md), with the differences from Photutils and how it was checked.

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

It prints `1039.230 8482.299`: the hexagon of corner radius 20 holds nearly all of the source,
8482.300 counts in a circle of radius 20. A convex polygon's exact pixel fractions come from
clipping it to each pixel that its sides cross; a pixel wholly inside or outside it is decided by
its sides' inward normals, without clipping. Any other polygon is clipped at every pixel of its
box.

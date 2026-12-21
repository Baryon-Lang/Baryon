# Cutouts and image containers: `astrobaryon.nddata`

`astrobaryon.nddata` is AstroPy's `astropy.nddata` with AstroPy's names (roadmap 4.2.15.1), so
far its cutouts: `Cutout2D` cuts a rectangle out of an image about a position given in pixels or
on the sky, with a size in pixels or angles, and says where the rectangle lies on the image. With
a world coordinate system it carries a copy moved to match, so the cutout's pixels map to the
same places on the sky as the image's.

```python
from astrobaryon.coordinates import SkyCoord
from astrobaryon.nddata import Cutout2D
from astrobaryon.units import arcsec, deg
from astrobaryon.wcs import WCS, NoConvergence


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((8, 10))
    for i in range(8):
        for j in range(10):
            image[i, j] = float(10 * i + j)
    cutout = Cutout2D(image, (2.0, 6.0), (3, 4))
    print(cutout.data)
    print(cutout.bbox_original, cutout.origin_original)
    print(cutout.to_original_position((1.0, 1.0)), cutout.to_cutout_position((3.0, 7.0)))
    edge = Cutout2D(image, (9.2, 0.3), 3, mode="partial", fill_value=-1.0)
    print(edge.data)
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([5.5, 4.5])
    w.wcs.crval = Array([150.0, 2.0])
    w.wcs.cdelt = Array([-0.5 / 3600.0, 0.5 / 3600.0])
    try:
        sky = Cutout2D(image, SkyCoord(150.0 * deg, 2.0 * deg), 2.0 * arcsec, wcs=w)
        x, y = sky.input_position_cutout
        print(sky.shape, f"({x:.6f}, {y:.6f})")
        moved = sky.wcs
        if moved is not None:
            print(moved.wcs.crpix)
    except NoConvergence:
        print("no convergence")
```

It prints, as AstroPy does:

```text
[[50. 51. 52. 53.]
 [60. 61. 62. 63.]
 [70. 71. 72. 73.]]
((5, 7), (0, 3)) (0, 5)
(1.0, 6.0) (3.0, 2.0)
[[-1. -1. -1.]
 [ 8.  9. -1.]
 [18. 19. -1.]]
(4, 4) (1.500000, 1.500000)
[2.5 2.5]
```

Pixel `(x, y)` is column `x` and row `y`, so the first cutout, 3 rows by 4 columns about
`(2, 6)`, holds rows 5 to 7 and columns 0 to 3. The second leaves the image at its top right;
in `"partial"` mode it keeps its 3 by 3 shape, with `fill_value` outside. The third is 2
arcseconds on a side, 4 pixels at half an arcsecond each, about the reference point of the sky,
and its system's reference pixel moves from `(5.5, 4.5)` to `(2.5, 2.5)` with it.

## Cutout2D

`Cutout2D(data, position, size, wcs=None, mode="trim", fill_value=nan, copy=False)`:

- `position` is `(x, y)` in pixels, or a `SkyCoord`, placed through `wcs` with its distortion.
- `size` is `(rows, columns)` or one number for a square: whole pixels, numbers of pixels,
  which are rounded half to even, or angles, such as `2.0 * arcsec`, which become pixels through
  `wcs`'s pixel scales. A pair of angles is a pair of `Quantity[deg]`s: annotate them, as
  `side: Quantity[deg] = 3.0 * arcsec`, since a pair is not converted for you.
- `mode` is `"trim"`, which cuts a cutout that leaves the image to the image, `"partial"`, which
  keeps its shape and puts `fill_value` outside the image, or `"strict"`, which raises unless it
  lies wholly inside.

A cutout's first pixel on an axis is `ceil(p - n / 2)` for a side of `n` pixels about `p`, so
an odd side is centred on the pixel nearest the position and an even side starts half a pixel
before it, as AstroPy rounds it. AstroPy divides the rows' angle by the first axis's pixel scale
and the columns' by the second's, the reverse of the image's axes; the same is done here, so the
two agree when a system's pixels are not square.

| Attribute | Holds |
| --- | --- |
| `data`, `shape` | The cutout and its shape, `(rows, columns)` |
| `wcs` | A copy of the system with `crpix`, and the distortion's, moved by the cutout's origin, and `pixel_shape` the cutout's; None without one |
| `shape_input` | The shape asked for, in pixels |
| `input_position_original`, `input_position_cutout` | The position, `(x, y)`, on the image and in the cutout |
| `position_original`, `position_cutout` | The same, rounded half up to whole pixels |
| `origin_original`, `origin_cutout` | The first overlapping pixel, `(x, y)`, on the image and in the cutout |
| `center_original`, `center_cutout` | The centre of the overlapping pixels, `(x, y)` |
| `bbox_original`, `bbox_cutout` | The overlapping pixels as `((ymin, ymax), (xmin, xmax))`, both ends included |
| `xmin_original`, `xmax_original`, `ymin_original`, `ymax_original` and the same `_cutout` | The bounding boxes' ends one at a time |
| `slices_original`, `slices_cutout` | The overlapping rows and columns, as an `ObjectSlice` |

`cutout.to_original_position((x, y))` maps a cutout position to the image, and
`to_cutout_position` back. `overlap_slices(large_shape, small_shape, position, mode="partial")`
and `extract_array(array, shape, position, mode="partial", fill_value=nan)` are the steps
under `Cutout2D`, with `position` as `(y, x)`, as AstroPy has them.

Errors are AstroPy's `ValueError` messages: no `wcs` for a sky position or an angle, an unknown
mode, a position that is not finite, `Arrays do not overlap.` and, in `"strict"` mode, `Arrays
overlap only partially.`; a sky position the distortion cannot place raises `NoConvergence`.

### Cost

A cutout copies its pixels, `O(rows * columns)`, and nothing more; with a `wcs`, one copy of
the system's keywords.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.nddata import Cutout2D` | `from astrobaryon.nddata import Cutout2D` | None |
| `Cutout2D(data, ...)` with `copy=False` | The same | The cutout is always a copy: writing to it does not change the image |
| `size=(3, 4.5)`, a list or an array | `(3, 4)`, `(3.0, 4.5)` or `3.5` | Whole numbers or floats, not mixed; a pair of angles as `Quantity[deg]`s |
| `size=[2, 3] * u.arcsec`, a pixel quantity | Two angles, or numbers of pixels | One quantity of two angles and `u.pixel` are not built |
| `slices_original` | An `ObjectSlice` | A struct of the row and column starts and stops, not a tuple of slices |
| `NoOverlapError`, `PartialOverlapError` | `ValueError` | The same messages |
| `limit_rounding_method=` | Not built | Always `ceil`, AstroPy's default |
| `data` an `NDData` or a lazily read FITS section | Not built | An array of floats; give its `wcs` |
| `plot_on_original` | Not built | Draw a rectangle from `bbox_original` with byplot |
| `extract_array(..., return_position=True)` | Not built | `Cutout2D.input_position_cutout` gives the position |

## Validation

`crates/driver/tests/build/astrobaryon_nddata.rs` checks `Cutout2D` against 240 random cutouts that
`tests/fixtures/nddata/cutouts.py` recorded with AstroPy 8.0.3: images of 3 to 13 pixels a side,
positions on, near and off them and on half-pixel ties, sizes of every kind with ties for the
rounding half to even, the three modes and three fill values, and TAN systems with and without SIP
distortions for half of them. Everything has AstroPy's bits, the errors' messages included; a sky
position's pixel, which AstroBaryon's world coordinate system finds within rounding errors of
wcslib's, is within 1e-8 pixels, the bound the chief designer approved (2026-12-20). The errors and
the page's example are checked too.

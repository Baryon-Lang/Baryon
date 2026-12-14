# Photutils' peak and star finding

`photutils.detection` finds the peaks and stars of an image. It is Photutils-Baryon's port of
Photutils 3.1.1's module of the same name (roadmap 4.7.8). Every name and argument is
Photutils', and every peak it finds is Photutils' pixel with Photutils' value, on every
platform. `find_peaks` is built; the star finders `DAOStarFinder`, `IRAFStarFinder` and
`StarFinder` are next (see [Not built yet](#not-built-yet)).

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

`find_peaks(data, threshold, *, box_size=3, footprint=None, mask=None, border_width=None,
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
- **`mask`**, True where a pixel is left out, and NaN pixels are first set to the smallest
  other pixel, so they neither are peaks nor hide a peak beside them.
- **`border_width`** leaves out that many rows and columns at each edge.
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
| `peak_value` | The peak pixel's value, `f64`; a masked or NaN pixel is never a peak |

It returns `None` for an image whose pixels are all equal. It raises `ValueError` for an empty
image, a mask or threshold image not of `data`'s shape, a negative `border_width` or
`min_separation`, or `n_peaks` below 1, each with Photutils' message, and
[`maximum_filter`'s](ndimage.md) errors for a box size below 1 or an all-False footprint.

### Cost

One maximum filter of the image: about three comparisons per pixel along each axis for a box
of any size, and one per footprint pixel per pixel for a footprint. A `min_separation` of 4 or
more takes two box filters and checks the circle only at the few pixels they leave unsettled,
as Photutils does; below 4 it filters with the circle itself. Thinning compares each peak only
with the peaks of its own value, since no two peaks of different values can be that close.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.detection import find_peaks` | The same | None |
| `find_peaks(data, 5.0, box_size=11)` | The same | None: the same peaks, to the bit |
| `find_peaks(data, threshold_image, footprint=..., mask=..., min_separation=4.0)` | The same | None |
| A `QTable` | A `DataFrame[Peak]` | The same columns; read them as `peaks.x_peak` |
| `n_peaks=np.inf` | `n_peaks=None`, the default | All peaks |
| `border_width=(ny, nx)` | Not taken | One number for both axes |
| Equal peak values cut by `n_peaks` | Largest first, equal values in reverse row order | Photutils orders equal values as NumPy's default sort leaves them, which can differ; the values, and which pixels have them, are the same |
| `centroid_func=centroid_com`, `error=` | Not yet built | Comes with the centroids of row 4.7.7 |
| `wcs=`, the `skycoord_peak` column | Not yet built | Comes with sky positions (row 4.7.6) |
| `Quantity` data and threshold | Not taken | Plain numbers, in `data`'s units |
| `NoDetectionsWarning` | None | Baryon has no warnings yet; `None` is returned as in Photutils |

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

## Not built yet

- `DAOStarFinder`, `IRAFStarFinder` and `StarFinder`, and their bases `StarFinderBase` and
  `StarFinderCatalogBase`.
- `find_peaks`' `centroid_func`, `error` and `wcs`.

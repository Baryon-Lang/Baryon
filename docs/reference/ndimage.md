# Image filters and measurements: `ndimage`

`ndimage` is SciPy's image processing for images of numbers: smoothing with a Gaussian or a
box, the largest or smallest value around each pixel, correlation with any weights, growing a
mask, finding and measuring the connected patches of a mask, resampling an image with splines
(roadmap 3.22.1), medians and percentiles, edges, erosion and the operations built on it, shifts,
rotations, centres of mass and distances (roadmap 3.22.4). It keeps the names of `scipy.ndimage`.
Every value is SciPy 1.18.1's, to the last bit, except where
[For SciPy users](#for-scipy-users) says otherwise.

```python
from ndimage import gaussian_filter, label, maximum_filter, sum_labels, zoom


def main() -> Raises[None, ValueError | IndexError | RuntimeError]:
    image = Array.zeros((5, 5))
    image[1, 1] = 4.0
    image[3, 3] = 2.0
    image[3, 4] = 1.0
    smooth = gaussian_filter(image, 1.0)
    print(smooth[1, :])
    peaks = maximum_filter(image, 3)
    print(peaks[2, :])
    labels, count = label(image > 0.0)
    print(count)
    print(sum_labels(image, labels, [1, 2]))
    print(zoom(Array([[0.0, 1.0], [2.0, 3.0]]), 1.5, order=1))
```

It prints:

```text
[0.47803624 0.65692322 0.41993458 0.14665149 0.07392918]
[4. 4. 4. 2. 2.]
2
[4. 3.]
[[0.  0.5 1. ]
 [1.  1.5 2. ]
 [2.  2.5 3. ]]
```

Every line is what SciPy 1.18.1 prints. The worked example
[`find_stars.byn`](../examples/find_stars.byn) finds the stars in an image with
`gaussian_filter`, `maximum_filter`, `label` and `sum_labels`, then pairs them with a
[k-d tree](spatial.md).

Cleaning a mask and measuring it: `binary_opening` drops the lone pixel, `binary_fill_holes`
closes the hole, `distance_transform_edt` says how deep each pixel lies inside the patch, and
`center_of_mass` where the patch is.

```python
from ndimage import binary_fill_holes, binary_opening, center_of_mass, distance_transform_edt
from ndimage import median_filter


def main() -> Raises[None, ValueError | IndexError | RuntimeError]:
    mask = Array.zeros((6, 7)) != 0.0
    mask[1:6, 1:6] = True
    mask[3, 3] = False
    mask[0, 6] = True
    solid = binary_opening(binary_fill_holes(mask))
    depth = distance_transform_edt(solid)
    print(depth[3, :])
    print(center_of_mass(depth))
    print(median_filter(Array([1.0, 1.0, 9.0, 1.0, 2.0, 2.0]), 3))
```

It prints:

```text
[0.         1.         2.         2.82842712 2.         1.
 0.        ]
(3.0752344030897443, 2.9999999999999996)
[1. 1. 1. 2. 2. 2.]
```

Measuring each patch: `white_tophat` keeps what is smaller than the box, here two spots without the
slope under them, and `mean`, `standard_deviation` and `maximum_position` measure each one.

```python
from ndimage import label, maximum_position, mean, standard_deviation, white_tophat


def main() -> Raises[None, ValueError | RuntimeError]:
    image = Array([[i * 2.0 for j in range(7)] for i in range(5)])
    image[1, 1] += 30.0
    image[1, 2] += 20.0
    image[3, 5] += 40.0
    spots = white_tophat(image, size=3)
    labels, count = label(spots > 10.0)
    index = Array.arange(1, count + 1)
    print(mean(image, labels, index))
    print(standard_deviation(image, labels, index))
    for row, column in maximum_position(image, labels, index):
        print(f"brightest at row {row}, column {column}")
```

```text
[27. 46.]
[5. 0.]
brightest at row 1, column 1
brightest at row 3, column 5
```

## What it holds

Images are `Array[f64, 2]`, masks `Array[bool, 2]`. The functions whose names end in `1d` also
take a line, `Array[f64, 1]`, and filter an image along one `axis`, the last by default.

SciPy's `output`, an array to write into, is left out, so the arguments that follow it are by name
only: `gaussian_filter(image, 2.0, mode="nearest")`. A `footprint`, and a grey filter's `structure`,
is by name as well
([decision 0123](../decisions/0123-arguments-after-a-left-out-one.md)).

| Name | What it does |
| --- | --- |
| `correlate(input, weights, *, mode="reflect", cval=0.0, origin=0)`, `convolve(...)` | Each pixel replaced by the sum of its neighbours times `weights`, an image of weights centred on it; `convolve` flips the weights first |
| `correlate1d(input, weights, axis=-1, ...)`, `convolve1d(...)` | The same along one axis, with a line of weights |
| `gaussian_filter(input, sigma, order=0, *, mode="reflect", cval=0.0, truncate=4.0, radius=None)` | Smoothing by a Gaussian of standard deviation `sigma` pixels, or `(rows, columns)`, cut at `truncate` standard deviations or at `radius` pixels; an `order` above 0, or `(rows, columns)`, gives the derivative of that order of the smoothed image |
| `gaussian_filter1d(input, sigma, axis=-1, ...)` | The same along one axis |
| `uniform_filter(input, size=3, ...)`, `uniform_filter1d(input, size, axis=-1, ...)` | The mean over a `size` by `size` box, or along `size` pixels of one axis |
| `maximum_filter(input, size, ...)`, `minimum_filter(...)` | The largest or smallest value in a `size` by `size` box, or under a `footprint`, a mask of the neighbours that count |
| `maximum_filter1d(input, size, axis=-1, ...)`, `minimum_filter1d(...)` | The same along one axis |
| `median_filter(input, size, *, mode="reflect", cval=0.0, origin=0)` | The median of the `size` by `size` box, of `size` values along a line, or under a `footprint` of an image: single bad pixels go and edges stay sharp |
| `percentile_filter(input, percentile, size, ...)`, `rank_filter(input, rank, size, ...)` | The same with a percentile from 0 to 100, or the value of `rank`, 0 the lowest; negative ones count from the highest |
| `sobel(input, axis=-1, *, mode="reflect", cval=0.0)`, `prewitt(...)` | How fast the image rises along `axis`, times 8 or times 6, averaged over three lines |
| `laplace(input, *, mode="reflect", cval=0.0)` | The second differences along both axes, added |
| `gaussian_laplace(input, sigma, *, mode="reflect", cval=0.0, truncate=4.0, radius=None)`, `gaussian_gradient_magnitude(...)` | The Laplacian, or the steepness, of the image smoothed by a Gaussian first |
| `generic_filter(input, function, size, ...)` | `function`, a function of a line of the neighbours' values in the box or under `footprint`, called for each pixel |
| `binary_dilation(input, structure, iterations=1, mask=None, *, border_value=0, origin=0)` | A mask grown by `structure`, the four edge neighbours by default, `iterations` times or, below 1, until it stops growing; `mask` says which pixels may change. Here and in the three below, `structure` is a mask, or whole numbers whose nonzero ones count |
| `binary_erosion(input, structure, iterations=1, mask=None, *, border_value=0, origin=0)` | A mask shrunk by `structure`: a pixel stays True where every neighbour the structure names is True |
| `binary_opening(input, structure, iterations=1, *, origin=0, mask=None, border_value=0)`, `binary_closing(...)` | Erosion then dilation, which drops small patches, or dilation then erosion, which closes small gaps |
| `binary_fill_holes(input, structure, *, origin=0)` | A mask with the False patches that do not reach the image's edge turned True |
| `grey_dilation(input, size, ...)` | The largest value in the box or under `footprint`; with `structure`, the largest of each value plus the structure's weight there |
| `grey_erosion(input, size, ...)` | The smallest value in the box or under `footprint`; with `structure`, the smallest of each value less the weight |
| `grey_opening(input, size, ...)`, `grey_closing(...)` | Erosion then dilation, which removes small bright spots, or dilation then erosion, which removes small dark ones |
| `white_tophat(input, size, ...)`, `black_tophat(...)` | The image less its opening, which keeps the bright spots smaller than the box, footprint or `structure`, or its closing less the image, which keeps the dark ones |
| `morphological_gradient(input, size, ...)`, `morphological_laplace(...)` | The grey dilation less the erosion, large along edges; or the two added, less twice the image |
| `distance_transform_edt(input, sampling=(1.0, 1.0))` | How far each True pixel of a mask is from the nearest False one; `sampling` is the spacing of the rows and columns |
| `generate_binary_structure(2, connectivity)` | The 3 by 3 neighbours: the four edge neighbours for `connectivity` 1, all eight for 2 |
| `label(input, structure=None)` | The connected patches of the nonzero pixels, each numbered from 1 in an `Array[int, 2]` (SciPy's holds 32-bit numbers), and how many there are |
| `find_objects(labels, max_label=0)` | Where each label lies, as an `ObjectSlice` with `row_start`, `row_stop`, `column_start` and `column_stop`, or None for a label that is missing |
| `sum_labels(input, labels, index)` | The sum of `input` over the pixels of each label in `index`, one label or a list; without `index`, over every labelled pixel |
| `mean(input, labels, index)`, `variance(...)`, `standard_deviation(...)`, `median(...)` | The mean, spread or median of the pixels of the whole image, of every labelled pixel, of one label, or an array of them for a list or an array of labels |
| `minimum(input, labels, index)`, `maximum(...)` | The lowest or the highest of the same pixels |
| `minimum_position(input, labels, index)`, `maximum_position(...)` | The `(row, column)` where it is, the first in row-by-row order of several |
| `extrema(input, labels, index)` | All four: the lowest, the highest and their positions |
| `center_of_mass(input, labels, index)` | The `(row, column)` where the pixels balance, as weights: of the whole image, of the labelled pixels, of one label, or a list of them for a list of labels |
| `spline_filter(input, order=3, *, mode="mirror")`, `spline_filter1d(input, order=3, axis=-1, ...)` | The spline coefficients of an image, of order 2 to 5, for interpolation |
| `map_coordinates(input, coordinates, *, order=3, mode="constant", cval=0.0, prefilter=True)` | The image interpolated at the points `coordinates[0]` (rows) and `coordinates[1]` (columns), given as two lines or two images |
| `zoom(input, zoom, *, order=3, mode="constant", cval=0.0, prefilter=True, grid_mode=False)` | The image resampled `zoom` times larger, or `(rows, columns)` times |
| `affine_transform(input, matrix, offset=0.0, output_shape=None, *, order=3, ...)` | The image sampled at `matrix @ pixel + offset` for each output pixel; `matrix` is a diagonal line, a 2 by 2 matrix, or a 2 by 3 or 3 by 3 one with the offset in it |
| `shift(input, shift, *, order=3, mode="constant", cval=0.0, prefilter=True)` | The image moved down and right by `(rows, columns)` pixels, or by one number on both axes, fractions included |
| `rotate(input, angle, axes=(1, 0), reshape=True, *, order=3, ...)` | The image turned counterclockwise by `angle` degrees, enlarged to hold every corner unless `reshape=False` |

A long line is filtered a stretch of 4,096 values at a time, and it and an image's lines are
shared among the cores: `convolve1d` of a million values with 101 weights takes 20 ms on one core of
a 2.3 GHz Xeon and 11 ms on four, where SciPy takes 42 ms on its one.

`origin` moves a filter's centre: positive values move it towards the start of each axis. The
interpolation's `order` is 0 (the nearest pixel) to 5; above 1 the image goes through
`spline_filter` first unless `prefilter=False` says it already has.

### Boundaries

`mode` says what lies past each edge, for an image `a b c d`:

| `mode` | Past the edge | Example |
| --- | --- | --- |
| `"reflect"` (`"grid-mirror"`) | The image reflected about its edge | `d c b a \| a b c d \| d c b a` |
| `"mirror"` | Reflected about the edge pixel's centre | `d c b \| a b c d \| c b a` |
| `"nearest"` | The edge pixel repeated | `a a a a \| a b c d \| d d d d` |
| `"wrap"` | The image repeated | `a b c d \| a b c d \| a b c d` |
| `"constant"` | `cval` | `k k k k \| a b c d \| k k k k` |

The interpolation also takes `"grid-wrap"`, which repeats the image with a period of its whole
length, and `"grid-constant"`, which reads `cval` past the edge inside the spline's reach; its
`"constant"` reads `cval` for points past the edge and interpolates with mirrored values
inside, as SciPy does. A filter treats `"grid-wrap"` and `"grid-constant"` as `"wrap"` and
`"constant"`. An unknown mode raises `RuntimeError` with SciPy's message.

### Errors

Each function raises the error SciPy raises, of the same type and with SciPy's message:
`RuntimeError` for an unknown mode, empty weights, a filter size below 1, a spline order that
is not provided, coordinates of the wrong shape, an empty dilation structure or a dilation mask
of another size; `ValueError` for an `origin` past the filter's edge, an axis the input does not
have, a negative `radius`, size or Gaussian `order`, a `radius` past any array, a footprint with no
True value, or
an `affine_transform` matrix of the wrong shape, and `gaussian_filter1d` with a `sigma` of 0, where
SciPy raises `ZeroDivisionError` with the same message; `IndexError` for a dilation structure with
no centre. With a `radius` given, a Gaussian of infinite `sigma` weighs every pixel alike, its
limit, and one of NaN `sigma` gives NaN, where SciPy raises `OverflowError` or `ValueError` from
the radius it does not use. `rank_filter` and `percentile_filter` raise `RuntimeError` for a rank or
percentile outside the window's, `rotate` raises `ValueError` for other `axes` than the image's two.

## Cost

Each filter reads every pixel once per weight or neighbour: a 2000 by 2000 image correlated with 9
by 9 weights is about 324 million multiply-adds. Weights that are symmetric or antisymmetric take
half the multiplies, as in SciPy. `gaussian_filter`, `uniform_filter`, `maximum_filter` and
`minimum_filter` with a size run one axis at a time: a Gaussian of `sigma` 2 is 17 weights per axis,
34 per pixel rather than 289. `uniform_filter1d` keeps a running sum, so its cost does not grow with
`size`. The maximum and minimum filters of an image compare whole rows at once: a window along a row
takes one or two more comparisons per pixel each time `size` doubles, and one down the columns one
for each value up to 32 and then no more than along a row. A small image, a single line and an image
with a NaN keep a ring of candidates, whose cost does not grow with `size` either. `correlate`,
`convolve`, their `1d` forms and the Gaussian and edge filters built on them, the rank filters, the
maximum and minimum filters of a box, `spline_filter`, `zoom`, `shift`, `rotate`, `affine_transform`,
`map_coordinates`, the dilation or erosion of a mask, and `distance_transform_edt` share the rows of all but a small image among every
core. A rank filter of 16 points or fewer sorts each pixel's window, those of 32 pixels side by side
in the same steps. One of more points sorts the values once, in blocks, and then only takes in and
lets go what enters and leaves the window as it moves (Suomela,
[arXiv:1406.1717](https://arxiv.org/abs/1406.1717)). A 3 by 3 median of a 2048 by 2048 image takes
0.06 s on one core and a 15 by 15 one 0.38, where SciPy takes 0.49 and 9.6; four cores take 0.03 and
0.15. One of a line keeps a window below 64 values sorted as it moves. A dilation or erosion of a
mask takes one comparison per pixel for each run of True points in the rows of the structure,
however long the run: a disk of radius 15 is 31 comparisons, not 709, and grows a 2048 by 2048 mask
in 28 ms on one core. Repeating one whose structure holds its centre looks only at the pixels that
changed in the round before, once they are few, and `distance_transform_edt` takes a few steps per
pixel however far the distances are. A
`generic_filter` calls its function once per pixel with a fresh line of the neighbours.
Interpolation of order `n` reads `(n + 1)²` coefficients per output pixel, after a `spline_filter`
of two passes over the image per axis. `rotate` of a 512 by 512 image by 30°, which gives 700 by 700
pixels, takes 16 ms on one core of a 2.3 GHz Xeon and 8 ms on four, where SciPy takes 29 ms on its
one. Each function returns a new image; the filters hold one
padded line of the input while they work, and the interpolation a padded copy of the coefficients.

The measures of patches read the image once or twice for a list of labels, however many there are;
`median` also sorts each patch. Calling one with a single label in a loop reads the whole image each
time, so give the labels together.

## For SciPy users

| SciPy | Baryon | Differences |
| --- | --- | --- |
| `from scipy.ndimage import gaussian_filter, label` | `from ndimage import gaussian_filter, label` | A top-level module, as the standard library names SciPy's subpackages ([decision 0054](../decisions/0054-scipy-module-names.md)) |
| `gaussian_filter(image, 2.0, mode="nearest")` | The same | None, to the last bit |
| A 3-dimensional or any-dimensional array | Coming | Lines for the `1d` functions and images for the rest; volumes come with roadmap 3.22 |
| `gaussian_filter(image, 2.0, order=2)`, `gaussian_laplace`, `rotate` | The same | SciPy works out the weights of order 2 and more, and a rotation's offsets, through BLAS, whose last digit depends on the processor: values of the filters agree within 1e-14 of the largest pixel. A rotation's difference grows with the image, because the last digit of a coordinate does: at worst about 2e-14 of the largest pixel at 50 pixels a side, 4e-14 at 100 and 2e-13 at 300 and 900, measured on random images. A `rotate` of order 0 whose point falls midway between two pixels may take the other one |
| `median_filter` and the other rank filters of data with NaN | NaN counts as the largest value | SciPy's answer depends on where in the window the NaN stands |
| `median_filter(line, size)` with a window longer than the line | The line extended by `mode`, as in an image | SciPy 1.18.1 reads memory it never set |
| `sobel`, `rank_filter` and the other functions of roadmap 3.22.4 | Images | The rank filters and `gaussian_filter1d` also take a line |
| `binary_dilation(mask, structure, iterations=3)` | The dilation done three times over | SciPy's shortcut for repeats now and then sets a pixel that three single dilations do not, for a structure with an even side; `brute_force=True` gives Baryon's answer |
| `distance_transform_edt(..., return_indices=True)` | Coming | The distances only. A `sampling` that is not a finite number above 0 raises `ValueError` |
| `rotate(image, nan)` | `ValueError: angle must be finite` | SciPy raises `ValueError` about negative dimensions, or gives an empty image for an infinite angle |
| `origin=(1, -1)`, `mode=("wrap", "nearest")`, `axes=`, `output=` | Coming | One `origin` and one `mode` for both axes; the result is always a new `f64` image |
| `find_objects(labels)` giving a list of slice pairs | A list of `ObjectSlice` | `image[o.row_start:o.row_stop, o.column_start:o.column_stop]` is SciPy's `image[slices]` |
| `zoom(image, 0.5, grid_mode=False)` warning about `grid_mode` | No warning | The values are SciPy's |
| `map_coordinates` with NaN coordinates | `cval` in every mode | SciPy gives `cval` too, except under `"nearest"` and `"grid-constant"`, where it gives NaN, or an edge pixel at order 0 |
| `map_coordinates` or `affine_transform` of an image with no pixels | `cval` at every point, in every mode | SciPy gives `cval` under `"constant"` and `"grid-constant"`, raises `ValueError` for a prefiltered `"nearest"`, and reads memory outside the array for the rest |
| `label(image, output=array)`, `sum_labels(..., index=np.array)` | `label(image)`, `sum_labels(..., index=[1, 2])` | A list of labels |
| `maximum_position(image, labels, [1, 2])` with several equal highest pixels in a patch | The first of them, as for one label | SciPy sorts the pixels, and the one it gives depends on the sort |
| `median(image, labels, [9])` of a label that no pixel has | NaN | SciPy gives a pixel of another label |
| `maximum(image, labels, 9)` or `maximum_position` of one label that no pixel has | `ValueError: no pixel has the label` | SciPy's error speaks of a zero-size array. In a list such a label gives 0, or `(0, 0)`, in both |
| `minimum_position` of an image with a NaN | The NaN's place | SciPy raises `IndexError` |
| `binary_hit_or_miss`, `geometric_transform`, `watershed_ift`, `histogram`, `labeled_comprehension` and the rest | Coming | Roadmap 3.22 |

### Side by side with SciPy

[`find_stars.byn`](../examples/find_stars.byn) in SciPy, which prints the same eight lines,
digit for digit:

```python
from math import exp

import numpy as np
from scipy.ndimage import gaussian_filter, label, maximum_filter, sum_labels
from scipy.spatial import KDTree

image = np.zeros((60, 80))
stars = [(12.0, 15.0, 800.0), (40.0, 22.0, 300.0), (65.0, 48.0, 1200.0), (30.0, 50.0, 150.0),
         (70.0, 8.0, 500.0), (73.0, 42.0, 400.0)]
for i in range(60):
    for j in range(80):
        image[i, j] = 100.0 + 0.5 * float((37 * i + 61 * j) % 23 - 11)
        for x, y, flux in stars:
            r2 = (float(j) - x) ** 2 + (float(i) - y) ** 2
            image[i, j] += flux * exp(-r2 / (2.0 * 1.5 * 1.5))
smooth = gaussian_filter(image - 100.0, 1.5)
found = (smooth == maximum_filter(smooth, 5)) & (smooth > 20.0)
rows, columns = np.nonzero(found)
print(f"peaks: {len(rows)}")
patches, patch_count = label(smooth > 20.0)
indices = patches[rows, columns]
fluxes = sum_labels(image - 100.0, patches, indices)
positions = np.column_stack([columns, rows]).astype(float)
distances, neighbours = KDTree(positions).query(positions, k=2)
for n in range(len(rows)):
    print(f"star {n + 1} at ({columns[n]}, {rows[n]}) in patch {indices[n]}: "
          f"flux {fluxes[n]:.1f}, nearest {neighbours[n, 1] + 1} at {distances[n, 1]:.1f} pixels")
print(f"patches: {patch_count}")
```

Baryon has no `np.nonzero` of an image yet, so the Baryon program collects the peaks' rows and
columns in a loop.

## Validation

[`record.py`](../../crates/driver/tests/fixtures/ndimage/record.py) runs SciPy 1.18.1 with
NumPy 2.5.5 and writes 560 cases of random lines and images, some with NaN and infinite
values, through every function, every mode and random origins, sizes, weights, footprints and
structures: 240 of the filters (15 of each kind), 120 of dilation, labelling, `find_objects`
and `sum_labels`, and 200 of `spline_filter`, `map_coordinates`, `zoom` and `affine_transform`
of every order. `crates/driver/tests/build/ndimage.rs` runs the same calls and compares every
value bit for bit, then checks 21 of SciPy's error messages word for word.
[`record_everyday.py`](../../crates/driver/tests/fixtures/ndimage/record_everyday.py) adds 400 cases,
20 of each function of roadmap 3.22.4. SciPy repeats their dilations with `brute_force=True`, and
filters their lines as images of one row, for the reasons in the table above.
[`patch_measures.byn`](../../crates/driver/tests/fixtures/scipy/patch_measures.byn) runs in both
languages and compares 4,027 lines of the measures of patches and the top hats, to the last bit.

The filters and the interpolation are SciPy's C code step for step, in its order, so the sums round
as SciPy's do on every processor. The Gaussian weights and the spline poles go through `exp`, `pow`
and `sqrt`: the recorder runs NumPy and SciPy on Baryon's [correctly rounded
functions](array-functions.md#correct-rounding), and every value matches to the last bit.

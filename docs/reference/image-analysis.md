# Finding and measuring things in pictures

The `images.analysis` module holds scikit-image's functions for thresholds, edges, shapes, labels,
measurements and brightness, under scikit-image's names
([decision 0109](../decisions/0109-scikit-image-functions-in-one-module.md)). It is a **preview**: a
later release may change its names and forms. [Coming from
scikit-image](../guide/coming-from-scikit-image.md) shows it at work on the jobs of scikit-image's
own tutorials.

```python
from images import Image
from images.analysis import disk, label, opening, regionprops, threshold_otsu


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    slide = Image.new("L", (100, 70), "#202020")
    slide.ellipse((10, 10, 40, 40), fill="#c0c0c0")
    slide.ellipse((55, 25, 85, 45), fill="#a0a0a0")
    slide.line([(0, 60), (99, 60)], fill="#ffffff")
    image = slide.to_array(u8)[:, :, 0].copy()

    mask = opening(image > u8(threshold_otsu(image)), disk(2))
    for cell in regionprops(label(mask), image):
        print(f"{cell.label}: {cell.area:.0f} pixels, eccentricity {cell.eccentricity:.3f}, "
              f"brightness {cell.intensity_mean:.0f}")
```

It prints:

```text
1: 749 pixels, eccentricity 0.000, brightness 192
2: 507 pixels, eccentricity 0.737, brightness 160
```

**Pictures are arrays with two axes**, rows then columns. An `Array[u8, 2]` runs from 0 to 255 and
an `Array[f64, 2]` from 0 to 1; `Image.to_array(u8)` gives a third axis for the channels, so a grey
picture is `image.to_array(u8)[:, :, 0].copy()`. A mask is an `Array[bool, 2]`, a labelled picture
an `Array[int, 2]` with 0 for the ground. Each function takes the kinds its table names, and a kind it
does not take is an error before the program runs.

Errors are scikit-image's: `ValueError` for a setting or a picture that makes no sense, and
`RuntimeError` from the filters of `ndimage` behind some of them.

## Brightness

| Function | Gives |
| --- | --- |
| `histogram(image, nbins=256)` | How many pixels each bin has, and the bins' middles. Bytes have one bin for each level from the darkest to the brightest |
| `cumulative_distribution(image, nbins=256)` | The share of pixels as dark as each bin or darker, and the middles |
| `equalize_hist(image, nbins=256)` | Floats spread evenly over 0 to 1 |
| `rescale_intensity(image, in_range, out_range)` | The levels `in_range` stretched to `out_range`. Without the first, from the darkest pixel to the brightest; without the second, to the whole range of the kind |
| `adjust_gamma(image, gamma=1, gain=1)` | `gain * image ** gamma` |
| `adjust_log(image, gain=1, inv=False)` | `gain * log2(1 + image)`, or its opposite |
| `adjust_sigmoid(image, cutoff=0.5, gain=10, inv=False)` | More contrast about `cutoff` |
| `rgb2gray(image)` | The brightness of a colour picture, an array with three axes, from 0 to 1 |
| `img_as_float(image)`, `img_as_ubyte(image)` | Bytes as floats from 0 to 1, and back |
| `invert(image)` | The negative. Floats also take `signed_float=False`, True for numbers from -1 to 1 |
| `equalize_adapthist(image, kernel_size=None, clip_limit=0.01, nbins=256)` | The contrast raised in each part of the picture by itself (CLAHE), as floats from 0 to 1. `kernel_size` is the rows and columns of a part, by default an eighth of the picture; a smaller `clip_limit` holds noise back |
| `match_histograms(image, reference)` | The picture with the brightness of another: floats for a grey picture, bytes for a colour one, each channel by itself |
| `gray2rgb(image)` | A grey picture as a colour one |
| `rgb2hsv(image)`, `hsv2rgb(image)` | Red, green and blue as hue, saturation and value, each from 0 to 1, and back |
| `rgb2lab(image)`, `lab2rgb(image)` | Red, green and blue as CIE L*a*b*, where equal distances look about equally large, and back. L* runs from 0 to 100, under the light D65 |

## Thresholds

`image > threshold` is the mask of the bright pixels. For a picture of bytes the level is a number
from 0 to 255, given as an `f64`: write `image > u8(level)`, which gives the same mask.

| Function | Finds |
| --- | --- |
| `threshold_otsu(image)` | The level that parts the pixels into the two groups furthest apart. Try this first |
| `threshold_li`, `threshold_isodata`, `threshold_yen`, `threshold_triangle`, `threshold_mean` | Other rules for one level. `threshold_triangle` suits a small bright part on an even ground |
| `threshold_minimum(image, max_num_iter=10000)` | The valley between the histogram's two hills, once averaging has left two |
| `threshold_multiotsu(image, classes=3)` | The `classes - 1` levels that part the pixels into that many groups, an array |
| `threshold_local(image, block_size=3, method="gaussian", offset=0, param=None)` | A level for each pixel from those about it, for uneven light |
| `threshold_niblack(image, window_size=15, k=0.2)`, `threshold_sauvola(image, window_size=15, k=0.2, r=None)` | A level for each pixel from the mean and the spread about it, for text |
| `apply_hysteresis_threshold(image, low, high)` | Pixels above `low` that hang together with one above `high` |

For floats those that give one level, and `threshold_multiotsu`, also take `nbins=256`, but
`threshold_li` takes `tolerance`.

## Blurs and edges

| Function | Gives |
| --- | --- |
| `gaussian(image, sigma=1, mode="nearest", cval=0, truncate=4)` | A blur, as floats from 0 to 1 |
| `sobel`, `scharr`, `prewitt`, each with `axis=None`, and `roberts` | How steep the brightness is at each pixel; with `axis`, the change along it. `axis=0` is scikit-image's `sobel_h` and `axis=1` its `sobel_v` |
| `canny(image, sigma=1, low_threshold=None, high_threshold=None, mask=None, use_quantiles=False)` | A mask of edges one pixel wide |
| `difference_of_gaussians(image, low_sigma, high_sigma=None, mode="nearest", cval=0, truncate=4)` | The details between two sizes: a blur of `low_sigma` less one of `high_sigma`, by default 1.6 times as wide |

## Shapes

`disk(radius)`, `diamond(radius)` and `footprint_rectangle((rows, columns))` make footprints, as
masks. `erosion`, `dilation`, `opening`, `closing`, `white_tophat` and `black_tophat` take a picture
of bytes, of floats or a mask, and a footprint, by default a pixel and its four edge neighbours.

`disk` is that of `skimage.morphology`. The one of `skimage.draw`, which gives the pixels of a disc,
is `Image.ellipse` on a picture.

`skeletonize(mask)` thins the objects of a mask to lines one pixel wide, and
`convex_hull_image(mask)` fills the shape a rubber band round all its pixels takes.

`reconstruction(seed, mask, method="dilation")` spreads the bright parts of `seed` as far as they can
go under `mask`. `image - reconstruction(image - 0.3, image)` leaves the peaks that stand out by up to
0.3, on ground that is not even. `method="erosion"` spreads the dark parts instead, down to `mask`, which
fills holes.

## Objects

| Function | Gives |
| --- | --- |
| `label(image, connectivity=2)` | A number for each object of a mask, or for each group of equal numbers |
| `clear_border(labels, buffer_size=0, bgval=0, mask=None)` | The objects that do not touch the edge |
| `remove_small_objects(ar, max_size=64, connectivity=1)` | A mask or labels without the objects of `max_size` pixels or fewer |
| `remove_small_holes(ar, max_size=64, connectivity=1)` | A mask with small holes filled |
| `watershed(image, markers, connectivity=1, mask=None)` | The basins around `markers` |
| `slic(image, n_segments=100, compactness=10, max_num_iter=10, sigma=0, convert2lab=None, enforce_connectivity=True, min_size_factor=0.5, max_size_factor=3, slic_zero=False, start_label=1)` | Superpixels: labels that part the picture into about `n_segments` patches of like colour. A higher `compactness` makes them squarer |
| `expand_labels(label_image, distance=1)` | Objects grown by up to `distance` pixels, none over another |
| `find_boundaries(label_img, connectivity=1, mode="thick", background=0)` | The pixels where objects end; `mode` is `"thick"`, `"inner"` or `"outer"` |
| `peak_local_max(image, min_distance=1, threshold_abs=None, threshold_rel=None, exclude_border=True, num_peaks=None, labels=None, num_peaks_per_label=None)` | The row and column of each peak, the brightest first |
| `find_contours(image, level=None, fully_connected="low", positive_orientation="low")` | The lines of one brightness, each a list of rows and columns |
| `label2rgb(label, image=None, colors=None, alpha=0.3, bg_label=0, bg_color=(0, 0, 0))` | A colour picture of the objects, as floats |
| `mark_boundaries(image, label_img, color=(1, 1, 0), mode="outer", background_label=0)` | The picture with the objects outlined, as floats |

### Areas and patches

| Function | Gives |
| --- | --- |
| `flood(image, seed_point, connectivity=2, tolerance=None)` | A mask of what a paint bucket fills from the row and column `seed_point`: the pixels that hang together with it and have its level, or one within `tolerance` |
| `flood_fill(image, seed_point, new_value, connectivity=2, tolerance=None)` | The picture, labels or mask with that area painted in `new_value` |
| `relabel_sequential(label_field, offset=1)` | The labels numbered without gaps from `offset`, and two dictionaries: the new number of each old one, and the old number of each new one |
| `join_segmentations(s1, s2)` | Two labelled pictures laid over each other: a number for each pair of labels that meet |
| `felzenszwalb(image, scale=1, sigma=0.8, min_size=20)` | Labels from 0 up that part a grey or colour picture into patches of like colour, as large as the picture's own detail makes them. A larger `scale` gives fewer. 0 is a patch here, not the ground |
| `chan_vese(image, mu=0.25, lambda1=1, lambda2=1, tol=1e-3, max_num_iter=500, dt=0.5, init_level_set="checkerboard")` | A mask that parts a grey picture in two, by an outline that moves until each side is as even as it gets. It finds objects with blurred or broken edges. Which side is True depends on the start: `"disk"`, `"small disk"` or a surface of your own, above 0 inside |

```python
from images import Image
from images.analysis import chan_vese, felzenszwalb, flood_fill, gaussian, label, relabel_sequential


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    # Two cells out of focus, the right one with a hole.
    drawing = Image.new("L", (60, 40), "#303030")
    drawing.ellipse((6, 8, 26, 30), fill="#b0b0b0")
    drawing.ellipse((34, 10, 54, 28), fill="#b0b0b0")
    drawing.ellipse((40, 15, 48, 23), fill="#303030")
    image = gaussian(drawing.to_array(u8)[:, :, 0].copy(), 1.5)

    cells = chan_vese(image, mu=0.1, init_level_set=image - image.mean())
    print(label(cells).max(), "cells of", cells.sum(), "pixels")
    print("without the hole", flood_fill(cells, (19, 44), True).sum())

    labels = label(cells)
    right = flood_fill(labels, (19, 16), 0)
    print("the right one alone is number", relabel_sequential(right)[0].max())
    print("patches of like brightness:", felzenszwalb(image, scale=1000.0).max() + 1)
```

It prints:

```text
2 cells of 645 pixels
without the hole 690
the right one alone is number 1
patches of like brightness: 3
```

### Vessels, fibres and middle lines

| Function | Gives |
| --- | --- |
| `sato(image, sigmas=None, black_ridges=True, mode="reflect", cval=0)` | How much each pixel looks like part of a dark line, or of a bright one with `black_ridges=False`. `sigmas` are the widths looked for, about half as wide as the lines, by default 1, 3, 5, 7 and 9 |
| `frangi(image, sigmas=None, beta=0.5, gamma=None, black_ridges=True, mode="reflect", cval=0)` | The same from 0 to 1, with round spots left out. A larger `beta` lets rounder ones in, and a larger `gamma` leaves out more faint ones |
| `hessian(image, sigmas=None, beta=0.5, gamma=15, black_ridges=True, mode="reflect", cval=0)` | `frangi` with a fixed `gamma`, and 1 where it gives 0 |
| `meijering(image, sigmas=None, alpha=None, black_ridges=True, mode="reflect", cval=0)` | The same from 0 to 1 for faint, thin fibres such as nerves, with more of the noise |
| `thin(image, max_num_iter=None)` | The objects of a mask thinned to lines, or by a pixel all round `max_num_iter` times |
| `medial_axis(image, mask=None, rng=0)` | The middle lines of a mask, with a branch to each corner. `ndimage.distance_transform_edt` of the mask gives half the width there |

```python
from images import Image
from images.analysis import label, medial_axis, sato, thin
from ndimage import distance_transform_edt


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    # Two dark vessels, one thin and one thick, on ground that is brighter on the right.
    drawing = Image.new("L", (120, 60), "#a0a0a0")
    drawing.line([(0, 10), (119, 25)], fill="#606060", width=3)
    drawing.line([(0, 45), (119, 45)], fill="#606060", width=9)
    image = drawing.to_array(u8)[:, :, 0].copy()
    for j in range(120):
        image[:, j] += u8(j // 2)

    vessels = sato(image, [1.0, 2.0, 3.0, 4.0]) > 10.0
    lines = label(thin(vessels))
    for number in [1, 2]:
        print("vessel", number, "has", (lines == number).sum(), "pixels along its middle")

    middle = medial_axis(vessels)
    apart = distance_transform_edt(vessels)
    for i in range(60):
        if middle[i, 60]:
            print(f"in row {i} the vessel is {2.0 * apart[i, 60] - 1.0:.0f} pixels wide")
```

It prints:

```text
vessel 1 has 117 pixels along its middle
vessel 2 has 112 pixels along its middle
in row 17 the vessel is 3 pixels wide
in row 45 the vessel is 9 pixels wide
```

## Spots, lines and circles

| Function | Gives |
| --- | --- |
| `blob_log(image, min_sigma=1, max_sigma=50, num_sigma=10, threshold=0.2, overlap=0.5, log_scale=False, threshold_rel=None, exclude_border=0)` | The bright spots: a row for each with its row, its column and its size. Its radius is about 1.4 times the size |
| `blob_dog(image, min_sigma=1, max_sigma=50, sigma_ratio=1.6, threshold=0.5, overlap=0.5, threshold_rel=None, exclude_border=0)` | The same, faster and a little less exact |
| `blob_doh(image, min_sigma=1, max_sigma=30, num_sigma=10, threshold=0.01, overlap=0.5, log_scale=False, threshold_rel=None)` | Bright and dark spots, the size being about the radius; the fastest for large ones |
| `hough_line(image, theta=None)` | The votes of a mask's pixels for straight lines, and the angles and distances they stand for |
| `hough_line_peaks(hspace, angles, dists, min_distance=9, min_angle=10, threshold=None, num_peaks=None)` | The lines with the most votes: votes, angles and distances. A line holds the points whose `column * cos(angle) + row * sin(angle)` is its distance |
| `hough_circle(image, radius, normalize=True, full_output=False)` | The votes for circles of each `radius`, a whole number or an array of them, about each pixel |
| `hough_circle_peaks(hspaces, radii, min_xdistance=1, min_ydistance=1, threshold=None, num_peaks=None, total_num_peaks=None, normalize=False)` | The circles with the most votes: votes, columns, rows and radii |
| `probabilistic_hough_line(image, threshold=10, line_length=50, line_gap=10, theta=None, rng=0)` | The straight pieces in a mask: for each its two ends, a column and a row each. `rng` is the seed of the order it tries pixels in |
| `circle_perimeter(r, c, radius, shape=None)` | The rows and the columns of the pixels on a circle |

Spots are found in the picture itself, lines and circles in a mask of its edges, such as `canny`
gives:

```python
from images import Image
from images.analysis import blob_log, canny, hough_circle, hough_circle_peaks


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    sky = Image.new("L", (120, 80), 20)
    for x, y, radius in [(20, 20, 3), (60, 30, 6), (95, 55, 10)]:
        sky.ellipse((x - radius, y - radius, x + radius, y + radius), fill="#dcdcdc")
    image = sky.to_array(u8)[:, :, 0].copy()

    spots = blob_log(image, max_sigma=10.0, threshold=0.1)
    for k in range(spots.shape[0]):
        print(f"spot at row {spots[k, 0]:.0f}, column {spots[k, 1]:.0f}, "
              f"radius {1.414 * spots[k, 2]:.1f}")

    radii = Array.arange(5, 13)
    votes = hough_circle(canny(image), radii)
    _, columns, rows, sizes = hough_circle_peaks(votes, radii, 5, 5, total_num_peaks=2)
    for k in range(len(rows)):
        print(f"circle at row {rows[k]}, column {columns[k]}, radius {sizes[k]}")
```

It prints:

```text
spot at row 55, column 95, radius 9.9
spot at row 30, column 60, radius 7.1
spot at row 20, column 20, radius 4.2
circle at row 30, column 60, radius 6
circle at row 55, column 95, radius 10
```

The three that find spots, and the votes, are `ValueError`s when they would take more than 8 GB: ten
sizes of a picture of 100 million pixels do. Shrink the picture, or ask for fewer sizes or radii.

## Backgrounds and templates

| Function | Gives |
| --- | --- |
| `rolling_ball(image, *, radius=100, kernel=None)` | The background of bright things on uneven ground: the levels a ball of `radius` pixels reaches when it rolls along below them. Take it away from the picture. The ball counts a level as a pixel, so levels from 0 to 1 need a `kernel` |
| `ellipsoid_kernel(shape, intensity)`, `ball_kernel(radius, ndim)` | A `kernel` for it: an ellipsoid as wide as `shape` and `intensity` levels tall, and a ball |
| `match_template(image, template, pad_input=False, mode="constant", constant_values=0)` | How well a small picture fits at each place of a larger one: 1 for the same picture at any brightness and contrast, -1 for its negative. The place is the template's upper left corner, or with `pad_input=True` its middle |

```python
from images import Image
from images.analysis import label, match_template, peak_local_max, regionprops_table, rolling_ball


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    # Four coins on a table that is brighter on the right.
    picture = Image.new("L", (160, 60), 0)
    for x, y, size in [(20, 30, 8), (60, 25, 8), (100, 35, 8), (140, 30, 12)]:
        picture.ellipse((x - size, y - size, x + size, y + size), fill="#505050")
    image = picture.to_array(u8)[:, :, 0].copy()
    for j in range(160):
        image[:, j] += u8(j)

    coins = image - rolling_ball(image, radius=30.0)
    table = regionprops_table(label(coins > 40), coins, ["label", "area", "centroid"])
    for name, column in table.items():
        print(name, column)

    fits = match_template(image, image[15:36, 50:71].copy(), pad_input=True)
    places = peak_local_max(fits, min_distance=5, threshold_abs=0.95)
    # All three fit but for the last digit, so sort them by their place.
    for down, across in sorted([(places[k, 0], places[k, 1]) for k in range(places.shape[0])]):
        print(f"row {down}, column {across}, fits {fits[down, across]:.2f}")
```

It prints:

```text
label [1. 2. 3. 4.]
area [221. 489. 221. 221.]
centroid-0 [25. 30. 30. 35.]
centroid-1 [ 60. 140.  20. 100.]
row 25, column 60, fits 1.00
row 30, column 20, fits 1.00
row 35, column 100, fits 1.00
```

## Textures

| Function | Gives |
| --- | --- |
| `graycomatrix(image, distances, angles, levels=256, symmetric=False, normed=False)` | How often each two levels lie a step apart: `[i, j, d, a]` counts the pixels of level `i` with one of level `j` at `distances[d]` pixels in the direction `angles[a]`, 0 to the right and a quarter turn down. Shares that add up to 1 with `normed=True` |
| `graycoprops(P, prop="contrast")` | One number for each step of that: `"contrast"`, `"dissimilarity"`, `"homogeneity"`, `"ASM"`, `"energy"`, `"entropy"`, `"mean"`, `"variance"`, `"std"` or `"correlation"` |
| `local_binary_pattern(image, P, R, method="default")` | For each pixel, which of `P` neighbours at radius `R` are at least as bright as it. A histogram of `method="uniform"` is a good measure of a texture; the others are `"ror"`, `"nri_uniform"` and `"var"` |
| `hog(image, orientations=9, pixels_per_cell=(8, 8), cells_per_block=(3, 3), block_norm="L2-Hys", visualize=False, transform_sqrt=False)` | How strong the edges along each direction are in each cell of the picture, a list of numbers that tells shapes apart. With `visualize=True` also a picture of them |

```python
from images.analysis import graycomatrix, graycoprops, local_binary_pattern


def main() -> Raises[None, ValueError]:
    stripes: Array[u8, 2] = Array.zeros((32, 32), u8)
    checks: Array[u8, 2] = Array.zeros((32, 32), u8)
    for i in range(32):
        for j in range(32):
            stripes[i, j] = u8(200 * (j // 2 % 2))
            checks[i, j] = u8(200 * ((i // 2 + j // 2) % 2))
    for name, image in [("stripes", stripes), ("checks", checks)]:
        steps = graycomatrix(image, distances=[2], angles=[0.0, 1.5708], symmetric=True, normed=True)
        contrast = graycoprops(steps, "contrast")
        print(f"{name}: contrast across {contrast[0, 0]:.0f}, down {contrast[0, 1]:.0f}")
        patterns = local_binary_pattern(image, P=8, R=1.0, method="uniform")
        print(f"  {Array([(patterns == f64(k)).sum() for k in range(10)])}")
```

It prints:

```text
stripes: contrast across 40000, down 0
  [  0   0   0  32   0 480   0   0 512   0]
checks: contrast across 40000, down 40000
  [  0   0   0 512   0   0   0   0 512   0]
```

## Lines and circles through points

`ransac` lays a line or a circle through points of which some are wrong. It tries it through a few
points at a time and keeps the try that the most points agree with.

| Name | Is |
| --- | --- |
| `ransac(data, model_class, min_samples, residual_threshold, max_trials=100, stop_sample_num=None, stop_residuals_sum=0, stop_probability=1, rng=0, initial_inliers=None)` | The shape and an array that is True for each good point, one nearer than `residual_threshold`. `data` has a row for each point, `model_class` is `LineModelND()` or `CircleModel()`, and `min_samples` how many points a try takes: 2 for a line, 3 for a circle |
| `LineModelND(origin, direction)` | A line. `origin` and `direction` are fields; `predict_y(x)`, `predict_x(y)` and `predict(x, axis=0)` give its points |
| `CircleModel(center, radius)` | A circle, with both as fields; `predict_xy(t)` gives its points at angles |

`LineModelND.from_estimate(points)` and `CircleModel.from_estimate(points)` lay one through all the
points, by least squares, and `residuals(points)` says how far each point is from it.

```python
from images.analysis import LineModelND, ransac


def main() -> Raises[None, ValueError]:
    points = Array([[0.0, 1.0], [1.0, 3.1], [2.0, 4.9], [3.0, 20.0], [4.0, 9.0], [5.0, 11.1]])
    line, good = ransac(points, LineModelND(), min_samples=2, residual_threshold=0.5)
    print(good)
    print(f"at 10: {line.predict_y(Array([10.0]))[0]:.2f}")
    print(f"all points: {LineModelND.from_estimate(points).predict_y(Array([10.0]))[0]:.2f}")
```

It prints:

```text
[ True  True  True False  True  True]
at 10: 21.10
all points: 49.09
```

A shape of your own is a class with `RansacModelProtocol` among its bases, as in
`class Level(Struct, RansacModelProtocol)`, and two methods: `estimate(self: InOut[Self], data:
Array[f64, 2]) -> bool`, which lays it and says whether it could, and `residuals(self, data:
Array[f64, 2]) -> Array[f64, 1]`.

## Corners

| Function | Gives |
| --- | --- |
| `corner_harris(image, method="k", k=0.05, eps=1e-6, sigma=1)` | How much each pixel looks like a corner |
| `corner_peaks(response, min_distance=1, threshold_abs=None, threshold_rel=None, exclude_border=True, num_peaks=None)` | The row and column of each corner in that, the clearest first |
| `structure_tensor(image, sigma=1, mode="constant", cval=0)` | The three arrays `corner_harris` starts from |

## Turning and resizing

These take grey and colour pictures, and give floats from 0 to 1.

| Function | Gives |
| --- | --- |
| `resize(image, (rows, columns), order=1, mode="reflect", cval=0, clip=True, anti_aliasing=None)` | The picture in that size, blurred first when it gets smaller |
| `rescale(image, scale, ...)` | The same, `scale` times as large |
| `rotate(image, angle, resize=False, center=None, order=1, mode="constant", cval=0, clip=True)` | The picture turned by `angle` degrees against the clock |
| `warp(image, inverse_map, output_shape=None, order=1, mode="constant", cval=0, clip=True)` | The picture moved by any transform; `inverse_map` says where in `image` each pixel comes from |

`AffineTransform(scale=(1, 1), rotation=0, shear=0, translation=(0, 0))`,
`SimilarityTransform(scale=1, rotation=0, translation=(0, 0))` and `ProjectiveTransform(matrix)` make
transforms, with angles in radians. A point is a column and then a row in them, as in scikit-image.
`first + second` does both, `t.inverse` undoes `t`, `t(points)` moves an array of points, and
`t.params` is the 3 by 3 matrix.

```python
from images.analysis import AffineTransform, corner_harris, corner_peaks, warp
from linalg import LinAlgError


def main() -> Raises[None, RuntimeError | ValueError]:
    square: Array[f64, 2] = Array.zeros((60, 60))
    square[20:40, 20:40] = 1.0
    move = AffineTransform(rotation=0.5, translation=(20.0, -5.0))
    try:
        moved = warp(square, move.inverse)
        corners = corner_peaks(corner_harris(moved), min_distance=5, threshold_rel=0.1)
        for k in range(corners.shape[0]):
            print(corners[k, 0], corners[k, 1])
    except LinAlgError:
        print("the transform cannot be undone")
```

It prints:

```text
39 19
31 44
23 28
47 35
```

## Laying one picture over another

| Function | Gives |
| --- | --- |
| `phase_cross_correlation(reference, moving, upsample_factor=1, normalization="phase")` | How many rows and columns to move `moving` by to lie over `reference`, the error left and the phase. An `upsample_factor` of 100 finds the shift to a hundredth of a pixel. Use `normalization=None` for noisy pictures |
| `estimate_transform(ttype, src, dst)` | The transform that brings the points `src` nearest to `dst`. `ttype` is `"euclidean"`, `"similarity"`, `"affine"` or `"projective"`, which need 2, 2, 3 and 4 points |

Points are a column and then a row, as for the transforms above. `warp` takes the way back, so ask for
the transform from the picture you want to the picture you have:

```python
from images.analysis import estimate_transform, phase_cross_correlation, warp


def main() -> Raises[None, ValueError]:
    page: Array[f64, 2] = Array.zeros((60, 80))
    page[20:30, 30:50] = 1.0
    moved: Array[f64, 2] = Array.zeros((60, 80))
    moved[24:34, 27:47] = 1.0
    shift, error, _ = phase_cross_correlation(page, moved)
    print(shift, f"{error:.3f}")

    corners = Array([[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [0.0, 20.0]])
    seen = Array([[30.0, 20.0], [50.0, 20.0], [50.0, 30.0], [30.0, 30.0]])
    straight = warp(page, estimate_transform("projective", corners, seen), (20, 40))
    print(straight.shape, f"{straight.mean():.3f}")
```

It prints:

```text
[-4.  3.] 1.000
(20, 40) 0.963
```

## Noise and comparing

| Function | Gives |
| --- | --- |
| `random_noise(image, mode="gaussian", rng=0, clip=True, mean=0, var=0.01, amount=0.05, salt_vs_pepper=0.5)` | The picture with noise; `mode` is `"gaussian"`, `"speckle"`, `"s&p"`, `"salt"` or `"pepper"`, and `rng` the seed |
| `estimate_sigma(image)` | How strong the noise is, as a standard deviation: a number, or for a colour picture an array with one for each channel. A picture of bytes gives levels from 0 to 255 |
| `denoise_wavelet(image, sigma=None, wavelet="db1", mode="soft", wavelet_levels=None, convert2ycbcr=False, method="BayesShrink", rescale_sigma=True)` | The picture without its small details, which are mostly noise. For colour, `convert2ycbcr=True` mostly looks better |
| `denoise_nl_means(image, patch_size=7, patch_distance=11, h=0.1, fast_mode=True, sigma=0)` | Each pixel as the mean of those whose surroundings look like its own, which keeps texture. With `sigma` from `estimate_sigma`, on brightness from 0 to 1, an `h` of 0.6 to 0.8 times it is a good start |
| `denoise_tv_chambolle(image, weight=0.1, eps=2e-4, max_num_iter=200)` | The picture without its noise and with its edges |
| `mean_squared_error(a, b)`, `normalized_root_mse(true, test, normalization="euclidean")` | How far apart two pictures are |
| `peak_signal_noise_ratio(true, test, data_range=None)` | The same in decibels, more for less noise |
| `structural_similarity(a, b, win_size=None, data_range=None, gaussian_weights=False)` | How alike they look, 1 for the same. Floats must say `data_range`, the span they can have |

All take grey and colour pictures, of bytes or floats.

## Measuring

`regionprops(labels)` lists the objects of a labelled picture, each a `RegionProperties`,
`regionprops(labels, image)` with their brightness. A region works out each property when it is
read:

| Property | Is |
| --- | --- |
| `label`, `bbox`, `image`, `coords` | Its number, first row, first column, one past the last row and column, its mask, and its pixels' places |
| `area`, `area_bbox`, `area_filled`, `area_convex` | Pixels in it, in its box, with holes filled, and in its convex hull |
| `extent`, `solidity` | Its share of the box, and of the hull |
| `centroid`, `centroid_weighted` | Its middle, and where its brightness balances |
| `axis_major_length`, `axis_minor_length`, `eccentricity`, `orientation` | Those of the ellipse that spreads as it does |
| `equivalent_diameter_area`, `perimeter` | The diameter of a circle of its area, and the length of its outline |
| `inertia_tensor`, `inertia_tensor_eigvals` | How its pixels spread about its middle: three numbers, the second one standing twice in scikit-image's matrix, and two |
| `intensity_mean`, `intensity_max`, `intensity_min`, `image_intensity` | Its brightness, NaN without a picture |

`regionprops_table(labels, image=None, properties=["label", "bbox"], separator="-")` measures all
objects into a dictionary of columns, as in the example of [backgrounds and
templates](#backgrounds-and-templates). Each column is an array of floats, the labels too. For a
[frame](dataframes.md) with a type for each column make a list of your own row class in a loop.

```python
from images.analysis import label, peak_local_max, regionprops, watershed
from ndimage import distance_transform_edt


def main() -> Raises[None, RuntimeError | ValueError]:
    mask: Array[bool, 2] = Array.zeros((30, 50)) != 0.0
    for row in range(30):
        for column in range(50):
            first = (row - 14) ** 2 + (column - 16) ** 2 <= 100
            mask[row, column] = first or (row - 14) ** 2 + (column - 32) ** 2 <= 100
    distance = distance_transform_edt(mask)
    peaks = peak_local_max(distance, min_distance=5)
    markers: Array[int, 2] = Array.zeros((30, 50), dtype=int)
    for k in range(peaks.shape[0]):
        markers[peaks[k, 0], peaks[k, 1]] = k + 1
    print(label(mask).max(), "object, parted into:")
    for region in regionprops(watershed(-distance, markers, mask=mask)):
        print(region.label, region.bbox, region.area, f"{region.solidity:.3f}")
```

It prints:

```text
1 object, parted into:
1 (4, 6, 25, 25) 307.0 0.945
2 (4, 25, 25, 43) 294.0 0.942
```

### Whole masks and pictures

These measure a mask or a picture as it is, without labels.

| Function | Gives |
| --- | --- |
| `perimeter(image, neighborhood=4)` | The length of the outlines in a mask, holes included, along the middles of the border pixels |
| `perimeter_crofton(image, directions=4)` | The same by counting how often lines cross them, nearer to the length of the shape that was drawn |
| `euler_number(image, connectivity=2)` | The number of objects in a mask less the number of their holes |
| `centroid(image, spacing=(1, 1))` | The row and the column where the brightness balances |
| `moments(image, order=3, spacing=(1, 1))` | The sums of brightness times row to the power `p` times column to the power `q`, at `[p, q]` |
| `moments_central(image, center=None, order=3, spacing=(1, 1))` | The same about the middle, or about `center`, so that they stay when the object moves |
| `moments_normalized(mu, order=3, spacing=(1, 1))` | Those of `moments_central` made to stay when the object grows too |
| `moments_hu(nu)` | Seven numbers made of those of `moments_normalized`, which stay when the object turns as well: a way to tell shapes apart |
| `profile_line(image, src, dst, linewidth=1, order=1, mode="reflect", cval=0)` | The brightness along the line from the row and column `src` to `dst`, one number for each step of about a pixel; with a `linewidth` the mean across that many pixels |

## Projections and blur

| Function | Gives |
| --- | --- |
| `radon(image, theta=None, circle=True)` | The projections of a picture, as a CT scanner takes them: a column for each angle of `theta`, in degrees, by default 0 to 179. With `circle` the picture should be 0 outside the circle that fits in it |
| `iradon(radon_image, theta=None, output_size=None, filter_name="ramp", interpolation="linear", circle=True)` | The picture back from its projections. For noisy ones take a softer `filter_name`: `"shepp-logan"`, `"cosine"`, `"hamming"` or `"hann"`. `interpolation` is also `"nearest"` or `"cubic"` |
| `richardson_lucy(image, psf, num_iter=50, clip=True, filter_epsilon=None)` | The picture sharpened by taking out a known blur: `psf` is what the blur makes of one bright point, and adds up to 1. More rounds sharpen more, noise too. Give `clip=False` for brightness past 1, such as counts of photons |

```python
from images import Image
from images.analysis import centroid, iradon, perimeter_crofton, profile_line, radon


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    # A head as a scanner sees it: a skull, and a bright spot inside.
    drawing = Image.new("L", (101, 101), 0)
    drawing.ellipse((15, 10, 85, 90), fill="#ffffff")
    drawing.ellipse((20, 15, 80, 85), fill="#333333")
    drawing.ellipse((56, 36, 64, 44), fill="#999999")
    head = drawing.to_array(u8)[:, :, 0].copy()

    scan = radon(head)
    print("one row for each line, one column for each degree:", scan.shape)
    found = iradon(scan, filter_name="hann")
    across = profile_line(found, (40.0, 30.0), (40.0, 80.0), linewidth=3)
    print("along row 40:", " ".join([f"{level:.1f}" for level in across[0:51:5]]))

    spot = found[30:51, 50:71] > 0.4
    row, column = centroid(spot)
    print(f"spot at row {row + 30.0:.1f}, column {column + 50.0:.1f}, "
          f"{perimeter_crofton(spot):.0f} pixels around")
```

It prints:

```text
one row for each line, one column for each degree: (101, 180)
along row 40: 0.2 0.2 0.2 0.2 0.2 0.3 0.6 0.3 0.2 0.2 0.8
spot at row 40.0, column 60.0, 29 pixels around
```

## Peaks, sums and blocks

| Function | Gives |
| --- | --- |
| `local_maxima(image, connectivity=2, allow_borders=True)` | A mask of every peak: the pixels, or level stretches of them, with nothing brighter beside them. `local_minima` gives the hollows |
| `h_maxima(image, h)` | A mask of the peaks that stand out by at least `h`, without the small ones that noise makes. `h_minima` gives the hollows at least `h` deep |
| `integral_image(image)` | At each pixel the sum of all above it and to its left, so that the sum over any rectangle takes four looks. Of bytes in whole numbers |
| `downscale_local_mean(image, factors, cval=0)` | The picture made smaller by whole factors down and across, each pixel the mean of its block. `cval` fills up blocks that reach past the end |

`label` numbers the peaks, and the numbers serve as the `markers` of `watershed`.

```python
from images import Image
from images.analysis import downscale_local_mean, gaussian, h_maxima, integral_image, label, local_maxima


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    # Two hills of light with ripples on them.
    drawing = Image.new("L", (80, 40), 20)
    drawing.ellipse((10, 8, 34, 32), fill="#b0b0b0")
    drawing.ellipse((44, 8, 68, 32), fill="#d0d0d0")
    image = gaussian(drawing.to_array(u8)[:, :, 0].copy(), 5.0)
    for i in range(40):
        for j in range(80):
            image[i, j] += 0.004 * f64((i * 3 + j * 5) % 7)

    print(label(local_maxima(image)).max(), "peaks,", label(h_maxima(image, 0.1)).max(), "hills")

    sums = integral_image(image)
    box = sums[32, 34] - sums[7, 34] - sums[32, 9] + sums[7, 9]
    print(f"light in the box of the left hill: {box:.1f}")
    small = downscale_local_mean(image, (4, 4))
    print(small.shape, f"light {image.sum():.1f}, and {16.0 * small.sum():.1f} when shrunk")
```

It prints:

```text
82 peaks, 2 hills
light in the box of the left hill: 288.4
(10, 20) light 943.9, and 943.9 when shrunk
```

## Stains, masks and segmentations compared

| Function | Gives |
| --- | --- |
| `pearson_corr_coeff(image0, image1, mask=None)` | How two stains rise and fall together, from -1 to 1, and the p-value. With a `mask` only its True pixels count, here and in the next three |
| `manders_coloc_coeff(image0, image1_mask, mask=None)` | The share of the light of `image0` that lies where the mask of the other stain is True |
| `manders_overlap_coeff(image0, image1, mask=None)` | How well the light of the two overlaps, from 0 to 1 |
| `intersection_coeff(image0_mask, image1_mask, mask=None)` | The share of the pixels of one mask that are in the other |
| `hausdorff_distance(image0, image1, method="standard")` | How many pixels apart two masks are at worst, or by the mean way with `method="modified"` |
| `adapted_rand_error(image_true, image_test, ignore_labels=None, alpha=0.5)` | How wrong a segmentation is, from 0 to 1, its precision and its recall. Pixels labelled 0 in the true one do not count, unless `ignore_labels` says others |
| `variation_of_information(image0, image1, ignore_labels=None)` | Two numbers in bits: how much the second one cuts the objects of the first, and how much it joins them |
| `normalized_mutual_information(image0, image1, bins=100)` | How well one picture foretells the other, from 1 to 2, even if they show a thing in other shades |
| `shannon_entropy(image, base=2)` | How much a pixel tells, in bits |
| `blur_effect(image, h_size=11)` | How blurred a grey or colour picture is, from 0 to 1 |

```python
from images import Image
from images.analysis import (
    adapted_rand_error, blur_effect, gaussian, hausdorff_distance, label, manders_coloc_coeff,
    pearson_corr_coeff, variation_of_information,
)


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    # Two stains of the same three cells, the second a little to the right.
    red = Image.new("L", (90, 40), 0)
    green = Image.new("L", (90, 40), 0)
    for x in [18, 45, 72]:
        red.ellipse((x - 9, 11, x + 9, 29), fill="#c8c8c8")
        green.ellipse((x - 5, 11, x + 13, 29), fill="#a0a0a0")
    first = gaussian(red.to_array(u8)[:, :, 0].copy(), 1.0)
    second = gaussian(green.to_array(u8)[:, :, 0].copy(), 1.0)
    r, _ = pearson_corr_coeff(first, second)
    share = manders_coloc_coeff(first, second > 0.3)
    print(f"correlation {r:.2f}, {100.0 * share:.0f}% of the red light in the green cells")
    print(f"at most {hausdorff_distance(first > 0.4, second > 0.3):.1f} pixels apart")

    # A segmentation that takes the last two cells for one.
    true = label(first > 0.4)
    found = true.copy()
    found[true == 3] = 2
    wrong, _, _ = adapted_rand_error(true, found)
    adds = variation_of_information(true, found)
    print(f"error {wrong:.2f}, {adds[0]:.2f} bits cut and {adds[1]:.2f} bits joined")

    print(f"blur {blur_effect(first):.2f}, and {blur_effect(gaussian(first, 3.0)):.2f} out of focus")
```

It prints:

```text
correlation 0.74, 72% of the red light in the green cells
at most 4.0 pixels apart
error 0.25, 0.00 bits cut and 0.15 bits joined
blur 0.51, and 0.82 out of focus
```

## Where each name went

| scikit-image | Here, all from `images.analysis` |
| --- | --- |
| `from skimage.filters import ...` | `apply_hysteresis_threshold`, `difference_of_gaussians`, `frangi`, `gaussian`, `hessian`, `meijering`, `prewitt`, `roberts`, `sato`, `scharr`, `sobel` and the `threshold_` functions. `sobel_h` and the like are `sobel(image, axis=0)`. `median` is `ndimage.median_filter`, `laplace` `ndimage.laplace`, `unsharp_mask` that of `images.filters` |
| `from skimage.feature import ...` | `canny`, `blob_dog`, `blob_doh`, `blob_log`, `corner_harris`, `corner_peaks`, `graycomatrix`, `graycoprops`, `hog`, `local_binary_pattern`, `match_template`, `peak_local_max`, `structure_tensor` |
| `from skimage.measure import ...` | `CircleModel`, `LineModelND`, `blur_effect`, `centroid`, `euler_number`, `find_contours`, `intersection_coeff`, `label`, `manders_coloc_coeff`, `manders_overlap_coeff`, `moments`, `moments_central`, `moments_hu`, `moments_normalized`, `pearson_corr_coeff`, `perimeter`, `perimeter_crofton`, `profile_line`, `ransac`, `regionprops`, `regionprops_table`, `shannon_entropy` |
| `from skimage.segmentation import ...` | `chan_vese`, `clear_border`, `expand_labels`, `felzenszwalb`, `find_boundaries`, `flood`, `flood_fill`, `join_segmentations`, `mark_boundaries`, `relabel_sequential`, `slic`, `watershed` |
| `from skimage.morphology import ...` | `black_tophat`, `closing`, `convex_hull_image`, `diamond`, `dilation`, `disk`, `erosion`, `flood`, `flood_fill`, `footprint_rectangle`, `h_maxima`, `h_minima`, `local_maxima`, `local_minima`, `medial_axis`, `opening`, `reconstruction`, `remove_small_holes`, `remove_small_objects`, `skeletonize`, `thin`, `white_tophat`. `binary_opening` and the like are the plain ones on a mask |
| `from skimage.exposure import ...` | `adjust_gamma`, `adjust_log`, `adjust_sigmoid`, `cumulative_distribution`, `equalize_adapthist`, `equalize_hist`, `histogram`, `match_histograms`, `rescale_intensity` |
| `from skimage.color import ...` | `gray2rgb`, `hsv2rgb`, `lab2rgb`, `label2rgb`, `rgb2gray`, `rgb2hsv`, `rgb2lab` |
| `from skimage.util import ...` | `img_as_float`, `img_as_ubyte`, `invert`, `random_noise` |
| `from skimage.io import imread, imsave` | `Image.open(path).to_array(u8)` and `Image.fromarray(pixels).save(path)` of [`images`](images.md) |
| `from skimage.transform import ...` | `AffineTransform`, `ProjectiveTransform`, `SimilarityTransform`, `rescale`, `resize`, `rotate`, `warp`, `warp_polar`, `downscale_local_mean`, `estimate_transform`, `hough_circle`, `hough_circle_peaks`, `hough_line`, `hough_line_peaks`, `integral_image`, `iradon`, `probabilistic_hough_line`, `radon`. `Image.resize` and `Image.rotate` keep a picture an `Image` |
| `from skimage.registration import ...` | `phase_cross_correlation` |
| `from skimage.filters.rank import ...` | `median`, `minimum` and `maximum` are `median_filter`, `minimum_filter` and `maximum_filter` of [`ndimage`](ndimage.md), `mean` its `uniform_filter`, over a square or, but for the last, a `footprint`. Within a footprint of the edge they differ: scikit-image leaves out what lies past it, `ndimage` fills it in. `equalize` and `enhance_contrast` have no twin, and `equalize_adapthist` does their work |
| `from skimage.draw import ...` | `circle_perimeter`. For the rest draw on an [`Image`](images.md#drawing): `line`, `rectangle`, `ellipse`, `polygon` |
| `from skimage.metrics import ...` | `adapted_rand_error`, `hausdorff_distance`, `mean_squared_error`, `normalized_mutual_information`, `normalized_root_mse`, `peak_signal_noise_ratio`, `structural_similarity`, `variation_of_information` |
| `from skimage.restoration import ...` | `ball_kernel`, `denoise_nl_means`, `denoise_tv_chambolle`, `denoise_wavelet`, `ellipsoid_kernel`, `estimate_sigma`, `richardson_lucy`, `rolling_ball` |
| `from skimage import data` | No sample pictures come with Baryon: open your own |
| `from scipy import ndimage as ndi` | [`ndimage`](ndimage.md) |

## Differences from scikit-image

- **Results are those of scikit-image 0.26.0**, compared over photographs and small random pictures.
  Masks, labels, peaks, contours and pictures of bytes are the same. Floats can differ in their last
  digits, by about 1 part in 10^13 at most.
- **A threshold is always an `f64`**, `127.0`, where some of scikit-image's thresholds of a picture
  of bytes are whole numbers, `127`. So are the values `histogram` and `cumulative_distribution`
  count.
- **`remove_small_objects(mask, 64)`** removes objects of 64 pixels too, as in 0.26. Before 0.26 the
  number was called `min_size` and objects of that size stayed. `min_size=` and `area_threshold=`
  are not taken.
- **`find_boundaries` with `"outer"`**, and so `mark_boundaries`, does what scikit-image documents.
  scikit-image itself marks the inside of objects too when the labels are 64-bit whole numbers.
- **`rescale_intensity`** refuses levels that are NaN or infinite, where scikit-image warns and
  gives a picture of NaN. `adjust_log` and `adjust_sigmoid` refuse a gain that takes a byte past 0
  to 255, where scikit-image lets it wrap round.
- **`random_noise`** draws from Baryon's own generator, so its noise is as strong as scikit-image's but
  not the same noise. Without `rng` it is the same on every run, where scikit-image's differs. Its
  modes `"poisson"` and `"localvar"` are not there.
- **Colour pictures need no `channel_axis`.** `denoise_tv_chambolle`, `rescale` and
  `structural_similarity` take each channel by itself, as with `channel_axis=-1`.
- **`resize`, `rotate` and `warp` give floats for bytes** at every `order`; scikit-image keeps bytes
  at `order=0`. `warp` takes a transform, not a function, and an `order` of 0, 1 or 3. With `order=0`
  and a `mode` of `"symmetric"` or `"reflect"`, a place past the edge that lies exactly halfway
  between two pixels may take the other one of the two.
- **`find_contours`** of a picture of bytes finds its `level` halfway between the darkest and the
  brightest pixel. scikit-image adds the two in bytes, so past 255 it takes a level 128 too low, and
  often finds no line.
- **`orientation`** of an object that lies exactly along the rows can be a half turn from scikit-image's,
  pi / 2 for -pi / 2, which is the same line.
- **`equalize_adapthist`** takes grey pictures only, and `kernel_size` as two numbers. **`match_histograms`**
  gives floats for a grey picture of bytes, as scikit-image does.
- **`phase_cross_correlation`** picks one of the shifts when two fit equally well, not always the one
  scikit-image picks. It takes no masks, and refuses an `upsample_factor` over 1000.
- **`estimate_transform`** gives a `ProjectiveTransform` for every `ttype`, and raises `ValueError` for
  points that leave the transform open, where scikit-image gives an object that says so. The types
  `"polynomial"` and `"piecewise-affine"` are not there.
- **`reconstruction`** takes the eight neighbours of a pixel, scikit-image's own default, and no
  `footprint`.
- **`slic`** takes a grey picture without `channel_axis=None`, and no `convert2lab` for it. Its
  brightness runs to 1 and not to 100, so give it a hundredth of the `compactness`, such as 0.1. `mask`
  and `spacing` are not there.
- **`denoise_wavelet`** knows the wavelets `"db1"`, also called `"haar"`, and `"db2"`. It takes one
  `sigma` for all channels, and `convert2ycbcr` for colour pictures only. A picture that is even
  ground stays as it is, where scikit-image gives NaN. On small drawings of a few flat levels
  `estimate_sigma` can differ, because it leaves out details of 0 and rounding decides which those are.
- **`denoise_nl_means`** refuses a `patch_size` of 1, for which scikit-image blurs the picture. Its
  fast form leaves out the first row and column of each patch, as scikit-image's does. It has no
  `preserve_range`: floats are taken as they are.
- **Spots that overlap** are sorted out from the largest down, so each one left out shares too much
  with one in the result. scikit-image takes the pairs in no set order, so where many spots overlap in
  a chain, as on coarse texture, some of them differ. `exclude_border` is a number of pixels. The
  sizes are one number for both axes.
- **`hough_line_peaks` and `hough_circle_peaks`** give the later one first of two with equally many
  votes, where scikit-image's order is not set. `hough_ellipse` is not there
  yet, nor is `method="andres"` of `circle_perimeter`.
- **`ransac` takes an empty shape, not a class:** `ransac(points, LineModelND(), ...)`, with the
  brackets. It raises `ValueError` when no point is near any try, where scikit-image gives `None`.
  `is_data_valid`, `is_model_valid`, pairs of arrays and `EllipseModel` are not there yet, so it does
  not find the transform between two pictures. `LineModelND.from_estimate` and
  `CircleModel.from_estimate` raise `ValueError` for points that settle nothing. The direction of a line
  may point the other way.
- **`ransac` and `probabilistic_hough_line`** give the same on every run, and exactly what scikit-image
  gives with `rng=0`. scikit-image without `rng` gives something else each time; pass another number
  for another order.
- **`graycomatrix`** takes whole numbers with 256 `levels` unless told otherwise; scikit-image wants
  `levels` for all but bytes. Write a list of angles with a point in each number, `[0.0, 0.785]`.
- **`local_binary_pattern`** takes up to 52 neighbours, so that its patterns are exact. scikit-image's
  `"default"` and `"ror"` go wrong above 31.
- **`hog`** adds up its votes in double precision and scikit-image in single, so they differ by about 1
  part in 10^7. An edge that lies on the border between two directions, such as one of 45 degrees with
  8 `orientations`, may vote for the other one, and in a colour picture two channels that are equally
  strong give the first. The numbers come as one list, without `feature_vector=False`.
- **`match_template`** gives 0 on even ground, where scikit-image can give a small number left over
  from rounding. **`rolling_ball`** counts NaN as no pixel and has no `nansafe`.
- **`regionprops_table`** gives floats in every column and has no `extra_properties`.
- **`rgb2lab` and `lab2rgb`** know the light D65 at 2 degrees only, scikit-image's own default, and
  `lab2rgb` gives no warning for colours outside sRGB.
- **`radon`** gives no warning when the picture is not 0 outside the circle, and neither it nor
  `iradon` has `preserve_range`: floats are taken as they are.
- **`profile_line`** takes the mean across the line, with no other `reduce_func`, and grey pictures
  only. A picture of bytes has each point rounded to a whole number first, as in scikit-image.
- **`moments_central`** without a `center` leaves the entries whose `p + q` is past `order` 0, as
  scikit-image does. `spacing` is always two numbers. `perimeter`, `perimeter_crofton` and
  `euler_number` take masks: write `labels > 0` for a labelled picture. They refuse settings other
  than those named, where scikit-image takes the default.
- **`richardson_lucy`** takes floats only, because scikit-image does not scale bytes to 0 to 1 and
  then cuts them off at 1: write `img_as_float(image)`.
- **`flood` and `flood_fill`** take no `footprint` and give a new picture, without `in_place`.
  `tolerance` is for pictures of bytes and floats. A `seed_point` outside the picture is a
  `ValueError`.
- **`relabel_sequential`** gives dictionaries for its two maps, and **`join_segmentations`** no
  `return_mapping`.
- **`felzenszwalb`** takes the steps between pixels from the smallest up. Where many are of exactly
  the same size, scikit-image's order among them is not set, and some patches can differ.
- **`chan_vese`** has no `extended_output`. Give your own surface by name, as in
  `init_level_set=surface`.
- **`medial_axis`** gives the same on every run, and exactly what scikit-image gives with `rng=0`;
  without `rng` scikit-image picks another order each time. It has no `return_distance`: call
  `distance_transform_edt` of `ndimage`.
- **`sato`, `frangi`, `meijering` and `hessian`** take their widths as a list of floats, such as
  `[1.0, 2.0]`. Those of 0 or below are a `ValueError`. `beta`, `gamma` and the arguments after
  them go by name. Where a pixel bends equally up one way and down the other, rounding decides
  whether `frangi` and `meijering` see a line there, here as in scikit-image, and the two can
  differ.
- **`thin`** goes on to the end for a `max_num_iter` of 0, as in scikit-image.
- **`manders_overlap_coeff`** takes bytes as the numbers they are. scikit-image squares them as
  bytes, which goes past 255 and gives a wrong share, so give it floats to compare.
- **`adapted_rand_error` and `variation_of_information`** have no `table`.
- **`hausdorff_distance`** wants two masks of one shape, and **`blur_effect`** takes the worse of the
  two directions, with no other `reduce_func`, and wants a picture of at least 4 pixels each way.
- **`local_maxima`, `h_maxima` and their opposites** take no `footprint`, and `local_maxima` no
  `indices`: `nonzero()` of the mask gives the places. `h_maxima` gives a mask, where scikit-image
  gives bytes of 0 and 1.
- **`integrate`** is not there, because the name is that of the module `integrate`. Four looks do
  the same, as in the example above.
- **`downscale_local_mean`** takes two factors.
- **Two axes only** for the functions not said to take colours. scikit-image also takes stacks.
- **Not taken yet:** `mask=` of the edge filters, `markers` as a count, `compactness` and
  `watershed_line` of `watershed`, `footprint` of `peak_local_max`, `spacing` and `offset` of
  `regionprops`, `mode="subpixel"`, `kind="avg"` of `label2rgb`, `method="lee"` of
  `skeletonize`, and `full=` and `gradient=` of `structural_similarity`.

## Cost

Most functions pass over the picture once or a few times, their rows shared among the cores.
`label` joins runs of pixels, `watershed` puts each pixel through a heap on one core, and
`peak_local_max` sorts the peaks. `regionprops` copies each object's box. `threshold_niblack` and
`threshold_sauvola` cost the same for any window. `skeletonize` runs once
for each pixel it takes off the thickest object's edge, and `denoise_tv_chambolle` up to
`max_num_iter` times, over all pixels. `threshold_multiotsu` tries every choice of levels: with 256
levels, 5 classes are 170 million. `phase_cross_correlation` makes three Fourier transforms.
`slic` compares each pixel with about 16 centres,
`max_num_iter` times. `denoise_nl_means` compares
each pixel with `(2 * patch_distance + 1) ** 2` others. `match_histograms`
sorts pictures of floats with many levels, on one core. `blob_log` and `blob_dog` blur the picture for each size and
hold every result at once. `rolling_ball` compares each pixel with those under the ball, up to
31,000 for a `radius` of 100. `match_template` makes three Fourier transforms. `local_binary_pattern` blends `P` neighbours for each pixel, and
`graycomatrix` passes over the picture once for each step. `hough_line` counts each pixel of the mask for each angle, and
`hough_circle` for each pixel of each circle. `ransac` measures every point for each try, and
`probabilistic_hough_line` counts like `hough_line` but on one core. `radon` turns the picture once for each
angle, and `iradon` takes a step for each angle and pixel. `richardson_lucy` makes two convolutions
for each round. `flood` looks about three times at each pixel of the area and beside it, and at no
other, and `felzenszwalb` sorts four numbers for each pixel, both on one core. `chan_vese` passes over the
picture once for each round. `sato`, `frangi`, `meijering` and `hessian` make ten blurs along
one axis for each width. `thin` passes over the picture twice for each pixel it takes off, and
`medial_axis` sorts the pixels of the objects, both on one core. `hausdorff_distance` makes two
distance transforms, and `shannon_entropy` sorts a picture of floats. `adapted_rand_error` and
`variation_of_information` number the labels through a table and look up each run of pixels that
share both labels in a dictionary, on one core, so scattered labels take longer than whole areas.
`relabel_sequential` needs a dictionary for each pixel only when the largest label is more than
about four times the number of pixels. `local_maxima` looks at each pixel and its neighbours on
every core, and once more on one core at level stretches and at the picture's edge. `h_maxima`
costs what `reconstruction` does.

# Photutils' segmentation

`photutils.segmentation` finds the sources in an image by segmentation: every pixel above a
detection threshold is marked, and each connected group of marked pixels, large enough, becomes
one source with its own label. The result is a segmentation image, an image of whole numbers the
size of the data where 0 is the background and every other value is the label of the source the
pixel belongs to. It is Photutils-Baryon's port of Photutils 3.1.1's module of the same name
(roadmap 4.7.9). Every name and argument is Photutils'. `detect_threshold`, `detect_sources`,
`deblend_sources`, `SourceFinder`, `make_2dgaussian_kernel`, `SegmentationImage` and its
`Segment` objects, outlines and regions are built.

```python
from math import exp

from photutils.segmentation import SegmentationImage, detect_sources, detect_threshold


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((12, 16))
    for i in range(12):
        for j in range(16):
            a = (f64(j) - 4.2) * (f64(j) - 4.2) + (f64(i) - 3.7) * (f64(i) - 3.7)
            b = (f64(j) - 11.6) * (f64(j) - 11.6) + (f64(i) - 7.9) * (f64(i) - 7.9)
            c = (f64(j) - 0.4) * (f64(j) - 0.4) + (f64(i) - 10.8) * (f64(i) - 10.8)
            wave = 0.3 * f64((7 * i + 3 * j) % 5)
            image[i, j] = 1.0 + wave + 40.0 * exp(-a / 3.0) + 25.0 * exp(-b / 5.0)
            image[i, j] += 30.0 * exp(-c / 4.0)
    threshold = detect_threshold(image, 3.0)
    print(threshold[0, 0])
    found = detect_sources(image, threshold, 5)
    if found is None:
        return
    segm = found
    print(segm.data)
    print(segm.labels, segm.areas)
    segm.remove_border_labels(1, relabel=True)
    print(segm.labels, segm.areas, segm.background_area)
    print(segm.bbox[1].ixmin, segm.bbox[1].ixmax, segm.bbox[1].iymin, segm.bbox[1].iymax)
```

It prints what Photutils prints for the same image of three stars, one in a corner:

```text
6.592012794624477
[[0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0]
 [0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0]
 [0 0 0 1 1 1 1 0 0 0 0 0 0 0 0 0]
 [0 0 1 1 1 1 1 0 0 0 0 0 0 0 0 0]
 [0 0 1 1 1 1 1 0 0 0 0 0 0 0 0 0]
 [0 0 0 1 1 1 1 0 0 0 0 0 0 0 0 0]
 [0 0 0 0 1 1 0 0 0 0 2 2 2 2 0 0]
 [0 0 0 0 0 0 0 0 0 2 2 2 2 2 2 0]
 [0 0 0 0 0 0 0 0 0 2 2 2 2 2 2 0]
 [3 3 3 0 0 0 0 0 0 0 2 2 2 2 2 0]
 [3 3 3 3 0 0 0 0 0 0 2 2 2 2 0 0]
 [3 3 3 3 0 0 0 0 0 0 0 0 0 0 0 0]]
[1 2 3] [20 25 11]
[1 2] [20 25] 147
9 15 6 11
```

The threshold is the sky's mean plus three times its standard deviation, measured on the pixels
left after sigma clipping, so the stars do not raise it. Three groups of at least 5 pixels lie
above it; the one touching the image's edge is then removed, as a source cut by the edge would
be measured wrongly.

## Detecting sources

| Name | What it gives |
| --- | --- |
| `detect_threshold(data, n_sigma, *, background=None, error=None, mask=None, sigma_clip=SigmaClip(sigma=3.0, maxiters=10))` | The threshold image, `background + error * n_sigma` at every pixel. A background or error not given is the mean or the standard deviation of the pixels that survive `sigma_clip`, or of every finite unmasked pixel with `sigma_clip=None`. Masked and nonfinite pixels never count |
| `detect_threshold(data, n_sigma, *, background=image, error=image)` | The threshold image from a background image and a noise image, such as `Background2D`'s `background` and `background_rms` |
| `detect_sources(data, threshold, n_pixels, *, connectivity=8, mask=None)` | A `SegmentationImage` of every group of at least `n_pixels` connected pixels above `threshold`, a number or an image, labelled 1, 2, 3 and on in the order a row-by-row scan first meets them; None when there is none. Pixels connect through their 8 neighbours, or through their 4 edge neighbours with `connectivity=4`. Masked pixels and NaN are never part of a source |

`detect_threshold`'s clipped statistics are those of the values that survived every pass of
the clipping, as Photutils takes them from `AstroPy`'s `sigma_clip(..., masked=False)`. That set
can be smaller than the values inside the last pass's bounds, which can widen on a later pass,
so the mean is not that of `SigmaClip`'s output image, which marks only the values outside the
last bounds.

Both raise `ValueError` with Photutils' message for a mask of another shape than the image,
`detect_threshold` for a background or error image of another shape, and `detect_sources` for
`n_pixels` below 1, a connectivity other than 4 or 8, and a mask covering every pixel.

## Deblending

Two stars close together are detected as one source, since the pixels between them are above the
threshold too. `deblend_sources` splits such sources:

```text
deblend_sources(data, segmentation_image, n_pixels, *, labels=None, n_levels=32, contrast=0.001,
                contrast_method=None, mode="exponential", connectivity=8, relabel=True)
```

Each source in `labels`, or every source, with at least `2 * n_pixels` pixels is cut at
`n_levels` thresholds between its smallest and largest value. `mode` spaces them:
`"exponential"`, more thresholds near the faint end, for a source whose values are all above 0;
`"linear"`, evenly; or `"sinh"`, a hyperbolic sine, which bunches them at the faint end without
needing positive values. At each threshold the source falls into connected parts, and a part of
at least `n_pixels` pixels counts. Where the source splits into two or more such parts, they
become markers, and a watershed grows the markers back over the whole source, each pixel going to
the marker its brightest path leads to.

`contrast_method` decides which parts count. With `"basin"`, the default for None, a basin that
ends with less than `contrast` of the source's flux is merged away: its marker is dropped and the
watershed runs again. With `"saddle"`, a part counts only when its flux above its threshold is
more than `contrast` of the source's flux, which keeps a faint star on a bright one's wing that
the basin method would merge. A `contrast` of 1 leaves every source whole.

A source split into basins gives up its label to them: they are labelled after the image's
largest label, source after source in the order of `labels`. With `relabel`, every label is then
numbered 1, 2, 3 and on in increasing order, so the sources left whole come first. The result is
a new `SegmentationImage`; the input is not changed.

`connectivity` must be the one the sources were detected with: a source whose pixels touch only
through their corners cannot be flooded through edge neighbours alone, and `deblend_sources`
raises `ValueError` naming it. It also raises `ValueError` with Photutils' messages for an image
of another shape than the segmentation image, a segmentation image with no labels, `n_pixels` or
`n_levels` below 1, a `contrast` outside 0 to 1, an unknown `contrast_method` or `mode`, and a
label the image lacks.

Some sources fall back to another mode, as in Photutils, and one `DeblendWarning`, from
`photutils.utils`, says so for all of them: the exponential mode on a source with a
value of 0 or below takes the hyperbolic sine, and a source cut into more than 200
markers by the exponential or hyperbolic-sine mode is cut again linearly.

### The deblending record

The result remembers what deblending did, as Photutils' does:

| Member | What it is |
| --- | --- |
| `deblended_labels` | The labels sources were split into, each once, in increasing order; empty when nothing split |
| `parent_to_deblended_labels` | A `dict` from each input label that split to an array of its labels, in the order the sources were deblended |
| `deblended_label_to_parent` | A `dict` from each deblended label to the input label it came from |
| `flags` | Each label's flag bits, in the order of `labels`: 32 on every deblended label, 64 where the exponential mode fell back to the hyperbolic sine and 128 where too many markers made it cut again linearly, on the source's deblended labels or, when it stayed whole, on its own label. `decode_segmentation_flags` names them |
| `info` | A `dict` holding, only when there are some, the input labels of each fallback, under `"non_positive_min_labels"` and `"too_many_markers_labels"` |

The parents and the fallback labels are labels of the input image; the deblended labels and the
flags follow the result's own labels. Renumbering, merging, keeping or removing labels later
updates the record the way Photutils does: a deblended label that is removed leaves it, two
merged into one are listed once and their flags combine, and a parent with no label left is
dropped. A `SegmentationImage` made any other way has an empty record and flags of 0, and so
does `deblend_sources` with a `contrast` of 1, which splits nothing. `SourceCatalog` adds each
source's flags from the record to its own, so a catalog of a deblended image flags the sources
that were split.

```python
from photutils.segmentation import deblend_sources, detect_sources


def main() -> Raises[None, ValueError]:
    data: Array[f64, 2] = Array.zeros((9, 12))
    for i in range(9):
        for j in range(12):
            data[i, j] = 1.0 / (1.0 + (i - 4) ** 2 + (j - 3) ** 2)
            data[i, j] += 0.8 / (1.0 + (i - 4) ** 2 + (j - 8) ** 2)
    found = detect_sources(data, 0.1, 3)
    if found is not None:
        segm = deblend_sources(data, found, 3)
        print(segm.labels, segm.deblended_labels, segm.flags)
        print(segm.parent_to_deblended_labels)
```

The two stars become labels 1 and 2, both split from label 1 of the detection:

```text
[1 2] [1 2] [32 32]
{1: [1 2]}
```

### Detecting and deblending in one call

| Name | What it gives |
| --- | --- |
| `SourceFinder(n_pixels, *, connectivity=8, deblend=True, n_levels=32, contrast=0.001, contrast_method=None, mode="exponential", relabel=True)` | A finder: called as `finder(data, threshold, mask=None)`, with a threshold number or image, it runs `detect_sources` and then, with `deblend`, `deblend_sources` with its settings, and returns the segmentation image or None. `n_pixels` is one number for both, or a pair, the first for detecting and the second for deblending |
| `make_2dgaussian_kernel(fwhm, size, mode="oversample", oversampling=10)` | A circular Gaussian `Kernel2D` of full width at half maximum `fwhm` pixels, `size` pixels a side or `(rows, columns)`, both odd, summing to 1: each pixel the mean over an `oversampling` by `oversampling` grid, or with `mode="center"` the value at its centre, or with `"linear_interp"` the mean of its corners. Smoothing the image with it before detecting, `convolve(data, kernel)`, lifts faint stars above the noise |

`SourceFinder` raises the deblending settings' `ValueError`s when it is made, and those of
`detect_sources` and `deblend_sources` when it is called. `make_2dgaussian_kernel` raises
Photutils' `ValueError` for an even size or one not above 0.

### Photometry with neighbours masked

A segmentation image tells
[`AperturePhotometry`](photutils-aperture.md#masking-neighbouring-sources) which pixels belong
to which source, so a star's aperture can leave out its neighbour's light. Here a bright star
at column 10 has a fainter one 7 pixels away, inside a 6-pixel aperture's reach:

```python
from math import exp

from photutils.aperture import AperturePhotometry, CircularAperture
from photutils.segmentation import deblend_sources, detect_sources


def main() -> Raises[None, ValueError]:
    data: Array[f64, 2] = Array.zeros((20, 30))
    for i in range(20):
        for j in range(30):
            near = (f64(i) - 10.0) ** 2 + (f64(j) - 10.0) ** 2
            far = (f64(i) - 10.0) ** 2 + (f64(j) - 17.0) ** 2
            data[i, j] = 100.0 * exp(-near / 8.0) + 50.0 * exp(-far / 8.0)
    found = detect_sources(data, 1.0, 5)
    if found is not None:
        segm = deblend_sources(data, found, 5)
        positions: Array[f64, 2] = Array.zeros((1, 2))
        positions[0, 0] = 10.0
        positions[0, 1] = 10.0
        circle = CircularAperture(positions, 6.0)
        label = segm.data[10, 10]
        for how in ["none", "mask", "correct"]:
            phot = AperturePhotometry(
                data, circle, segmentation_image=segm, labels=[label], mask_method=how,
            )
            print(how, f"{phot.flux[0]:.3f}", phot.flags[0])
```

It prints, as Photutils does:

```text
none 2805.841 0
mask 2588.294 64
correct 2609.376 64
```

`"mask"` leaves out the neighbour's pixels, and `"correct"` reads each of them from the pixel
mirrored across the aperture's centre, which is the bright star's own light. Both set the
`neighbor_pixels` flag, 64. `"source_only"` keeps only the star's own pixels, and
`"background_only"`, for a sky annulus, only pixels of no source.

## `SegmentationImage`

`SegmentationImage(data)` holds an image of labels, which may be any nonnegative whole numbers,
in any order and with gaps. It measures every label's area and bounding box when it is made and
after every edit, so reading them costs nothing. It raises `ValueError` with Photutils' message
for a negative label.

| Member | What it is |
| --- | --- |
| `data`, `shape` | A copy of the labels, and their rows and columns |
| `labels`, `n_labels`, `max_label` | The labels in increasing order, how many, and the largest, 0 with none |
| `areas`, `background_area` | Each label's pixel count, in the order of `labels`, and the background's |
| `slices`, `bbox` | Where each label lies: an `ObjectSlice` of rows and columns from `ndimage`, and a `BoundingBox` |
| `is_consecutive`, `missing_labels` | Whether the labels are 1, 2, 3 and on with no gap, and the numbers below `max_label` that are not labels |
| `get_index(label)`, `get_indices(labels)` | Where a label sits in `labels` |
| `get_area(label)`, `get_areas(labels)` | A label's area |
| `get_label_mapping(other, *, labels=None)` | A `dict` from each label, or each of `labels`, to the labels `other` has on its pixels, in increasing order, with 0 for background: which sources of one detection became which of another. `ValueError` for images of different shapes |
| `check_label(label)`, `check_labels(labels)` | Raise `ValueError` naming every label the image lacks |
| `copy()` | An independent copy |
| `reassign_label(label, new_label, relabel=False)`, `reassign_labels(labels, new_label, relabel=False)` | Give the pixels of each label `new_label`: an existing label merges the sources, 0 removes them. With `relabel`, the labels left are then numbered 1, 2, 3 and on in order |
| `relabel_consecutive(start_label=1)` | Number the labels `start_label` and on, keeping their order |
| `keep_label(label, relabel=False)`, `keep_labels(labels, relabel=False)` | Remove every other label |
| `remove_label(label, relabel=False)`, `remove_labels(labels, relabel=False)` | Remove these labels |
| `remove_border_labels(border, partial_overlap=True, relabel=False)` | Remove each label with a pixel within `border` of the edge, or with `partial_overlap=False` only those wholly inside that border |
| `remove_masked_labels(mask, partial_overlap=True, relabel=False)` | Remove each label with a pixel under `mask`, or only those wholly under it |
| `make_source_mask()`, `make_source_mask(size=s)`, `make_source_mask(size=(rows, columns))`, `make_source_mask(footprint=f)` | True on every labelled pixel, or on every pixel a box of that size, or the footprint reflected, centred on it covers a labelled pixel. `f` is a mask, or whole numbers whose nonzero ones count, such as `circular_footprint(5)` |

The edits raise `ValueError` with Photutils' messages: for a label the image lacks, naming
every one once and in order (`labels [4, 8] are invalid`), a negative `new_label`, a
`start_label` below 1, a mask of another shape, a `border` below 1 or not smaller than half
the image along either axis, and a mask size below 1 or an empty footprint.

### Segments and outlines

Each label can be had as a `Segment`, its region of the image on its own, and as an `Outline`,
the polygon around its pixels:

| Member | What it is |
| --- | --- |
| `segments`, `get_segment(label)`, `get_segments(labels)` | A `Segment` for every label, in the order of `labels`, or for the labels given |
| `polygons`, `get_polygon(label)`, `get_polygons(labels)` | The `Outline` of every label, or of the labels given |
| `to_regions()`, `get_region(label)`, `get_regions(labels)` | The [`Regions`](regions.md) round every label, round one, or a list of those of several. Each piece of a label is one polygon, without its holes, whose text is the label. `settings={"color": "red"}` gives them all DS9's settings |
| `segment.label`, `segment.area`, `segment.slices`, `segment.bbox` | The label, its pixel count, and where it lies as an `ObjectSlice` and a `BoundingBox` |
| `segment.data`, `segment.mask` | The labels inside the bounding box with every other label set to 0, and True outside the segment |
| `segment.make_cutout(data)` | A copy of `data` inside the bounding box |
| `segment.polygon` | The segment's `Outline` |
| `outline.n_pieces`, `outline.area`, `outline.bounds` | How many pieces the label has, its area in pixels, and `(x_min, y_min, x_max, y_max)` |
| `outline.exterior(k)`, `outline.interiors(k)` | The outer ring of piece `k`, and the rings of its holes |
| `outline.rings`, `outline.pieces`, `outline.holes` | Every ring, the piece each belongs to, and whether it goes round a hole |

A ring is an array with a row of `x` and `y` for each vertex, the first repeated at the end, in
pixel coordinates: pixel `(x, y)` covers `x - 0.5` to `x + 0.5`. It follows the pixel edges and
lists only the corners where it turns. Pixels touching at a corner belong to the same piece, as
in Photutils, which takes its polygons from GDAL with 8-connected pixels, so a ring can pass
through such a corner twice. The rings are GDAL's, vertex for vertex: an outer ring starts at
the top-left corner of the piece's first pixel and runs down its left side, and a hole's starts
at the top-left corner of the hole's first pixel and runs right. `get_segment`,
`get_segments`, `get_polygon` and `get_polygons` raise Photutils' `ValueError` for a label the
image lacks, `make_cutout` for data of another shape, and `exterior` and `interiors` for a piece
the outline lacks.

```python
from photutils.segmentation import SegmentationImage


def main() -> Raises[None, ValueError]:
    labels: Array[int, 2] = Array.zeros((4, 5), dtype=int)
    for i in range(3):
        for j in range(3):
            labels[i, j] = 1
    labels[1, 1] = 0
    labels[3, 4] = 2
    segm = SegmentationImage(labels)
    outline = segm.get_polygon(1)
    print(outline.n_pieces, outline.area, outline.bounds)
    print(outline.exterior(0))
    print(outline.interiors(0)[0])
    print(segm.get_segment(1).data)
```

Label 1 is a square with a hole, so its outline is one piece with one hole:

```text
1 8.0 (-0.5, -0.5, 2.5, 2.5)
[[-0.5 -0.5]
 [-0.5  2.5]
 [ 2.5  2.5]
 [ 2.5 -0.5]
 [-0.5 -0.5]]
[[0.5 0.5]
 [1.5 0.5]
 [1.5 1.5]
 [0.5 1.5]
 [0.5 0.5]]
[[1 1 1]
 [1 0 1]
 [1 1 1]]
```

### Drawing segments

`to_patches`, `get_patch(label)`, `get_patches(labels)` and `plot_patches(ax)` give each
label's outline as a `byplot` patch, every ring of the label in one patch, and `plot_patches`
also draws them on `ax`, every label's or those of `labels=[...]`. Each takes `origin=(x, y)`
and `scale`, which place a vertex `v` at `scale * (v + 0.5) - 0.5 - origin`, for an image shown
`scale` times larger with its corner at `origin`, and the patch's `edgecolor`, `facecolor`,
`lw` and `alpha`: unfilled with a white edge 1 point wide by default, as Photutils draws them.
`facecolor="none"` leaves a patch unfilled; a filled patch leaves its holes empty.

`make_cmap(background_color="#000000ff", rng=None)` gives a table of `max_label + 1` random
colours, rows of red, green, blue and alpha, so that label `n` is shown in row `n`; the first
row, the background's, is `background_color`, or the random colour with None. `cmap` is
`make_cmap(rng=0)`, until `reset_cmap(rng=None)` draws other colours, which it keeps until the
labels are edited. All are None for an image with no labels. `make_cmap` raises `ValueError`
with matplotlib's message for a colour that is not one.

`imshow(ax, *, cmap=None, alpha=1.0)` draws the labels on `ax` with row 0 at the bottom, each in its
row of `cmap`: the image's own colours, another table, or the name of a `byplot` colormap.
`imshow_map(ax, *, cmap=None, alpha=1.0, max_labels=25)` suits a few labels with numbers far apart.
It numbers the values 0, 1, 2 and on, draws those, and adds a colorbar that names each label. It
gives the colorbar's ticks and labels, or None when there are more than `max_labels` labels or
none at all, which get no colorbar.

```python
import byplot as plt
from photutils.segmentation import SegmentationImage


def main() -> Raises[None, OSError | ValueError]:
    labels: Array[int, 2] = Array.zeros((6, 6), dtype=int)
    for i in range(6):
        for j in range(6):
            labels[i, j] = 1 + (i // 3) * 2 + j // 3
    segm = SegmentationImage(labels)
    ax = plt.axes()
    bar = segm.imshow_map(ax)
    if bar is not None:
        print(bar[1])
    drawn = segm.plot_patches(ax, edgecolor="w", lw=2.0)
    ax.savefig("segments.png")
    print(len(drawn), drawn[0].x)
```

```text
[1 2 3 4]
4 [-0.5 -0.5  2.5  2.5 -0.5]
```

### Cost

`detect_threshold` reads the image's finite pixels about four times per clipping pass, on every core
from 262,144 pixels on: 2048 by 2048 take 60 ms on four cores. `detect_sources` reads the image once
to mark the pixels, on every core, and once to gather them into sources, measuring each as it grows.
Each `SegmentationImage` edit rewrites the image in place, on every core, and measures it once more,
as making one from an array does: labels no larger than the image's pixel count are measured on
every core, a run of equal labels at a time, in tables indexed by label, larger ones by sorting the
labelled pixels. `SegmentationImage(data).areas` of 2048 by 2048 pixels with 1200 sources takes 18
ms on one core and 5 on four, a copy of `data` included (Photutils 19). `make_source_mask` with a
box or a footprint passes over the image, then takes a step for each stretch of labelled pixels in a
row with each row of the footprint: 2000 by 2000 pixels, 2% of them labelled, take 13 ms on one core
with a disc of radius 10, where Photutils takes 200.

`deblend_sources` works on each source's bounding box alone, several sources at once on as many
cores. Cutting a source of `n` pixels
into levels costs a binary search per pixel; building its tree of parts adds the pixels one
level at a time with a union-find, nearly `n` steps in all; and the watershed keeps the
pixels in a binary heap, `n log n`. The basin method then floods the pixels of each marker it drops
again, from the pixels around them alone, so many faint parts cost little more than a few: a crowded
field of 540 by 540 pixels that is one source, split into 531, takes 0.15 s on one core of a 2.3 GHz
Xeon, where Photutils takes 17 s. Where pixels around a dropped part are equal and belong to
different parts, as in an image of small whole numbers, the order Photutils' heap gives them can
decide the result, and the whole source is flooded again.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.segmentation import detect_sources` | The same | None |
| `detect_threshold(data, 2.0, mask=mask)` | The same | None: the same threshold, to the bit |
| `detect_threshold(data, 2.0, background=0.5, error=bkg.background_rms)` | `background=` an image of 0.5 | `background` and `error` are both numbers or both images |
| `detect_threshold(..., mask=)` of another shape | `ValueError` | Photutils raises NumPy's `MaskError` |
| `detect_sources(data, threshold, 5, connectivity=4)` | The same | None: the same labels, to the pixel; images only, not cubes |
| `detect_sources(...)` of a threshold image of another shape | `ValueError` | NumPy broadcasts a threshold of a shape it can, Baryon takes the image's shape alone |
| `segm.remove_labels(labels=[3, 5])` | The same | Labels are a list; a single label goes to the singular method, `remove_label(3)` |
| `make_2dgaussian_kernel(3.0, 5, mode="integrate")` | The same | None, to the last bit |
| `SourceFinder(5, n_threads=4)` | `SourceFinder(5)` | One thread |
| `deblend_sources(data, segm, 5, n_threads=4)` | `deblend_sources(data, segm, 5)` | One thread; `n_threads` is not taken, and the result does not depend on it |
| `segm.parent_to_deblended_labels[1]` | The same | The values are integer arrays of Baryon's `int` |
| `segm.info["non_positive_min_labels"]` | The same | `info` holds the fallback labels alone, as `dict[str, Array[int, 1]]` |
| `segm.data = new_labels` | `SegmentationImage(new_labels)` | The labels are read-only; make a new image |
| `segm.get_label_mapping(other, labels=1)` | `segm.get_label_mapping(other, labels=[1])` | Always a list |
| `segm.slices` | A list of `ObjectSlice` | Photutils gives pairs of Python slices |
| `segm.polygons[0]`, a Shapely `Polygon` or `MultiPolygon` | An `Outline` | The same rings, vertex for vertex, read with `exterior(k)` and `interiors(k)`; a label in several pieces lists them in the order of their first pixel, where GDAL gives them in the order its sweep finishes them |
| `segment.data_masked`, `segment.make_cutout(data, masked_array=True)` | `segment.data` or `segment.make_cutout(data)`, with `segment.mask` | Baryon has no masked arrays; the mask is True outside the segment |
| `segment.make_cutout(data)` | The same | A copy, where Photutils gives a view |
| `segm.plot_patches(ax=ax, edgecolor="white", lw=2)` | `segm.plot_patches(ax, edgecolor="w", lw=2.0)` | `ax` is needed, as `byplot` has no current axes; the patch takes `edgecolor`, `facecolor`, `lw` and `alpha`, colours by `byplot`'s names |
| `segm.to_patches()`, `segm.get_patch(1)` | `byplot` patches | The same vertices; the rings of a label in several pieces in the order of their first pixel |
| `segm.imshow(ax=ax)`, `im, cbar_info = segm.imshow_map(ax=ax)` | `segm.imshow(ax)`, `bar = segm.imshow_map(ax)` | `ax` is needed; `bar` is the ticks and labels alone, as `byplot` has no image or colorbar objects; no `cbar_labelsize`, `figsize` or `dpi`, and one `alpha` for the whole image |
| `segm.cmap`, `segm.make_cmap(rng=0)` | A table of RGBA rows | `byplot`'s `imshow` takes the table as `cmap`; a seed gives Photutils' colours |
| `segm[10:50, 20:80]` | The same | A `ValueError` when no pixel is left; `segm[0]` is a compile error, and Photutils' `TypeError` |
| `segm.to_regions(edgecolor="red")` | `segm.to_regions(settings={"color": "red"})` | DS9's settings, not matplotlib's; the label is `region.text`, where Photutils has `region.meta["label"]` |
| `segm.to_regions(group=True)` | `segm.get_regions(labels)` | A list with the `Regions` of each label, one or several long, where Photutils gives a lone region for a label in one piece |
| `NoDetectionsWarning`, `AstropyUserWarning`, `DeblendWarning` | The same | Given as in Photutils: no source found, a negative threshold, `relabel_consecutive` of an image with no labels, a deblending mode that fell back |
| `Quantity` data | Not taken | Plain numbers |

[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and
what Baryon has for it.

## Validation

`crates/driver/tests/build/segmentation.rs` checks the module against 160 cases that
`tests/fixtures/segmentation/record.py` recorded with Photutils 3.1.1, on images of 4 to 20 pixels a
side with one to six stars on a noisy sky, some with NaN or infinite pixels and some masked: 40
thresholds with Photutils' clipper, no clipper or clippers of other settings, some with a background
or error given; 50 detections with a threshold number or a sloping threshold image, 1 to 8 pixels
and either connectivity; and 70 edits of segmentation images whose labels are renumbered at random,
up to 1000, ten of each kind of edit. Every threshold has Photutils' bits, and every segmentation
image, with its labels, areas, slices and missing labels, and every source mask is Photutils'. A
second test checks `deblend_sources` against 82 more recorded cases: blended stars, 8 to 40 pixels a
side, on skies above and below 0, some with NaN pixels, deblended at 1 to 40 levels in every mode
with either contrast method and contrasts from 0 to 1, for every label or some, relabelled or not,
and two images of noise that fall back to the linear mode; every result is Photutils', label for
label, and so is its deblending record, its deblended labels, both maps, its flags and its `info`,
as made and again after two of its labels are merged. A third test checks 20 kernels of
`make_2dgaussian_kernel` in every mode, each to the last bit, and 20 calls of `SourceFinder` on
blended stars with and without deblending, masks and either connectivity, each Photutils' label for
label. A fourth test checks `AperturePhotometry`'s segmentation masking against 80 recorded calls,
sixteen of each `mask_method`, on deblended blends with NaN pixels, four aperture shapes, every
pixel method, some masks and error images: every flux, error and area has Photutils' bits and every
flag is Photutils'. A fifth test checks every error message, and the page's four examples run and
print what the page shows. `tests/build/segments.rs` checks `Segment` and the outlines against 120
label images Photutils 3.1.1 recorded with rasterio 1.5.2 (GDAL 3.12.2) and Shapely 2.2.0: random
labels on every pixel, which make holes, pixels touching at a corner and labels in many pieces,
drawn rectangles and rings with islands in their holes, and labels up to 100000. Every area, box and
cutout is Photutils', and every ring of `get_polygon` and of `polygons` is vertex for vertex, and
every patch's vertices are Photutils' to the last bit; only the order of a label's pieces is sorted.
`tests/build/segment_regions.rs` checks the regions of a label image with holes, several pieces and
pixels that touch at a corner against Photutils' with `regions` 0.13.
`tests/build/segment_images.rs` checks `imshow` and `imshow_map` against 36 drawings Photutils 3.1.1
made with matplotlib 3.11.2, in tables of colours and a named colormap at six opacities: every pixel
has matplotlib's bytes, and every colorbar has Photutils' ticks and labels.

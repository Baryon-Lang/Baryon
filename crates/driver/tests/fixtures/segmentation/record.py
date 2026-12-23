"""Record Photutils 3.1.1's source segmentation, and its segmentation-masked photometry, for the
tests of `photutils.segmentation` (roadmap 4.7.9).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with Photutils 3.1.1, AstroPy 8.0.3 and NumPy 2.5.5 installed. The variable turns off
NumPy's AVX-512 code, whose `exp` can round the last bit differently from the C library's, so
the images are the same on any processor; the script checks that it is off. It writes
`segmentation.txt` beside itself: 160 cases on random images of one to six Gaussian sources on
a noisy background, rounded to 0.001, some with NaN or infinite pixels and some with a mask, 4
to 20 pixels a side.

- 40 `threshold` cases: `detect_threshold` with `n_sigma` from 0.5 to 4, with Photutils'
  default clipper, no clipper, or a clipper of other settings, and sometimes a background or an
  error given as a number.
- 50 `sources` cases: `detect_sources` with a threshold as a number or a sloping image,
  `n_pixels` from 1 to 8, connectivity 4 or 8, and sometimes a mask.
- 70 `edit` cases: a `SegmentationImage` made from `detect_sources`'s labels renumbered at
  random, 6 to 16 pixels a side, sometimes with labels up to 1000, more than the image has
  pixels, then one edit, ten of each: `reassign_labels`, `relabel_consecutive`, `keep_labels`,
  `remove_labels`, `remove_border_labels`, `remove_masked_labels` and `make_source_mask` (in
  turn without a size, with one size, with a pair of sizes, and with a footprint).

Per case five lines: `kind rows columns`; the image in row order (floats for `threshold` and
`sources`, labels for `edit`); the mask, `0` or `1` per pixel, or `None`; the settings; and the
result. Settings: for `threshold`, `n_sigma clip background error` with `clip` one of `default`,
`none` or `sigma,maxiters,cenfunc,stdfunc` and a missing background or error `None`; for
`sources`, `threshold n_pixels connectivity` with `threshold` a number or `slope:a,b,c` for the
image `a + b * row + c * column`; for `edit`, the edit's name and its arguments. Results: a
threshold as one float (every case gives one value everywhere); a segmentation image as
`summary`, below; a source mask as `0` or `1` per pixel. A summary is `None` or the fields
`data | labels | areas | bounds | missing | consecutive background_area max_label`, bounds four
per label: first row, row stop, first column, column stop.

It also writes `deblend.txt`: 82 `deblend` cases of `deblend_sources`. 80 are random images, 8
to 40 pixels a side, of two to eight overlapping Gaussian sources, some faint, on a sky above or
below 0, with NaN pixels in one of ten, detected with connectivity 4 or 8 and 1 to 8 pixels, then
deblended with the same connectivity and pixels at 1 to 40 levels, a contrast from 0 to 1, either
contrast method, every mode, relabelled or not, and in one of four for half the labels in a random
order. The last two are 50 by 50 images of noise labelled as one source, cut into more than 200
markers, so the exponential and hyperbolic-sine modes fall back to the linear one. Per case
seven lines: `deblend rows columns`; the image; the segmentation image's labels; the settings
`n_pixels n_levels contrast contrast_method mode connectivity relabel labels`, the labels
separated by commas or `None`; the summary of the result; its deblending record, as `record`
below; and the record after `reassign_labels` merges its second-largest label into its largest,
relabelling, or `None` for a result with fewer than two labels. A record is
`deblended | parents | children | flags | non_positive_min | too_many_markers`: the deblended
labels; each parent and its children, as `parent:child,child` separated by spaces, in Photutils'
order; each child and its parent the same way; the flags of every label; and the input labels
of each fallback in `info`, empty when it has none.

And it writes `finder.txt`: 20 `kernel` cases of `make_2dgaussian_kernel` with a full width at
half maximum from 0.5 to 6 pixels, odd sizes from 1 to 11 each way, every mode it takes and an
oversampling from 1 to 14, settings `fwhm mode oversampling` and the kernel in row order; and 20
`finder` cases of `SourceFinder` on images like the deblending ones, with pixels from 1 to 8 for
detecting and deblending, deblending on or off, either connectivity and a mask in three of ten,
settings `threshold detect_pixels deblend_pixels deblend connectivity` and the summary. Lines
a case does not use hold `None`.

And it writes `masking.txt`: 80 `masking` cases of `AperturePhotometry` with segmentation
masking, sixteen of each `mask_method`, on blends like the deblending ones, detected with 2
pixels and deblended. One to six positions each, seven in ten on a source's pixel moved up to
half a pixel and labelled with it, the rest anywhere, some partly off the image, labelled 0 or
with a source; circles, rings, ellipses or rectangles of 1 to 10 pixels at angles in radians;
every pixel method; a mask in three cases of ten; an error image `0.05 + 0.01 * row + 0.002 *
column` in six of ten; and for `background_only` no labels in half the cases. Per case six
lines: `masking rows columns`; the image; the segmentation image's labels; the mask; the
settings `shape size size size method subpixels mask_method labels error positions`, labels
separated by commas or `None`, error `0` or `1` and positions `x,y` separated by semicolons; and
`flux flux_err area flags` for each position.

Every float is written with `repr`, so it reads back to the same bits.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import os
import warnings
from pathlib import Path

import numpy as np
import photutils
from astropy.stats import SigmaClip
from photutils.aperture import (AperturePhotometry, CircularAnnulus, CircularAperture,
                                EllipticalAperture, RectangularAperture)
from photutils.segmentation import (SegmentationImage, SourceFinder, deblend_sources,
                                    detect_sources, detect_threshold, make_2dgaussian_kernel)

HERE = Path(__file__).parent


def ints(values):
    """The whole numbers of `values`, in C order."""
    return " ".join(str(int(v)) for v in np.ravel(values))


def summary(segm):
    """The one-line summary of a segmentation image, or `None`."""
    if segm is None:
        return "None"
    bounds = []
    for slc in segm.slices:
        bounds += [slc[0].start, slc[0].stop, slc[1].start, slc[1].stop]
    return " | ".join([
        ints(segm.data), ints(segm.labels), ints(segm.areas), ints(bounds),
        ints(segm.missing_labels),
        f"{int(segm.is_consecutive)} {int(segm.background_area)} {int(segm.max_label)}",
    ])


def image(rng, low=4, high=21):
    """A random image of one to six Gaussian sources on a noisy background, and a mask or
    None."""
    rows = int(rng.integers(low, high))
    columns = int(rng.integers(low, high))
    y, x = np.mgrid[0:rows, 0:columns]
    data = rng.normal(rng.uniform(-1, 3), rng.uniform(0.1, 1), (rows, columns))
    for _ in range(int(rng.integers(1, 7))):
        x0 = rng.uniform(-2, columns + 1)
        y0 = rng.uniform(-2, rows + 1)
        sigma = rng.uniform(0.5, 3)
        flux = rng.uniform(5, 100)
        data = data + flux * np.exp(-((x - x0) ** 2 + (y - y0) ** 2) / (2 * sigma * sigma))
    data = np.round(data, 3)
    if rng.random() < 0.2:
        for _ in range(int(rng.integers(1, 4))):
            data[rng.integers(rows), rng.integers(columns)] = rng.choice([np.nan, np.inf])
    mask = None
    if rng.random() < 0.3:
        mask = rng.random((rows, columns)) < 0.1
    return data, mask


def mask_text(mask):
    """A mask as `0` and `1` per pixel, or `None`."""
    return "None" if mask is None else ints(mask)


def threshold_case(rng):
    """One `threshold` case's five lines."""
    data, mask = image(rng)
    n_sigma = round(float(rng.uniform(0.5, 4)), 2)
    choice = rng.integers(3)
    kwargs = {}
    clip = "default"
    if choice == 1:
        clip = "none"
        kwargs["sigma_clip"] = None
    elif choice == 2:
        sigma = round(float(rng.uniform(1.5, 3.5)), 2)
        maxiters = int(rng.integers(1, 12))
        cenfunc = str(rng.choice(["median", "mean"]))
        stdfunc = str(rng.choice(["std", "mad_std"]))
        clip = f"{sigma},{maxiters},{cenfunc},{stdfunc}"
        kwargs["sigma_clip"] = SigmaClip(sigma=sigma, maxiters=maxiters, cenfunc=cenfunc,
                                         stdfunc=stdfunc)
    background = None
    error = None
    if rng.random() < 0.2:
        background = round(float(rng.uniform(-1, 2)), 3)
    if rng.random() < 0.2:
        error = round(float(rng.uniform(0.1, 2)), 3)
    threshold = detect_threshold(data, n_sigma, background=background, error=error, mask=mask,
                                 **kwargs)
    assert np.all(threshold == threshold.flat[0]) or np.all(np.isnan(threshold))
    rows, columns = data.shape
    return [f"threshold {rows} {columns}", " ".join(repr(float(v)) for v in data.ravel()),
            mask_text(mask), f"{n_sigma} {clip} {background} {error}",
            repr(float(threshold.flat[0]))]


def sources_case(rng):
    """One `sources` case's five lines."""
    data, mask = image(rng)
    rows, columns = data.shape
    level = float(np.nanmedian(data[np.isfinite(data)])) + round(float(rng.uniform(0, 3)), 3)
    level = round(level, 3)
    text = repr(level)
    threshold = level
    if rng.random() < 0.3:
        a = level
        b = round(float(rng.uniform(-0.2, 0.2)), 3)
        c = round(float(rng.uniform(-0.2, 0.2)), 3)
        y, x = np.mgrid[0:rows, 0:columns]
        threshold = a + b * y + c * x
        text = f"slope:{a!r},{b!r},{c!r}"
    n_pixels = int(rng.integers(1, 9))
    connectivity = int(rng.choice([4, 8]))
    segm = detect_sources(data, threshold, n_pixels, connectivity=connectivity, mask=mask)
    return [f"sources {rows} {columns}", " ".join(repr(float(v)) for v in data.ravel()),
            mask_text(mask), f"{text} {n_pixels} {connectivity}", summary(segm)]


def labels_image(rng):
    """A random segmentation image: `detect_sources`'s labels renumbered at random."""
    while True:
        data, _ = image(rng, 6, 17)
        finite = data[np.isfinite(data)]
        segm = detect_sources(data, float(np.median(finite)), int(rng.integers(1, 4)))
        if segm is not None or rng.random() < 0.05:
            break
    if segm is None:
        return np.zeros(data.shape, dtype=int)
    labels = segm.data.astype(np.int64)
    n = segm.n_labels
    if rng.random() < 0.5:
        top = 3 * n + 2
        if rng.random() < 0.3:
            top = 1000
        new = rng.choice(np.arange(1, top), size=n, replace=False)
        table = np.concatenate([[0], new])
        labels = table[labels]
    return labels


def some(rng, labels):
    """A random nonempty choice of `labels`, in random order."""
    count = int(rng.integers(1, len(labels) + 1))
    return [int(v) for v in rng.choice(labels, size=count, replace=False)]


def edit_case(rng, kind, form):
    """One `edit` case's five lines: the edit `kind`, or `relabel` for an image with no
    labels where `kind` needs one, and for `mask` the form of `make_source_mask` from 0 to 3."""
    labels = labels_image(rng)
    segm = SegmentationImage(labels)
    rows, columns = labels.shape
    present = segm.labels
    relabel = bool(rng.random() < 0.5)
    mask = None
    if len(present) == 0 and kind in ("reassign", "keep", "remove"):
        kind = "relabel"
    result = None
    if kind == "reassign":
        chosen = some(rng, present)
        new = int(rng.choice([0, int(rng.choice(present)), int(rng.integers(1, 50))]))
        settings = f"reassign {','.join(map(str, chosen))} {new} {int(relabel)}"
        segm.reassign_labels(chosen, new, relabel=relabel)
    elif kind == "relabel":
        start = int(rng.integers(1, 6))
        settings = f"relabel {start}"
        segm.relabel_consecutive(start)
    elif kind == "keep":
        chosen = some(rng, present)
        settings = f"keep {','.join(map(str, chosen))} {int(relabel)}"
        segm.keep_labels(chosen, relabel=relabel)
    elif kind == "remove":
        chosen = some(rng, present)
        settings = f"remove {','.join(map(str, chosen))} {int(relabel)}"
        segm.remove_labels(chosen, relabel=relabel)
    elif kind == "border":
        width = int(rng.integers(1, (min(rows, columns) - 1) // 2 + 1))
        partial = bool(rng.random() < 0.5)
        settings = f"border {width} {int(partial)} {int(relabel)}"
        segm.remove_border_labels(width, partial_overlap=partial, relabel=relabel)
    elif kind == "masked":
        mask = rng.random((rows, columns)) < rng.uniform(0.05, 0.6)
        partial = bool(rng.random() < 0.5)
        settings = f"masked {int(partial)} {int(relabel)}"
        segm.remove_masked_labels(mask, partial_overlap=partial, relabel=relabel)
    else:
        if form == 0:
            settings = "mask none"
            result = segm.make_source_mask()
        elif form == 1:
            size = int(rng.integers(1, 7))
            settings = f"mask size {size}"
            result = segm.make_source_mask(size=size)
        elif form == 2:
            pair = (int(rng.integers(1, 6)), int(rng.integers(1, 6)))
            settings = f"mask pair {pair[0]} {pair[1]}"
            result = segm.make_source_mask(size=pair)
        else:
            shape = (int(rng.integers(1, 6)), int(rng.integers(1, 6)))
            footprint = rng.random(shape) < 0.6
            settings = f"mask footprint {shape[0]} {shape[1]} {ints(footprint)}"
            result = segm.make_source_mask(footprint=footprint)
    out = summary(segm) if result is None else ints(result)
    return [f"edit {rows} {columns}", ints(labels), mask_text(mask), settings, out]


def record(segm):
    """The one-line deblending record of a segmentation image."""
    parents = " ".join(f"{p}:" + ",".join(str(int(c)) for c in children)
                       for p, children in segm.parent_to_deblended_labels.items())
    children = " ".join(f"{int(c)}:{int(p)}"
                        for c, p in segm.deblended_label_to_parent.items())
    info = [ints(segm.info.get(key, [])) for key in
            ("non_positive_min_labels", "too_many_markers_labels")]
    return " | ".join([ints(segm.deblended_labels), parents, children, ints(segm.flags), *info])


def edited(segm):
    """The record after merging the second-largest label into the largest, relabelling."""
    if segm.n_labels < 2:
        return "None"
    segm = segm.copy()
    segm.reassign_labels([int(segm.labels[-2])], int(segm.labels[-1]), relabel=True)
    return record(segm)


def blend(rng):
    """A random image of two to eight overlapping Gaussian sources, some faint, on a sky that
    is sometimes below 0, with NaN pixels in one image of ten, and the threshold that finds
    them."""
    rows = int(rng.integers(8, 41))
    columns = int(rng.integers(8, 41))
    y, x = np.mgrid[0:rows, 0:columns]
    sky = float(rng.choice([rng.uniform(0.5, 3), rng.uniform(-3, -0.5)]))
    data = rng.normal(sky, rng.uniform(0.01, 0.5), (rows, columns))
    for _ in range(int(rng.integers(2, 9))):
        x0 = rng.uniform(0, columns)
        y0 = rng.uniform(0, rows)
        sigma = rng.uniform(0.8, 4)
        flux = rng.uniform(1, 80)
        data = data + flux * np.exp(-((x - x0) ** 2 + (y - y0) ** 2) / (2 * sigma * sigma))
    data = np.round(data, 3)
    if rng.random() < 0.1:
        for _ in range(int(rng.integers(1, 4))):
            data[rng.integers(rows), rng.integers(columns)] = np.nan
    return data, round(sky + float(rng.uniform(0.5, 3)), 3)


def deblend_case(rng):
    """One `deblend` case's five lines."""
    while True:
        data, threshold = blend(rng)
        connectivity = int(rng.choice([4, 8]))
        n_pixels = int(rng.integers(1, 9))
        segm = detect_sources(data, threshold, n_pixels, connectivity=connectivity)
        if segm is not None:
            break
    n_levels = int(rng.choice([1, 2, 5, 16, 32, 32, 40]))
    contrast = float(rng.choice([0.0, 0.001, 0.001, 0.005, 0.02, 0.1, 0.3, 1.0]))
    method = str(rng.choice(["basin", "basin", "saddle"]))
    mode = str(rng.choice(["exponential", "exponential", "linear", "sinh"]))
    relabel = bool(rng.random() < 0.8)
    labels = None
    text = "None"
    if rng.random() < 0.25:
        labels = [int(v) for v in rng.permutation(segm.labels)[:max(1, segm.n_labels // 2)]]
        text = ",".join(map(str, labels))
    result = deblend_sources(data, segm, n_pixels, labels=labels, n_levels=n_levels,
                             contrast=contrast, contrast_method=method, mode=mode,
                             connectivity=connectivity, relabel=relabel)
    rows, columns = data.shape
    settings = (f"{n_pixels} {n_levels} {contrast!r} {method} {mode} {connectivity} "
                f"{int(relabel)} {text}")
    return [f"deblend {rows} {columns}", " ".join(repr(float(v)) for v in data.ravel()),
            ints(segm.data), settings, summary(result), record(result), edited(result)]


def noise_case(rng, mode, contrast):
    """One `deblend` case of a 50 by 50 image of noise labelled as one source, cut at 40
    levels into more than 200 markers, so `mode` falls back to the linear mode."""
    data = np.round(rng.normal(5, 1, (50, 50)), 3)
    segm = SegmentationImage(np.ones((50, 50), dtype=int))
    result = deblend_sources(data, segm, 1, n_levels=40, contrast=contrast, mode=mode)
    assert "too_many_markers_labels" in result.info
    return ["deblend 50 50", " ".join(repr(float(v)) for v in data.ravel()), ints(segm.data),
            f"1 40 {contrast!r} basin {mode} 8 1 None", summary(result), record(result),
            edited(result)]


def kernel_case(rng):
    """One `kernel` case's five lines."""
    fwhm = round(float(rng.uniform(0.5, 6)), 2)
    size = (int(rng.choice([1, 3, 5, 7, 9, 11])), int(rng.choice([1, 3, 5, 7, 9, 11])))
    mode = str(rng.choice(["oversample", "center", "linear_interp"]))
    oversampling = int(rng.integers(1, 15))
    kernel = make_2dgaussian_kernel(fwhm, size, mode=mode, oversampling=oversampling)
    return [f"kernel {size[0]} {size[1]}", "None", "None", f"{fwhm!r} {mode} {oversampling}",
            " ".join(repr(float(v)) for v in kernel.array.ravel())]


def finder_case(rng):
    """One `finder` case's five lines."""
    data, threshold = blend(rng)
    pixels = (int(rng.integers(1, 9)), int(rng.integers(1, 9)))
    deblend = bool(rng.random() < 0.8)
    connectivity = int(rng.choice([4, 8]))
    finder = SourceFinder(pixels, connectivity=connectivity, deblend=deblend)
    mask = None
    if rng.random() < 0.3:
        mask = rng.random(data.shape) < 0.05
    rows, columns = data.shape
    return [f"finder {rows} {columns}", " ".join(repr(float(v)) for v in data.ravel()),
            mask_text(mask), f"{threshold!r} {pixels[0]} {pixels[1]} {int(deblend)} {connectivity}",
            summary(finder(data, threshold, mask=mask))]


def aperture(shape, positions, sizes):
    """The Photutils aperture of `shape` with `sizes` about `positions`."""
    if shape == "circle":
        return CircularAperture(positions, sizes[0])
    if shape == "annulus":
        return CircularAnnulus(positions, sizes[0], sizes[1])
    if shape == "ellipse":
        return EllipticalAperture(positions, sizes[0], sizes[1], theta=sizes[2])
    return RectangularAperture(positions, sizes[0], sizes[1], theta=sizes[2])


def masking_case(rng, mask_method):
    """One `masking` case's six lines."""
    while True:
        data, threshold = blend(rng)
        segm = detect_sources(data, threshold, 2)
        if segm is not None:
            segm = deblend_sources(data, segm, 2)
            break
    rows, columns = data.shape
    count = int(rng.integers(1, 7))
    positions = []
    labels = []
    for _ in range(count):
        if rng.random() < 0.7:
            label = int(rng.choice(segm.labels))
            ys, xs = np.nonzero(segm.data == label)
            at = int(rng.integers(len(xs)))
            x = float(xs[at]) + round(float(rng.uniform(-0.5, 0.5)), 2)
            y = float(ys[at]) + round(float(rng.uniform(-0.5, 0.5)), 2)
        else:
            x = round(float(rng.uniform(-3, columns + 2)), 2)
            y = round(float(rng.uniform(-3, rows + 2)), 2)
            label = int(rng.choice([0, int(rng.choice(segm.labels))]))
        positions.append((x, y))
        labels.append(label)
    shape = str(rng.choice(["circle", "annulus", "ellipse", "rectangle"]))
    sizes = [round(float(rng.uniform(1, 6)), 2), 0.0, round(float(rng.uniform(-3, 3)), 2)]
    sizes[1] = round(sizes[0] + float(rng.uniform(1, 4)), 2)
    if shape == "ellipse" or shape == "rectangle":
        sizes[1] = round(float(rng.uniform(1, 6)), 2)
    method = str(rng.choice(["exact", "exact", "center", "subpixel"]))
    subpixels = int(rng.integers(1, 6))
    mask = None
    if rng.random() < 0.3:
        mask = rng.random(data.shape) < 0.05
    with_error = bool(rng.random() < 0.6)
    error = None
    if with_error:
        y, x = np.mgrid[0:rows, 0:columns]
        error = 0.05 + 0.01 * y + 0.002 * x
    given = labels
    if mask_method == "background_only" and rng.random() < 0.5:
        given = None
    found = AperturePhotometry(
        data, aperture(shape, positions, sizes), error=error, mask=mask, method=method,
        subpixels=subpixels, segmentation_image=segm, labels=given, mask_method=mask_method)
    result = []
    for k in range(count):
        result += [repr(float(found.flux[k])), repr(float(found.flux_err[k])),
                   repr(float(found.area[k].value)), str(int(found.flags[k]))]
    label_text = "None" if given is None else ",".join(str(v) for v in given)
    where = ";".join(f"{x!r},{y!r}" for x, y in positions)
    return [f"masking {rows} {columns}", " ".join(repr(float(v)) for v in data.ravel()),
            ints(segm.data.ravel()), mask_text(mask),
            f"{shape} {sizes[0]!r} {sizes[1]!r} {sizes[2]!r} {method} {subpixels} "
            f"{mask_method} {label_text} {int(with_error)} {where}",
            " ".join(result)]


def main():
    """Writes `segmentation.txt`, `deblend.txt`, `finder.txt` and `masking.txt`."""
    assert os.environ.get("NPY_DISABLE_CPU_FEATURES"), "turn off AVX-512 (see the docstring)"
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261219)
    lines = []
    for _ in range(40):
        lines += threshold_case(rng)
    for _ in range(50):
        lines += sources_case(rng)
    kinds = ["reassign", "relabel", "keep", "remove", "border", "masked", "mask"]
    for k in range(70):
        lines += edit_case(rng, kinds[k % 7], (k // 7) % 4)
    (HERE / "segmentation.txt").write_text("\n".join(lines) + "\n")
    rng = np.random.default_rng(20261220)
    lines = []
    for _ in range(80):
        lines += deblend_case(rng)
    lines += noise_case(rng, "exponential", 0.0)
    lines += noise_case(rng, "sinh", 0.001)
    (HERE / "deblend.txt").write_text("\n".join(lines) + "\n")
    rng = np.random.default_rng(20261221)
    lines = []
    for _ in range(20):
        lines += kernel_case(rng)
    for _ in range(20):
        lines += finder_case(rng)
    (HERE / "finder.txt").write_text("\n".join(lines) + "\n")
    rng = np.random.default_rng(20261222)
    lines = []
    methods = ["none", "mask", "source_only", "background_only", "correct"]
    for k in range(80):
        lines += masking_case(rng, methods[k % 5])
    (HERE / "masking.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

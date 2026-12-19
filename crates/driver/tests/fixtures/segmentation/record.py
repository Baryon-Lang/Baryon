"""Record Photutils 3.1.1's source segmentation for the tests of `photutils.segmentation`
(roadmap 4.7.9).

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

Every float is written with `repr`, so it reads back to the same bits.
"""

import os
import warnings
from pathlib import Path

import numpy as np
import photutils
from astropy.stats import SigmaClip
from photutils.segmentation import SegmentationImage, detect_sources, detect_threshold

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


def main():
    """Writes `segmentation.txt`."""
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


if __name__ == "__main__":
    main()

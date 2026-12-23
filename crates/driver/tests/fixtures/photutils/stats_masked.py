"""Record Photutils 3.1.1's `ApertureStats` with a segmentation image, its table and its cutouts
for the tests of `photutils.aperture` (roadmap 4.7.25).

Usage: python3 -I stats_masked.py

Run it with Photutils 3.1.1, AstroPy 8.0.3 and NumPy 2.5.5 installed, on Baryon's correctly
rounded functions as `../rounded/README.md` says. It writes `stats_masked.txt` beside itself: 50
calls of `ApertureStats` with an ellipse, a circle or a rectangle at five positions of the images
`images` describes, the same as `several.py`'s. Per call, every float by `repr`:

- its arguments, `shape r method subpixels error mask clip ddof background masking l1 ... l5
  x1 y1 ... x5 y5`: `shape` 0 to 2, sized by `r`; `error`, `mask` and `clip` 1 when passed;
  `background` the `local_bkg`; `masking` the `mask_method`; `l1` to `l5` the labels;
- `to_table()` without `id` and `flags`, a row per position, then the flags;
- for the first 20 calls, the cutouts of every position one after the other, each `rows columns`
  and its pixels row by row, 0 where masked: a line each of `data_cutout`, `data_sum_cutout`
  and `error_sum_cutout` (`None` without an error image); then two lines of the masks of the
  first two, 1 where masked. A position off the image is `1 1` and one pixel.
"""

import pathlib

import numpy as np
import photutils
from astropy.stats import SigmaClip
from photutils.aperture import (
    ApertureStats, CircularAperture, EllipticalAperture, RectangularAperture,
)
from photutils.segmentation import SegmentationImage


def images():
    """A 37 by 53 image with NaN pixels, its error image, a mask, and a segmentation image of
    sources 8 rows by 9 columns, 4 pixels apart, labelled 1 to 20 row by row: whole-number
    formulas, so that both languages make the same bits."""
    i, j = np.mgrid[0:37, 0:53]
    data = ((31 * i + 17 * j) % 101) / 4.0
    data[(7 * i + 5 * j) % 41 == 0] = np.nan
    error = 0.5 + ((7 * i + 3 * j) % 13) / 8.0
    mask = (5 * i + 11 * j) % 23 == 0
    labels = np.where((i % 12 < 8) & (j % 13 < 9), 1 + 5 * (i // 12) + j // 13, 0)
    return data, error, mask, SegmentationImage(labels)


def aperture(shape, positions, r):
    """The aperture of kind `shape`, sized by `r`."""
    if shape == 0:
        return EllipticalAperture(positions, 1.5 * r, 0.5 * r, theta=0.25)
    if shape == 1:
        return CircularAperture(positions, r)
    return RectangularAperture(positions, 2.0 * r, r, theta=0.5)


def pixels(cutouts):
    """The line of `cutouts`, masked pixels as 0."""
    words = []
    for cutout in cutouts:
        filled = np.atleast_2d(cutout.filled(0.0))
        words += [*map(str, filled.shape), *(repr(float(value)) for value in filled.ravel())]
    return " ".join(words)


def masks(cutouts):
    """The line of the masks of `cutouts`."""
    words = []
    for cutout in cutouts:
        mask = np.atleast_2d(np.ma.getmaskarray(cutout))
        words += [*map(str, mask.shape), *(str(int(value)) for value in mask.ravel())]
    return " ".join(words)


def lines():
    """The lines of `stats_masked.txt`."""
    data, error, mask, segmentation = images()
    rng = np.random.default_rng(4725)
    maskings = ("correct", "mask", "source_only", "background_only", "none")
    found = []
    for case in range(50):
        shape = case % 3
        r = float(rng.uniform(0.4, 4.0 if case < 20 else 9.0))
        method = ("exact", "center", "subpixel")[case % 4 % 3]
        subpixels = int(rng.integers(1, 9))
        with_error = case % 7 != 3
        with_mask = case % 2 == 0
        with_clip = case % 3 == case % 4
        ddof = case % 11 % 2
        background = 0.75 if case % 5 == 1 else 0.0
        masking = maskings[case % 5]
        labels = [int(label) for label in rng.integers(0, 21, 5)]
        positions = [
            (float(rng.uniform(-3.0, 55.0)), float(rng.uniform(-3.0, 39.0))) for _ in range(5)
        ]
        stats = ApertureStats(
            data, aperture(shape, positions, r), error=error if with_error else None,
            mask=mask if with_mask else None, sigma_clip=SigmaClip(1.5) if with_clip else None,
            sum_method=method, subpixels=subpixels, ddof=ddof, local_bkg=background,
            segmentation_image=segmentation, labels=labels, mask_method=masking,
        )
        arguments = [shape, repr(r), method, subpixels, int(with_error), int(with_mask)]
        arguments += [int(with_clip), ddof, background, masking, *labels]
        arguments += [repr(value) for position in positions for value in position]
        found.append(" ".join(map(str, arguments)))
        table = stats.to_table()
        columns = [name for name in table.colnames if name not in ("id", "sky_centroid", "flags")]
        rows = np.array([
            [np.nan if value is None else value for value in getattr(
                table[name], "value", table[name])] for name in columns
        ], dtype=float).T
        found.append(" ".join(repr(float(value)) for value in rows.ravel()))
        found.append(" ".join(str(int(value)) for value in table["flags"]))
        if case < 20:
            found.append(pixels(stats.data_cutout))
            found.append(pixels(stats.data_sum_cutout))
            found.append(pixels(stats.error_sum_cutout) if with_error else "None")
            found += [masks(stats.data_cutout), masks(stats.data_sum_cutout)]
    return found


def main():
    """Writes the file."""
    if photutils.__version__ != "3.1.1":
        raise SystemExit(f"Photutils 3.1.1 is needed, not {photutils.__version__}")
    path = pathlib.Path(__file__).with_name("stats_masked.txt")
    path.write_text("\n".join(lines()) + "\n")


main()

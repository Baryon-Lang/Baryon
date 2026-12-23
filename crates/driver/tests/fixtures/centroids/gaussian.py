"""Record Photutils 3.1.1's Gaussian centroids for the tests of `photutils.centroids` (roadmap
4.7.7).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I gaussian.py

Run it with Photutils 3.1.1, AstroPy 8.0.3, SciPy 1.18.1 and NumPy 2.5.5 installed. The variable
turns off NumPy's AVX-512 code, whose `exp` can round the last bit differently from the C
library's, so the fits take the same path on any processor; the script checks that it is off. It
writes `gaussian.txt` beside itself: 160 cases, `centroid_1dg` and `centroid_2dg` in turn, on
images of 5 to 25 pixels a side holding one turned Gaussian source on a noisy background, rounded
to 0.001. A tenth hold a second source; a quarter have NaN or infinite pixels, three tenths a
mask, and half an error for each pixel, some of them not finite. Every twentieth pair is an image
Photutils refuses: flat, or masked everywhere. 20 cases of `centroid_sources` follow, with
`centroid_2dg`, errors and a box of 9 to 15 pixels about each of two stars. Per case five lines:
`kind rows columns`, with `box x1 y1 x2 y2` after them for `sources`; the image in row order; the
mask, `0` or `1` per pixel, or `None`; the errors, or `None`; and the centroid `x y`, or
`x1 y1 x2 y2` for `sources`, or `ValueError` and Photutils' message.

Every float is written with `repr`, so it reads back to the same bits.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import math
import warnings
from pathlib import Path

import astropy
import numpy as np
import photutils
import scipy
from photutils.centroids import centroid_1dg, centroid_2dg, centroid_sources

HERE = Path(__file__).parent


def text(values):
    """The floats of `values`, in C order, each as `repr` writes it."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def star(rng, x, y):
    """A turned Gaussian source centred within the middle of the grid `x`, `y`."""
    rows, columns = x.shape
    x0 = rng.uniform(0.3, 0.7) * (columns - 1)
    y0 = rng.uniform(0.3, 0.7) * (rows - 1)
    sigma_a = rng.uniform(0.8, 3)
    sigma_b = sigma_a * rng.uniform(0.5, 1)
    angle = rng.uniform(0, math.pi)
    a = (x - x0) * math.cos(angle) + (y - y0) * math.sin(angle)
    b = (y - y0) * math.cos(angle) - (x - x0) * math.sin(angle)
    shape = (a / sigma_a) ** 2 + (b / sigma_b) ** 2
    return rng.uniform(20, 500) * np.exp(-0.5 * shape)


def image(rng, pair):
    """The image, mask and errors of a pair of cases; every twentieth is one Photutils refuses."""
    rows = int(rng.integers(5, 26))
    columns = int(rng.integers(5, 26))
    y, x = np.mgrid[0:rows, 0:columns]
    noise = rng.uniform(0.05, 2)
    data = rng.normal(0, noise, (rows, columns)) + star(rng, x, y)
    if rng.random() < 0.1:
        data = data + star(rng, x, y)
    data = np.round(data, 3)
    if rng.random() < 0.25:
        for _ in range(int(rng.integers(1, 4))):
            data[rng.integers(rows), rng.integers(columns)] = rng.choice([np.nan, np.inf])
    mask = None
    if rng.random() < 0.3:
        mask = rng.random((rows, columns)) < 0.08
        if rng.random() < 0.5:
            mask[rng.integers(rows)] = True
    error = None
    if rng.random() < 0.5:
        error = np.round(np.sqrt(noise**2 + np.abs(np.nan_to_num(data, posinf=0)) / 10), 3)
        if rng.random() < 0.3:
            error[rng.integers(rows), rng.integers(columns)] = rng.choice([np.nan, np.inf])
    if pair % 40 == 19:
        return np.full((rows, columns), 2.5), None, None
    if pair % 40 == 39:
        mask = np.ones((rows, columns), dtype=bool)
    return data, mask, error


def sources(rng):
    """The five lines of one case of `centroid_sources`."""
    rows = int(rng.integers(14, 21))
    y, x = np.mgrid[0:rows, 0:2 * rows]
    data = star(rng, x[:, :rows], y[:, :rows])
    data = np.hstack((data, star(rng, x[:, :rows], y[:, :rows])))
    data = np.round(data + rng.normal(0, 0.5, data.shape), 3)
    error = np.round(np.sqrt(0.25 + np.abs(data) / 10), 3)
    mask = rng.random(data.shape) < 0.03
    peaks = [np.unravel_index(np.argmax(half), half.shape) for half in np.hsplit(data, 2)]
    xs = [float(peaks[0][1]), float(peaks[1][1] + rows)]
    ys = [float(peaks[0][0]), float(peaks[1][0])]
    box = int(rng.choice([9, 11, 15]))
    result = centroid_sources(data, xs, ys, box_size=box, error=error, mask=mask,
                              centroid_func=centroid_2dg)
    return [
        f"sources {rows} {2 * rows} {box} {text(np.column_stack((xs, ys)))}",
        text(data),
        " ".join(str(int(v)) for v in mask.ravel()),
        text(error),
        text(np.column_stack(result)),
    ]


def main():
    """Write `gaussian.txt`."""
    assert photutils.__version__ == "3.1.1", photutils.__version__
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert scipy.__version__ == "1.18.1", scipy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    sample = np.random.default_rng(0).uniform(0, 1, 10000)
    assert all(np.exp(-sample) == [math.exp(-x) for x in sample]), "turn off NumPy's AVX-512"
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(4771)
    lines = []
    for pair in range(80):
        data, mask, error = image(rng, pair)
        rows, columns = data.shape
        for kind, centroid in (("1dg", centroid_1dg), ("2dg", centroid_2dg)):
            try:
                result = text(centroid(data, error=error, mask=mask))
            except ValueError as problem:
                result = f"ValueError {problem}"
            lines.append(f"{kind} {rows} {columns}")
            lines.append(text(data))
            lines.append("None" if mask is None else " ".join(str(int(v)) for v in mask.ravel()))
            lines.append("None" if error is None else text(error))
            lines.append(result)
    for _ in range(20):
        lines.extend(sources(rng))
    (HERE / "gaussian.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

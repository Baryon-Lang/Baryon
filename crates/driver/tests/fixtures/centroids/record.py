"""Record Photutils 3.1.1's centroids for the tests of `photutils.centroids` (roadmap 4.7.7).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with Photutils 3.1.1, AstroPy 8.0.3 and NumPy 2.5.5 installed. The variable turns off
NumPy's AVX-512 code, whose `exp` can round the last bit differently from the C library's, so
the images are the same on any processor; the script checks that it is off. It writes
`centroids.txt` beside itself: 120 cases on random images of one to three Gaussian sources on a
noisy background, rounded to 0.001, some with NaN or infinite pixels and some with a mask, 3 to
30 pixels a side. 40 cases are `centroid_com`, 40 `centroid_quadratic` with a `fit_boxsize` of
3, 5, 7 or 9, and 40 `centroid_sources` of 1 to 4 random positions with a box of 3 to 15 pixels
or a circular footprint, half with `centroid_com` and half with `centroid_quadratic`. Per case
five lines: `kind rows columns size`, `kind` one of `com`, `quadratic`, `sources_com` and
`sources_quadratic`, `size` the `fit_boxsize`, the `box_size`, or `-r` for a circular footprint
of radius `r`; the image in row order; the mask, `0` or `1` per pixel, or
`None`; the positions `x1 y1 x2 y2 ...` for `centroid_sources`, or `None`; and the centroids
`x y` or `x1 y1 x2 y2 ...`.

Every float is written with `repr`, so it reads back to the same bits.
"""

import math
import warnings
from pathlib import Path

import numpy as np
import photutils
from photutils.centroids import centroid_com, centroid_quadratic, centroid_sources

HERE = Path(__file__).parent


def text(values):
    """The floats of `values`, in C order, each as `repr` writes it."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def image(rng):
    """A random image of one to three Gaussian sources on a noisy background, and a mask or
    None."""
    rows = int(rng.integers(3, 31))
    columns = int(rng.integers(3, 31))
    y, x = np.mgrid[0:rows, 0:columns]
    data = rng.normal(rng.uniform(-1, 3), rng.uniform(0.01, 1), (rows, columns))
    for _ in range(int(rng.integers(1, 4))):
        x0 = rng.uniform(-2, columns + 1)
        y0 = rng.uniform(-2, rows + 1)
        sigma = rng.uniform(0.6, 4)
        flux = rng.uniform(5, 200)
        data = data + flux * np.exp(-((x - x0) ** 2 + (y - y0) ** 2) / (2 * sigma * sigma))
    data = np.round(data, 3)
    if rng.random() < 0.25:
        for _ in range(int(rng.integers(1, 4))):
            data[rng.integers(rows), rng.integers(columns)] = rng.choice([np.nan, np.inf])
    mask = None
    if rng.random() < 0.3:
        mask = rng.random((rows, columns)) < 0.08
    return data, mask


def footprint(size):
    """The circular footprint of radius `-size`, Photutils' `circular_footprint`."""
    radius = -size
    y, x = np.mgrid[-radius:radius + 1, -radius:radius + 1]
    return x * x + y * y <= radius * radius


def cases(rng):
    """The lines of `centroids.txt`."""
    lines = []
    kinds = ["com"] * 40 + ["quadratic"] * 40 + ["sources_com", "sources_quadratic"] * 20
    for kind in kinds:
        data, mask = image(rng)
        rows, columns = data.shape
        positions = None
        if kind == "com":
            size = 0
            result = centroid_com(data, mask=mask)
        elif kind == "quadratic":
            size = int(rng.choice([3, 5, 7, 9]))
            result = centroid_quadratic(data, mask=mask, fit_boxsize=size)
        else:
            count = int(rng.integers(1, 5))
            xs = rng.uniform(0, columns - 1, count)
            ys = rng.uniform(0, rows - 1, count)
            positions = np.column_stack((xs, ys))
            func = centroid_com if kind == "sources_com" else centroid_quadratic
            if rng.random() < 0.3:
                size = -int(rng.integers(1, 6))
                x, y = centroid_sources(data, xs, ys, footprint=footprint(size), mask=mask,
                                        centroid_func=func)
            else:
                size = int(rng.choice([3, 5, 7, 9, 11, 15]))
                x, y = centroid_sources(data, xs, ys, box_size=size, mask=mask,
                                        centroid_func=func)
            result = np.column_stack((x, y))
        lines.append(f"{kind} {rows} {columns} {size}")
        lines.append(text(data))
        lines.append("None" if mask is None else " ".join(str(int(v)) for v in mask.ravel()))
        lines.append("None" if positions is None else text(positions))
        lines.append(text(result))
    return lines



def main():
    """Write `centroids.txt`."""
    assert photutils.__version__ == "3.1.1", photutils.__version__
    assert np.__version__ == "2.5.5", np.__version__
    sample = np.random.default_rng(0).uniform(0, 1, 10000)
    assert all(np.exp(-sample) == [math.exp(-x) for x in sample]), "turn off NumPy's AVX-512"
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(4770)
    (HERE / "centroids.txt").write_text("\n".join(cases(rng)) + "\n")


if __name__ == "__main__":
    main()

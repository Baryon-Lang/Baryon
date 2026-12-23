"""Records Photutils 3.1.1's `find_peaks` with a `centroid_func` for `centroids.byn`.

Run it with Photutils 3.1.1 and NumPy 2.5.5 installed, on Baryon's correctly rounded functions
as `../rounded/README.md` says:

    python3 -I record_centroids.py

It writes `centroids.txt`, five lines a case:

1. `function box footprint separation border n_peaks error mask threshold shape`: the centroid
   function `com`, `quadratic`, `1dg` or `2dg`; `box` the `box_size`; `footprint` its side or
   0 for none; `separation`, `border` and `n_peaks` or `none`; `error` and `mask` 1 when passed;
   `threshold` a number, or `image` for `threshold_image`'s; `shape` as `RxC`;
2. the image, row by row, `nan` included;
3. the mask's 0s and 1s, or `-`;
4. 1 when a fit stopped before it converged, whose end point means nothing, else 0;
5. `none`, `error: message`, or the rows `id,x_peak,y_peak,peak_value,x_centroid,y_centroid`
   joined by spaces.

The images are stars on a noisy sky with 2 decimals, so no two peaks tie. The error image is
`error_image`'s and the footprint `ring`'s, whole-number formulas that both languages make to the
same bits.
"""

import pathlib
import warnings

import numpy as np
import photutils
from photutils.centroids import centroid_1dg, centroid_2dg, centroid_com, centroid_quadratic
from photutils.detection import find_peaks

HERE = pathlib.Path(__file__).resolve().parent
CASES = 60
FUNCTIONS = {
    "com": centroid_com, "quadratic": centroid_quadratic, "1dg": centroid_1dg,
    "2dg": centroid_2dg,
}


def image(rng, rows, columns):
    """Stars on a noisy sky, to 2 decimals."""
    yy, xx = np.mgrid[0:rows, 0:columns]
    data = rng.normal(2.0, 0.5, (rows, columns))
    for _ in range(rng.integers(1, 5)):
        y, x = rng.uniform(0, rows), rng.uniform(0, columns)
        sigma = rng.uniform(1.0, 2.0)
        data += rng.uniform(20, 200) * np.exp(-((yy - y) ** 2 + (xx - x) ** 2) / (2 * sigma**2))
    return np.round(data, 2)


def error_image(rows, columns):
    """The 1-sigma error of each pixel."""
    i, j = np.mgrid[0:rows, 0:columns]
    return 0.5 + ((7 * i + 3 * j) % 13) / 8.0


def threshold_image(rows, columns):
    """The threshold of each pixel."""
    i, j = np.mgrid[0:rows, 0:columns]
    return 8.0 + ((5 * i + 11 * j) % 7) / 2.0


def ring(side):
    """A square footprint of `side` without its corners."""
    footprint = np.ones((side, side), dtype=bool)
    footprint[[0, 0, -1, -1], [0, -1, 0, -1]] = False
    return footprint


def words(value):
    """An argument as its header field."""
    return "none" if value is None else repr(value)


def main():
    assert photutils.__version__ == "3.1.1", photutils.__version__
    rng = np.random.default_rng(4726)
    lines = []
    for case in range(CASES):
        rows, columns = (int(side) for side in rng.integers(9, 26, 2))
        data = image(rng, rows, columns)
        if case % 5 == 1:
            data[rng.random(data.shape) < 0.03] = np.nan
        mask = rng.random(data.shape) < 0.05 if case % 4 == 1 else None
        name = ("com", "2dg", "quadratic", "1dg", "com", "quadratic")[case % 6]
        side = int(rng.choice([5, 7, 8])) if case % 7 == 3 else 0
        box = int(rng.choice([3, 5, 7, 9]))
        if name.endswith("dg"):
            box = max(box, 5)
        if case % 20 == 12:
            box = 4
        separation = float(rng.choice([1.5, 3.0, 5.5])) if case % 3 == 1 else None
        border = int(rng.integers(1, 4)) if case % 8 == 5 else None
        n_peaks = int(rng.integers(1, 4)) if case % 5 == 4 else None
        error = error_image(rows, columns) if case % 12 != 3 and name.endswith("dg") else None
        threshold = 500.0 if case % 30 == 17 else 10.0
        if case % 6 in (3, 4):
            threshold = threshold_image(rows, columns)
        kwargs = {"box_size": box}
        for key, value in (
            ("footprint", ring(side) if side else None), ("mask", mask), ("n_peaks", n_peaks),
            ("border_width", border), ("min_separation", separation), ("error", error),
        ):
            if value is not None:
                kwargs[key] = value
        with warnings.catch_warnings(record=True) as given:
            warnings.simplefilter("always")
            try:
                table = find_peaks(data, threshold, centroid_func=FUNCTIONS[name], **kwargs)
                result = "none" if table is None else " ".join(
                    f"{row['id']},{row['x_peak']},{row['y_peak']},{float(row['peak_value'])!r},"
                    f"{float(row['x_centroid'])!r},{float(row['y_centroid'])!r}"
                    for row in table)
            except ValueError as problem:
                result = f"error: {problem}"
        shown = "image" if isinstance(threshold, np.ndarray) else repr(threshold)
        header = [name, box, side, words(separation), words(border), words(n_peaks)]
        header += [int(error is not None), int(mask is not None), shown, f"{rows}x{columns}"]
        lines += [
            " ".join(map(str, header)),
            " ".join(repr(float(value)) for value in data.reshape(-1)),
            "-" if mask is None else " ".join(str(int(value)) for value in mask.reshape(-1)),
            str(int(any("unsuccessful" in str(one.message) for one in given))),
            result,
        ]
    (HERE / "centroids.txt").write_text("\n".join(lines) + "\n")
    print(f"{CASES} cases")


if __name__ == "__main__":
    main()

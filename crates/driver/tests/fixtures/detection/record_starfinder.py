"""Records Photutils 3.1.1's `StarFinder` for `starfinder.byn`.

Run it with Photutils 3.1.1 and NumPy 2.5.5 installed and NumPy's AVX-512 code turned off, as
for the other recorders:

    NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python record_starfinder.py

It writes `starfinder.txt`, six lines a case:

1. `case k shape=RxC threshold=VALUE|image kernel=RxC exclude_border=0|1 n_brightest=none|N
   peak_max=none|P separation=none|D`;
2. the image, row by row;
3. the threshold image, or `-`;
4. the kernel, row by row;
5. the mask's 0s and 1s, or `-`;
6. `none`, `error: message`, or one row a star, `;`-separated, each the table's columns
   joined by commas.

The images are stars on a noisy sky, as for `record_finders.py`; the kernels are Gaussians of
random shapes and sizes, some flat, some with negative wings. Every float is written with
`repr`, so it reads back to the same bits.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import pathlib
import warnings

import numpy as np
import photutils
from photutils.detection import StarFinder
from record_finders import image

HERE = pathlib.Path(__file__).resolve().parent
CASES = 100
COLUMNS = ("id", "x_centroid", "y_centroid", "fwhm", "roundness", "orientation", "max_value",
           "flux", "mag")


def kernel(rng, case):
    """A kernel: a Gaussian of random shape, a flat box, one with negative wings, or one
    Photutils refuses."""
    rows, columns = int(rng.integers(1, 6)) * 2 + 1, int(rng.integers(1, 6)) * 2 + 1
    yy, xx = np.mgrid[0:rows, 0:columns]
    sy, sx = rng.uniform(0.6, 3.0), rng.uniform(0.6, 3.0)
    values = np.exp(-(yy - rows // 2) ** 2 / (2 * sy**2) - (xx - columns // 2) ** 2 / (2 * sx**2))
    choice = rng.random()
    if choice < 0.1:
        values = np.ones((rows, columns))
    elif choice < 0.2:
        values = values - 0.2
    if case % 25 == 9:
        values[0, 0] = np.nan
    elif case % 25 == 19:
        values = -values
    return np.round(values, 6)


def main():
    assert photutils.__version__ == "3.1.1", photutils.__version__
    rng = np.random.default_rng(4783)
    lines = []
    for case in range(CASES):
        rows, columns = int(rng.integers(8, 34)), int(rng.integers(8, 34))
        data = image(rng, rows, columns)
        weights = kernel(rng, case)
        kwargs = {}
        if rng.random() < 0.3:
            kwargs["exclude_border"] = True
        if rng.random() < 0.25:
            kwargs["n_brightest"] = int(rng.integers(1, 8)) if case % 25 != 4 else 0
        if rng.random() < 0.2:
            kwargs["peak_max"] = float(np.round(rng.uniform(10, 120), 1))
        if rng.random() < 0.4:
            kwargs["min_separation"] = float(
                [0.0, 1.5, 3.0, 5.0, -1.0 if case % 25 == 14 else 7.5][int(rng.integers(0, 5))])
        threshold = float(np.round(rng.uniform(1.0, 30.0), 2))
        threshold_text = repr(threshold)
        if rng.random() < 0.15:
            threshold = np.round(rng.uniform(1.0, 20.0, (rows, columns)), 2)
            threshold_text = "image"
        mask = None
        if rng.random() < 0.15:
            mask = rng.random((rows, columns)) < 0.05
        try:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                table = StarFinder(threshold, weights, **kwargs).find_stars(data, mask=mask)
            if table is None:
                result = "none"
            else:
                result = ";".join(",".join(
                    str(int(row[c])) if c == "id"
                    else repr(float(getattr(row[c], "value", row[c]))) for c in COLUMNS)
                    for row in table)
        except (ValueError, TypeError) as error:
            result = f"error: {error}"
        def text(key):
            value = kwargs.get(key)
            if value is None:
                return "none"
            if isinstance(value, bool):
                return str(int(value))
            return repr(value)
        header = (f"case {case} shape={rows}x{columns} threshold={threshold_text} "
                  f"kernel={weights.shape[0]}x{weights.shape[1]} "
                  f"exclude_border={int(kwargs.get('exclude_border', False))} "
                  f"n_brightest={text('n_brightest')} peak_max={text('peak_max')} "
                  f"separation={text('min_separation')}")
        lines += [
            header,
            " ".join(repr(float(v)) for v in data.reshape(-1)),
            " ".join(repr(float(v)) for v in threshold.reshape(-1))
            if threshold_text == "image" else "-",
            " ".join(repr(float(v)) for v in weights.reshape(-1)),
            " ".join(str(int(v)) for v in mask.reshape(-1)) if mask is not None else "-",
            result,
        ]
    (HERE / "starfinder.txt").write_text("\n".join(lines) + "\n")
    print(f"{CASES} cases")


if __name__ == "__main__":
    main()

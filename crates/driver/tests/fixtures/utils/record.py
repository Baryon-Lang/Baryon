"""Records Photutils 3.2.0's `gini`, `data_properties`, `calc_total_error`,
`circular_footprint`, `CutoutImage` and `ShepardIDWInterpolator` results for `utils.byn` to
check Baryon's against, into `utils.txt`.

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

One case per line, its kind first, its inputs, then `=>` and the results, every float written
with `repr` so it reads back to the same bits and every image in row order after its shape:

- `gini rows columns data mask|None => value`
- `properties rows columns data mask|None background|None => x y semimajor kron_flux
  background_mean`
- `error rows columns data bkg_error gain|image => total`
- `footprint radius => rows columns values`
- `cutout rows columns data y x shape_rows shape_columns mode fill => rows columns data
  xorigin yorigin` or `=> error message`
- `shepard n data(n x 2) values weights|None m positions(m x 2) k power regularization
  conf_dist => values`
"""

import os
import warnings
from pathlib import Path

import numpy as np
import photutils
from photutils.morphology import data_properties, gini
from photutils.utils import (CutoutImage, ShepardIDWInterpolator, calc_total_error,
                             circular_footprint)

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def ints(values):
    """The whole numbers of `values`, in C order."""
    return " ".join(str(int(v)) for v in np.ravel(values))


def image(rng, rows, columns, odd):
    """A random image; with `odd`, some NaN, infinite and negative pixels."""
    data = rng.normal(5.0, 3.0, (rows, columns))
    if odd:
        for _ in range(int(rng.integers(1, 4))):
            data[rng.integers(rows), rng.integers(columns)] = rng.choice([np.nan, np.inf, -4.0])
    return data


def mask_text(mask):
    """A mask's line part, or `None`."""
    return "None" if mask is None else ints(mask)


def gini_case(rng):
    """One `gini` line."""
    rows, columns = int(rng.integers(1, 9)), int(rng.integers(1, 9))
    data = image(rng, rows, columns, rng.random() < 0.5)
    if rng.random() < 0.1:
        data[:] = 0.0
    mask = rng.random((rows, columns)) < 0.2 if rng.random() < 0.5 else None
    return (f"gini {rows} {columns} {floats(data)} {mask_text(mask)} => "
            f"{float(gini(data, mask=mask))!r}")


def properties_case(rng):
    """One `data_properties` line."""
    rows, columns = int(rng.integers(5, 16)), int(rng.integers(5, 16))
    y, x = np.mgrid[0:rows, 0:columns]
    data = 50.0 * np.exp(-((x - rng.uniform(1, columns - 2)) ** 2 / rng.uniform(2, 9)
                           + (y - rng.uniform(1, rows - 2)) ** 2 / rng.uniform(2, 9)))
    data += rng.normal(0.0, 0.5, data.shape)
    mask = rng.random(data.shape) < 0.1 if rng.random() < 0.5 else None
    background = rng.uniform(0, 2, data.shape) if rng.random() < 0.5 else None
    cat = data_properties(data, mask=mask, background=background)
    found = [cat.x_centroid, cat.y_centroid, cat.semimajor_axis.value, cat.kron_flux,
             cat.background_mean]
    return (f"properties {rows} {columns} {floats(data)} {mask_text(mask)} "
            f"{'None' if background is None else floats(background)} => "
            f"{' '.join(repr(float(np.nan if v is None else v)) for v in found)}")


def error_case(rng):
    """One `calc_total_error` line."""
    rows, columns = int(rng.integers(1, 7)), int(rng.integers(1, 7))
    data = image(rng, rows, columns, rng.random() < 0.3) * rng.choice([1.0, -1.0])
    bkg = rng.uniform(0.0, 3.0, (rows, columns))
    if rng.random() < 0.5:
        gain = float(rng.choice([0.0, round(float(rng.uniform(0.1, 5)), 3)]))
        return (f"error {rows} {columns} {floats(data)} {floats(bkg)} {gain!r} => "
                f"{floats(calc_total_error(data, bkg, gain))}")
    gain = rng.uniform(0.0, 4.0, (rows, columns))
    gain[rng.random((rows, columns)) < 0.2] = 0.0
    return (f"error {rows} {columns} {floats(data)} {floats(bkg)} image {floats(gain)} => "
            f"{floats(calc_total_error(data, bkg, gain))}")


def cutout_case(rng):
    """One `CutoutImage` line."""
    rows, columns = int(rng.integers(3, 12)), int(rng.integers(3, 12))
    data = image(rng, rows, columns, False)
    y = round(float(rng.uniform(-2, rows + 1)), 2)
    x = round(float(rng.uniform(-2, columns + 1)), 2)
    shape = (int(rng.integers(1, 8)), int(rng.integers(1, 8)))
    mode = str(rng.choice(["trim", "partial", "strict"]))
    fill = float(rng.choice([np.nan, 0.0, -1.5]))
    head = (f"cutout {rows} {columns} {floats(data)} {y!r} {x!r} {shape[0]} {shape[1]} {mode} "
            f"{fill!r}")
    try:
        cutout = CutoutImage(data, (y, x), shape, mode=mode, fill_value=fill)
    except ValueError as error:
        return f"{head} => error {error}"
    found = cutout.data
    return (f"{head} => {found.shape[0]} {found.shape[1]} {floats(found)} "
            f"{int(cutout.xyorigin[0])} {int(cutout.xyorigin[1])}")


def shepard_case(rng):
    """One `ShepardIDWInterpolator` line."""
    n = int(rng.integers(1, 30))
    points = rng.uniform(0, 10, (n, 2))
    values = rng.normal(0, 5, n)
    weights = rng.uniform(0, 2, n) if rng.random() < 0.4 else None
    m = int(rng.integers(1, 8))
    positions = rng.uniform(-2, 12, (m, 2))
    if rng.random() < 0.3:
        positions[0] = points[0]
    k = int(rng.integers(1, 12))
    power = float(rng.choice([1.0, 2.0, round(float(rng.uniform(0.5, 3)), 2)]))
    regularization = float(rng.choice([0.0, round(float(rng.uniform(0, 1)), 2)]))
    conf = float(rng.choice([1e-12, 0.0, 0.5]))
    idw = ShepardIDWInterpolator(points, values, weights=weights)
    found = np.atleast_1d(idw(positions, n_neighbors=k, power=power,
                              regularization=regularization, conf_dist=conf))
    return (f"shepard {n} {floats(points)} {floats(values)} "
            f"{'None' if weights is None else floats(weights)} {m} {floats(positions)} {k} "
            f"{power!r} {regularization!r} {conf!r} => {floats(found)}")


def main():
    """Writes `utils.txt`."""
    assert os.environ.get("NPY_DISABLE_CPU_FEATURES"), "turn off AVX-512 (see the docstring)"
    assert photutils.__version__ == "3.2.0", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261227)
    lines = [gini_case(rng) for _ in range(40)]
    lines += [properties_case(rng) for _ in range(20)]
    lines += [error_case(rng) for _ in range(30)]
    lines += [f"footprint {r} => {circular_footprint(r).shape[0]} "
              f"{circular_footprint(r).shape[1]} {ints(circular_footprint(r))}"
              for r in range(1, 7)]
    lines += [cutout_case(rng) for _ in range(60)]
    lines += [shepard_case(rng) for _ in range(40)]
    (HERE / "utils.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

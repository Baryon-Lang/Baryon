"""Record SciPy 1.18.1's everyday `scipy.ndimage` functions for the tests of Baryon's `ndimage`
module (roadmap 3.22.4).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record_everyday.py

Run it as `record.py` says. It writes `everyday.txt` beside itself, one case per five lines: a
header `kind shape key=value...`, the input in C order, a first and a second extra input in C
order or `-`, and the result in C order, its shape first. 20 random cases of each kind:

- `rank_filter`, `median_filter` and `percentile_filter`, with a size on lines and images and
  with a footprint on images;
- `gaussian_order`, a `gaussian_filter` with a derivative order and a sigma for each axis,
  `sobel`, `prewitt`, `laplace`, `gaussian_laplace` and `gaussian_gradient_magnitude`;
- `binary_erosion`, `binary_opening`, `binary_closing` with random structures, iterations, masks,
  border values and origins, `binary_fill_holes`, and `grey_erosion`, `grey_opening` and
  `grey_closing` with a size, a footprint or a structure;
- `shift` and `rotate` with every spline order and boundary mode;
- `center_of_mass` of an image, of its labelled pixels, of one label and of a list of labels;
- `distance_transform_edt` with and without `sampling`.

Every float is written with `repr`, so it reads back to the same bits.
"""

import os
import pathlib
import warnings

import numpy as np
import scipy
from scipy import ndimage

SEED = 3224  # the random cases, for row 3.22.4
CASES = 20  # of each kind
MODES = ["reflect", "constant", "nearest", "mirror", "wrap", "grid-mirror", "grid-constant",
         "grid-wrap"]
RANKS = ["rank_filter", "median_filter", "percentile_filter"]
EDGES = ["gaussian_order", "sobel", "prewitt", "laplace", "gaussian_laplace",
         "gaussian_gradient_magnitude"]
BINARY = ["binary_erosion", "binary_opening", "binary_closing"]
GREY = ["grey_erosion", "grey_opening", "grey_closing"]
OTHERS = ["binary_fill_holes", "shift", "rotate", "center_of_mass", "distance_transform_edt"]
HERE = pathlib.Path(__file__).parent


def text(values):
    """Values in C order, one line, `-` for none."""
    flat = np.asarray(values, dtype=np.float64).ravel()
    return " ".join(repr(float(value)) for value in flat) if flat.size else "-"


def shape_text(data):
    """`1 n` or `2 rows columns`."""
    return " ".join(str(part) for part in (data.ndim, *data.shape))


def origin_for(rng, size):
    """A random origin SciPy accepts for a window of `size`."""
    return int(rng.integers(-(size // 2), (size - 1) // 2 + 1))


def element(rng, largest):
    """A random footprint of up to `largest` points a side, with at least one True."""
    points = rng.random((int(rng.integers(1, largest)), int(rng.integers(1, largest)))) < 0.6
    points.flat[rng.integers(points.size)] = True
    return points


def rank_case(rng, kind, case):
    """A rank filter: a line, an image with a size or an image with a footprint."""
    form = case % 3
    shape = (int(rng.integers(1, 40)),) if form == 0 else (int(rng.integers(1, 9)),
                                                          int(rng.integers(1, 9)))
    data = np.round(rng.normal(0.0, 3.0, shape), 1)
    options = {"mode": MODES[rng.integers(8)], "cval": float(np.round(rng.normal(), 1))}
    footprint = None
    if form == 2:
        footprint = element(rng, 6)
        options |= {"origin": origin_for(rng, min(footprint.shape))}
        count = int(footprint.sum())
    else:
        size = int(rng.integers(1, 12 if form == 0 else 6))
        options |= {"size": size, "origin": origin_for(rng, size)}
        count = size if form == 0 else size * size
    keys = dict(options)
    if kind == "rank_filter":
        options["rank"] = keys["rank"] = int(rng.integers(-count, count))
    if kind == "percentile_filter":
        keys["percentile"] = float(np.round(rng.uniform(-100.0, 100.0), 1))
        options["percentile"] = keys["percentile"]
    if footprint is not None:
        options["footprint"] = footprint
        keys["footprint"] = f"{footprint.shape[0]}x{footprint.shape[1]}"
    if form == 0:
        # SciPy's own loop for a line reads memory it never set when the window is longer than
        # the line, so the line is filtered as an image of one row.
        options |= {"size": (1, size), "origin": (0, keys["origin"])}
        return data, keys, "-", "-", getattr(ndimage, kind)(data[None], **options)[0]
    extra = "-" if footprint is None else text(footprint)
    return data, keys, extra, "-", getattr(ndimage, kind)(data, **options)


def edge_case(rng, kind, _case):
    """An edge filter or a derivative of the Gaussian."""
    data = np.round(rng.normal(0.0, 10.0, (int(rng.integers(1, 9)), int(rng.integers(1, 9)))), 3)
    keys = {"mode": MODES[rng.integers(8)], "cval": float(np.round(rng.normal(), 1))}
    if kind == "laplace":
        return data, keys, "-", "-", ndimage.laplace(data, **keys)
    if kind in ("sobel", "prewitt"):
        keys["axis"] = int(rng.integers(-2, 2))
        return data, keys, "-", "-", getattr(ndimage, kind)(data, **keys)
    sigma = [float(part) for part in np.round(rng.uniform(0.3, 2.0, 2), 2)]
    keys["truncate"] = float(np.round(rng.uniform(2.0, 4.5), 1))
    if kind == "gaussian_order":
        order = [int(part) for part in rng.integers(0, 4, 2)]
        result = ndimage.gaussian_filter(data, sigma, order, **keys)
        return data, keys, text(sigma), text(order), result
    return data, keys, text(sigma), "-", getattr(ndimage, kind)(data, sigma, **keys)


def binary_case(rng, kind, _case):
    """An erosion, opening or closing of a mask, or its holes filled. Repeating until nothing
    changes ends for certain only when a pixel is part of its own neighbourhood."""
    data = rng.random((int(rng.integers(1, 12)), int(rng.integers(1, 12)))) < 0.7
    structure = element(rng, 4)
    keys = {"origin": origin_for(rng, min(structure.shape))}
    if kind == "binary_fill_holes":
        data = rng.random(data.shape) < 0.5
        keys["origin"] = 0
        structure[structure.shape[0] // 2, structure.shape[1] // 2] = True
        result = ndimage.binary_fill_holes(data, structure, **keys)
        mask = None
    else:
        keys |= {"iterations": int(rng.choice([1, 1, 2, 3, 0])),
                 "border_value": int(rng.integers(0, 2))}
        if keys["iterations"] == 0:
            keys["origin"] = 0
            structure[structure.shape[0] // 2, structure.shape[1] // 2] = True
        mask = rng.random(data.shape) < 0.8 if rng.random() < 0.4 else None
        # SciPy's shortcut for repeats now and then sets a pixel that single dilations do not.
        result = getattr(ndimage, kind)(data, structure, mask=mask, brute_force=True, **keys)
    keys["structure"] = f"{structure.shape[0]}x{structure.shape[1]}"
    return data, keys, text(structure), "-" if mask is None else text(mask), result


def grey_case(rng, kind, case):
    """A grey erosion, opening or closing by a size, a footprint or a structure."""
    data = np.round(rng.normal(0.0, 10.0, (int(rng.integers(1, 9)), int(rng.integers(1, 9)))), 2)
    keys = {"mode": MODES[rng.integers(8)], "cval": float(np.round(rng.normal(), 1))}
    function = getattr(ndimage, kind)
    if case % 3 == 0:
        keys["size"] = int(rng.integers(1, 6))
        keys["origin"] = origin_for(rng, keys["size"])
        return data, keys, "-", "-", function(data, **keys)
    points = element(rng, 5)
    keys["origin"] = origin_for(rng, min(points.shape))
    name = "footprint"
    if case % 3 == 2:
        name = "structure"
        points = np.round(rng.uniform(-2.0, 2.0, points.shape), 1)
    result = function(data, **{name: points}, **keys)
    keys[name] = f"{points.shape[0]}x{points.shape[1]}"
    return data, keys, text(points), "-", result


def other_case(rng, kind, case):
    """A shift, a rotation, a centre of mass or a distance transform."""
    shape = (int(rng.integers(2, 10)), int(rng.integers(2, 10)))
    data = np.round(rng.normal(3.0, 5.0, shape), 2)
    keys = {"order": int(rng.integers(0, 6)), "mode": MODES[rng.integers(8)],
            "cval": float(np.round(rng.normal(), 1)), "prefilter": bool(rng.random() < 0.8)}
    if kind == "shift":
        by = [float(part) for part in np.round(rng.normal(0.0, 2.0, 2), case % 3)]
        return data, keys, text(by), "-", ndimage.shift(data, by, **keys)
    if kind == "rotate":
        keys["reshape"] = bool(rng.random() < 0.7)
        angle = float(np.round(rng.uniform(-400.0, 400.0), 2)) if case % 4 else 90.0 * (case // 4)
        return data, keys, text([angle]), "-", ndimage.rotate(data, angle, **keys)
    if kind == "center_of_mass":
        labels = rng.integers(0, 4, shape)
        form = case % 4
        index = [[], [], [2], [3, 1, 0, 7]][form]
        arguments = [(), (labels,), (labels, 2), (labels, index)][form]
        with np.errstate(invalid="ignore", divide="ignore"):
            result = np.asarray(ndimage.center_of_mass(data, *arguments))
        return data, {"form": form}, text(labels), text(index), np.atleast_2d(result)
    mask = rng.random(shape) < [0.6, 0.95, 0.9, 1.0][case % 4]
    sampling = [float(part) for part in np.round(rng.uniform(0.2, 3.0, 2), 2)]
    if case % 8 < 4:
        return mask, {}, "-", "-", ndimage.distance_transform_edt(mask)
    result = ndimage.distance_transform_edt(mask, sampling=sampling)
    return mask, {}, text(sampling), "-", result


def main():
    """Writes the file."""
    assert scipy.__version__ == "1.18.1"
    assert "X86_V4" in os.environ.get("NPY_DISABLE_CPU_FEATURES", "")
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(SEED)
    makers = ([(kind, rank_case) for kind in RANKS] + [(kind, edge_case) for kind in EDGES]
              + [(kind, binary_case) for kind in [*BINARY, OTHERS[0]]]
              + [(kind, grey_case) for kind in GREY]
              + [(kind, other_case) for kind in OTHERS[1:]])
    lines = []
    for kind, maker in makers:
        for case in range(CASES):
            data, keys, first, second, result = maker(rng, kind, case)
            header = "".join(f" {key}={value}" for key, value in keys.items())
            lines += [f"{kind} {shape_text(data)}{header}", text(data), first, second,
                      f"{shape_text(result)} {text(result)}"]
    (HERE / "everyday.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")


main()

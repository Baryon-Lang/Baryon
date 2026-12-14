"""Record SciPy 1.18.1's `scipy.ndimage` for the tests of Baryon's `ndimage` module (roadmap
3.22.1).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with SciPy 1.18.1 and NumPy 2.5.5 installed. The variable turns off NumPy's AVX-512
code, whose `exp` can round the last bit differently from the C library's, so the Gaussian
filters are what NumPy gives on any other processor; the script checks that it is off. It
writes, beside itself, one case per four lines: a header `kind shape key=value...`, the input
in C order, an extra input in C order or `-`, and the result in C order. The kinds:

- `filters.txt`: 240 cases of `correlate1d`, `convolve1d`, `correlate`, `convolve`,
  `gaussian_filter1d`, `gaussian_filter`, `uniform_filter1d`, `uniform_filter`,
  `maximum_filter1d`, `minimum_filter1d`, `maximum_filter`, `minimum_filter` (a size or a
  footprint) and `generic_filter` with `chain` below, on random lines and images holding NaN,
  infinite values and signed zeros, with every boundary mode, random origins, and windows
  wider than the image.
- `morphology.txt`: 120 cases of `binary_dilation` (random structures, iterations, masks,
  border values and origins), `grey_dilation` (a size, a footprint or a structure), `label`
  with both connectivities, `find_objects` (four indices per label, `-1` for a missing one)
  and `sum_labels` (all labelled pixels, one label, and a list of labels).
- `interpolation.txt`: 200 cases of `spline_filter`, `spline_filter1d`, `map_coordinates`,
  `zoom` and `affine_transform` with every spline order and boundary mode, with and without
  `prefilter`, coordinates past the edges, and diagonal, 2 by 2, 2 by 3 and 3 by 3 matrices.

Every float is written with `repr`, so it reads back to the same bits.
"""

import os
import pathlib
import warnings

import numpy as np
import scipy
from scipy import ndimage

SEED = 3221  # the random cases, for row 3.22.1
FILTER_MODES = ["reflect", "constant", "nearest", "mirror", "wrap", "grid-mirror",
                "grid-constant", "grid-wrap"]
SPLINE_MODES = FILTER_MODES
HERE = pathlib.Path(__file__).parent


def chain(values):
    """The function `generic_filter` is tested with: order-sensitive, so the footprint's
    values must arrive in SciPy's order."""
    total = 0.0
    for value in values:
        total = total * 0.5 + float(value)
    return total


def text(values):
    """Values in C order, one line."""
    flat = np.asarray(values, dtype=np.float64).ravel()
    if flat.size == 0:
        return "-"
    return " ".join(repr(float(value)) for value in flat)


def image(rng, shape, special=True):
    """Random data of `shape`, with a few NaN, infinite and negative-zero values."""
    data = np.round(rng.normal(0.0, 10.0, shape), 3)
    if special:
        for value in (np.nan, np.inf, -np.inf, -0.0):
            if rng.random() < 0.25:
                data.flat[rng.integers(data.size)] = value
    return data


def shape_text(data):
    """`1 n` or `2 rows columns`."""
    return " ".join(str(part) for part in (data.ndim, *data.shape))


def origin_for(rng, size):
    """A random origin SciPy accepts for a window of `size`."""
    return int(rng.integers(-(size // 2), (size - 1) // 2 + 1))


def filters(rng):
    """The filter cases."""
    kinds = ["correlate1d", "convolve1d", "correlate", "convolve", "gaussian_filter1d",
             "gaussian_filter", "uniform_filter1d", "uniform_filter", "maximum_filter1d",
             "minimum_filter1d", "maximum_filter", "minimum_filter", "maximum_footprint",
             "minimum_footprint", "generic_filter", "generic_footprint"]
    lines = []
    for case in range(240):
        kind = kinds[case % len(kinds)]
        mode = FILTER_MODES[rng.integers(len(FILTER_MODES))]
        cval = float(np.round(rng.normal(0.0, 5.0), 2))
        line = kind.endswith("1d") and rng.random() < 0.4
        shape = (int(rng.integers(1, 12)),) if line else (int(rng.integers(1, 8)),
                                                          int(rng.integers(1, 9)))
        data = image(rng, shape, special=not kind.startswith("generic"))
        axis = -1 if line else int(rng.integers(-2, 2))
        extra = "-"
        keys = f"mode={mode} cval={cval!r}"
        if kind in ("correlate1d", "convolve1d"):
            weights = np.round(rng.normal(0.0, 1.0, int(rng.integers(1, 8))), 3)
            if rng.random() < 0.3:
                weights = np.concatenate([weights, weights[-2::-1]])
            origin = origin_for(rng, weights.size)
            function = getattr(ndimage, kind)
            result = function(data, weights, axis=axis, mode=mode, cval=cval, origin=origin)
            keys += f" axis={axis} origin={origin}"
            extra = text(weights)
        elif kind in ("correlate", "convolve"):
            weights = np.round(rng.normal(0.0, 1.0, (int(rng.integers(1, 5)),
                                                     int(rng.integers(1, 5)))), 3)
            weights[rng.random(weights.shape) < 0.2] = 0.0
            origin = origin_for(rng, min(weights.shape))
            function = getattr(ndimage, kind)
            result = function(data, weights, mode=mode, cval=cval, origin=origin)
            keys += f" origin={origin} weights={weights.shape[0]}x{weights.shape[1]}"
            extra = text(weights)
        elif kind.startswith("gaussian"):
            sigma = float(np.round(rng.uniform(0.0, 3.0), 3))
            truncate = float(np.round(rng.uniform(1.0, 4.5), 2))
            radius = int(rng.integers(0, 6)) if rng.random() < 0.3 else None
            if kind == "gaussian_filter1d":
                result = ndimage.gaussian_filter1d(data, sigma, axis=axis, mode=mode,
                                                   cval=cval, truncate=truncate,
                                                   radius=radius)
                keys += f" axis={axis}"
            else:
                result = ndimage.gaussian_filter(data, sigma, mode=mode, cval=cval,
                                                 truncate=truncate, radius=radius)
            keys += f" sigma={sigma!r} truncate={truncate!r} radius={radius}"
        elif kind in ("uniform_filter1d", "maximum_filter1d", "minimum_filter1d"):
            size = int(rng.integers(1, 9))
            origin = origin_for(rng, size)
            function = getattr(ndimage, kind)
            result = function(data, size, axis=axis, mode=mode, cval=cval, origin=origin)
            keys += f" axis={axis} size={size} origin={origin}"
        elif kind in ("uniform_filter", "maximum_filter", "minimum_filter", "generic_filter"):
            size = int(rng.integers(1, 7))
            origin = origin_for(rng, size)
            if kind == "generic_filter":
                result = ndimage.generic_filter(data, chain, size=size, mode=mode, cval=cval,
                                                origin=origin)
            else:
                function = getattr(ndimage, kind)
                result = function(data, size, mode=mode, cval=cval, origin=origin)
            keys += f" size={size} origin={origin}"
        else:
            footprint = rng.random((int(rng.integers(1, 5)), int(rng.integers(1, 5)))) < 0.6
            footprint.flat[rng.integers(footprint.size)] = True
            origin = origin_for(rng, min(footprint.shape))
            if kind == "generic_footprint":
                result = ndimage.generic_filter(data, chain, footprint=footprint, mode=mode,
                                                cval=cval, origin=origin)
            else:
                function = getattr(ndimage, kind.replace("footprint", "filter"))
                result = function(data, footprint=footprint, mode=mode, cval=cval,
                                  origin=origin)
            keys += f" origin={origin} footprint={footprint.shape[0]}x{footprint.shape[1]}"
            extra = text(footprint)
        lines += [f"{kind} {shape_text(data)} {keys}", text(data), extra, text(result)]
    return lines


def morphology(rng):
    """The morphology and measurement cases."""
    kinds = ["binary_dilation", "grey_size", "grey_footprint", "grey_structure", "label",
             "find_objects", "sum_labels"]
    lines = []
    for case in range(120):
        kind = kinds[case % len(kinds)]
        shape = (int(rng.integers(1, 9)), int(rng.integers(1, 10)))
        keys = ""
        extra = "-"
        if kind == "binary_dilation":
            data = (rng.random(shape) < 0.2).astype(np.float64)
            structure = rng.random((int(rng.integers(1, 4)), int(rng.integers(1, 4)))) < 0.6
            structure.flat[rng.integers(structure.size)] = True
            iterations = int(rng.choice([1, 1, 2, 3, 0, -1]))
            border = int(rng.integers(0, 2))
            origin = origin_for(rng, min(structure.shape))
            mask = rng.random(shape) < 0.8 if rng.random() < 0.4 else None
            result = ndimage.binary_dilation(data.astype(bool), structure, iterations, mask,
                                             border_value=border, origin=origin)
            masked = "None" if mask is None else text(mask)
            keys = (f"iterations={iterations} border={border} origin={origin} "
                    f"structure={structure.shape[0]}x{structure.shape[1]}")
            extra = text(structure) + " | " + masked
        elif kind.startswith("grey"):
            data = image(rng, shape, special=False)
            mode = FILTER_MODES[rng.integers(len(FILTER_MODES))]
            cval = float(np.round(rng.normal(0.0, 5.0), 2))
            keys = f"mode={mode} cval={cval!r}"
            if kind == "grey_size":
                size = int(rng.integers(1, 6))
                origin = origin_for(rng, size)
                result = ndimage.grey_dilation(data, size=size, mode=mode, cval=cval,
                                               origin=origin)
                keys += f" size={size} origin={origin}"
            else:
                element = rng.random((int(rng.integers(1, 4)), int(rng.integers(1, 4))))
                origin = origin_for(rng, min(element.shape))
                if kind == "grey_footprint":
                    element = element < 0.6
                    element.flat[rng.integers(element.size)] = True
                    result = ndimage.grey_dilation(data, footprint=element, mode=mode,
                                                   cval=cval, origin=origin)
                else:
                    element = np.round(element * 4.0 - 2.0, 2)
                    result = ndimage.grey_dilation(data, structure=element, mode=mode,
                                                   cval=cval, origin=origin)
                keys += f" origin={origin} element={element.shape[0]}x{element.shape[1]}"
                extra = text(element)
        else:
            data = np.round(rng.normal(0.0, 10.0, shape), 3)
            data[rng.random(shape) < 0.45] = 0.0
            connectivity = int(rng.integers(1, 3))
            structure = ndimage.generate_binary_structure(2, connectivity)
            labels, count = ndimage.label(data, structure)
            keys = f"connectivity={connectivity} count={count}"
            if kind == "label":
                result = labels
            elif kind == "find_objects":
                largest = int(rng.integers(0, count + 3))
                found = ndimage.find_objects(labels, max_label=largest)
                result = []
                for item in found:
                    if item is None:
                        result += [-1, -1, -1, -1]
                    else:
                        result += [item[0].start, item[0].stop, item[1].start, item[1].stop]
                keys += f" max_label={largest}"
            else:
                choice = int(rng.integers(0, 3))
                if choice == 0:
                    result = [ndimage.sum_labels(data, labels)]
                    keys += " index=None"
                elif choice == 1:
                    index = int(rng.integers(0, count + 2))
                    result = [ndimage.sum_labels(data, labels, index)]
                    keys += f" index={index}"
                else:
                    index = [int(value) for value in rng.integers(0, count + 2, 4)]
                    result = ndimage.sum_labels(data, labels, index)
                    keys += " index=" + ",".join(str(value) for value in index)
        lines += [f"{kind} {shape_text(data)} {keys}".rstrip(), text(data), extra,
                  text(result)]
    return lines


def interpolation(rng):
    """The interpolation cases."""
    kinds = ["spline_filter", "spline_filter1d", "map_coordinates", "zoom", "zoom_pair",
             "affine_diagonal", "affine_matrix", "affine_homogeneous"]
    lines = []
    for case in range(200):
        kind = kinds[case % len(kinds)]
        shape = (int(rng.integers(1, 8)), int(rng.integers(1, 9)))
        data = image(rng, shape, special=False)
        mode = SPLINE_MODES[rng.integers(len(SPLINE_MODES))]
        cval = float(np.round(rng.normal(0.0, 5.0), 2))
        prefilter = bool(rng.random() < 0.75)
        keys = f"mode={mode} cval={cval!r} prefilter={int(prefilter)}"
        extra = "-"
        if kind.startswith("spline"):
            order = int(rng.integers(2, 6))
            keys = f"mode={mode} order={order}"
            if kind == "spline_filter":
                result = ndimage.spline_filter(data, order, mode=mode)
            else:
                axis = int(rng.integers(-2, 2))
                result = ndimage.spline_filter1d(data, order, axis, mode=mode)
                keys += f" axis={axis}"
            lines += [f"{kind} {shape_text(data)} {keys}", text(data), extra, text(result)]
            continue
        order = int(rng.integers(0, 6))
        keys += f" order={order}"
        if kind == "map_coordinates":
            count = int(rng.integers(1, 12))
            coordinates = np.round(np.stack([
                rng.uniform(-3.0, shape[0] + 2.0, count),
                rng.uniform(-3.0, shape[1] + 2.0, count),
            ]), 3)
            coordinates[:, rng.random(count) < 0.2] = np.round(coordinates[:, 0:1])
            result = ndimage.map_coordinates(data, coordinates, order=order, mode=mode,
                                             cval=cval, prefilter=prefilter)
            keys += f" count={count}"
            extra = text(coordinates)
        elif kind.startswith("zoom"):
            grid = bool(rng.random() < 0.4)
            factors = np.round(rng.uniform(0.3, 2.6, 2), 2)
            if kind == "zoom":
                factors[1] = factors[0]
            if rng.random() < 0.1:
                factors[:] = 1.0
            result = ndimage.zoom(data, tuple(factors), order=order, mode=mode, cval=cval,
                                  prefilter=prefilter, grid_mode=grid)
            keys += f" zoom={float(factors[0])!r},{float(factors[1])!r} grid_mode={int(grid)}"
        else:
            output_shape = (int(rng.integers(1, 8)), int(rng.integers(1, 9)))
            offset = np.round(rng.uniform(-2.0, 2.0, 2), 2)
            if kind == "affine_diagonal":
                matrix = np.round(rng.uniform(0.3, 1.8, 2), 2)
            elif kind == "affine_matrix":
                matrix = np.round(rng.uniform(-1.2, 1.2, (2, 2)), 2)
            else:
                matrix = np.zeros((3, 3))
                matrix[:2, :2] = np.round(rng.uniform(-1.2, 1.2, (2, 2)), 2)
                matrix[:2, 2] = offset
                matrix[2, 2] = 1.0
                if rng.random() < 0.5:
                    matrix = matrix[:2]
            result = ndimage.affine_transform(data, matrix, offset, output_shape,
                                              order=order, mode=mode, cval=cval,
                                              prefilter=prefilter)
            shape_of = "x".join(str(part) for part in matrix.shape)
            keys += (f" offset={float(offset[0])!r},{float(offset[1])!r} output={output_shape[0]}x"
                     f"{output_shape[1]} matrix={shape_of}")
            extra = text(matrix)
        lines += [f"{kind} {shape_text(data)} {keys}", text(data), extra, text(result)]
    return lines


def main():
    """Checks the versions and NumPy's settings, then writes the three files."""
    assert scipy.__version__ == "1.18.1", scipy.__version__
    assert np.__version__ == "2.5.5", np.__version__
    disabled = os.environ.get("NPY_DISABLE_CPU_FEATURES", "").split()
    assert {"X86_V4", "AVX512_ICL", "AVX512_SPR"} <= set(disabled), "turn AVX-512 off"
    warnings.simplefilter("ignore", UserWarning)  # zoom's advice on grid_mode's modes
    rng = np.random.default_rng(SEED)
    for name, build in (("filters", filters), ("morphology", morphology),
                        ("interpolation", interpolation)):
        lines = build(rng)
        (HERE / f"{name}.txt").write_text("\n".join(lines) + "\n")


main()

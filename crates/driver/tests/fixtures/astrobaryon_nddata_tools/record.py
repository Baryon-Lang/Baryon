"""Records AstroPy 8.0.3's block functions, `add_array`, `subpixel_indices`, bit flags,
`discretize_model` and `kernel_arithmetics` for `tools.byn` to check AstroBaryon's against, in
`tools.txt` (roadmap 4.2.15.6).

Run with AstroPy 8.0.3 and NumPy 2.5.5 on Baryon's correctly rounded functions:
`../rounded/README.md` gives the variables to set. Each line is one case, its parts split by
" ; ": the kind of case, then its inputs, then AstroPy's results or `error` and AstroPy's message.
A number is Python's shortest text for it, an array is its elements row after row, and an image
has its number of rows first.
"""

from pathlib import Path

import numpy as np
from astropy.convolution import Kernel1D, Kernel2D, discretize_model, kernel_arithmetics
from astropy.modeling.models import Gaussian1D, Gaussian2D
from astropy.nddata import (
    add_array,
    bitfield_to_boolean_mask,
    block_reduce,
    block_replicate,
    interpret_bit_flags,
    reshape_as_blocks,
)
from astropy.nddata.utils import subpixel_indices

NAMES = {"CR": 1, "HOT": 2, "CLOUDY": 4, "RAINY": 8, "DEAD": 16}


def words(values):
    """The numbers `values` as text, an image's rows first."""
    values = np.asarray(values)
    head = [str(values.shape[0])] if values.ndim == 2 else []
    return " ".join(head + [repr(float(v)) for v in values.ravel()])


def line(out, *parts):
    """Adds one case to `out`: each part is text or numbers."""
    out.append(" ; ".join(part if isinstance(part, str) else words(part) for part in parts))


def result(call):
    """What `call` returns, or `error` and its message."""
    try:
        return words(call())
    except ValueError as error:
        return "error " + str(error)


def image(rng, rows, columns):
    """An image of values over six powers of ten."""
    return rng.normal(size=(rows, columns)) * 10.0 ** rng.uniform(-3, 3, (rows, columns))


def block_case(rng, out):
    """An image and a line reduced and replicated by blocks, and the image cut into them."""
    data = image(rng, int(rng.integers(1, 12)), int(rng.integers(1, 24)))
    size = (int(rng.integers(1, 5)), int(rng.integers(1, 13)))
    row = data[0]
    small = data[: min(3, len(data)), :4]
    line(out, "reduce", data, list(size), block_reduce(data, size),
         block_reduce(data, size, func=np.max), block_reduce(row, size[1]),
         block_reduce(row, size[1], func=np.max), result(
             lambda: reshape_as_blocks(data, size).ravel()))
    line(out, "replicate", small, list(size), block_replicate(small, size),
         block_replicate(small, size, conserve_sum=False), block_replicate(row, size[1]),
         block_replicate(row, size[1], conserve_sum=False))


def place_case(rng, out):
    """A small image added to a large one, and the parts of a pixel positions fall in."""
    large = image(rng, int(rng.integers(3, 9)), int(rng.integers(3, 9)))
    small = image(rng, int(rng.integers(1, 5)), int(rng.integers(1, 5)))
    position = [float(v) for v in np.round(rng.uniform(-3, 10, 2), 1)]
    line(out, "add", large, small, position,
         result(lambda: add_array(large.copy(), small, tuple(position))))
    points = np.round(rng.uniform(-9, 9, 6), 2)
    parts = int(rng.integers(1, 9))
    line(out, "subpixel", points, [parts], subpixel_indices(points, parts))


def flags_case(rng, out):
    """Flags as numbers, names and a list, and the mask of an image and a line of them."""
    chosen = [str(name) for name in rng.permutation(list(NAMES))[: rng.integers(1, 5)]]
    separator = str(rng.choice([",", "+", "|", " , "]))
    named = separator.join(chosen)
    if rng.random() < 0.4:
        named = f"({named})"
    if rng.random() < 0.5:
        named = "~" + named
    numbered = named
    for name, value in NAMES.items():
        numbered = numbered.replace(name, str(value))
    flip = bool(rng.random() < 0.5)
    good = bool(rng.random() < 0.5)
    values = [NAMES[name] for name in chosen]
    quality = rng.integers(-3, 40, (3, 5))
    line(out, "flags", named, numbered, " ".join(chosen), [flip, good], quality,
         [interpret_bit_flags(named, flag_name_map=NAMES), interpret_bit_flags(numbered),
          interpret_bit_flags(values, flip_bits=flip), interpret_bit_flags(sum(values), flip)],
         bitfield_to_boolean_mask(quality, named, good_mask_value=good, flag_name_map=NAMES),
         bitfield_to_boolean_mask(quality, values, flip_bits=flip, good_mask_value=good),
         bitfield_to_boolean_mask(quality, sum(values), flip_bits=flip, good_mask_value=good),
         bitfield_to_boolean_mask(quality, good_mask_value=good),
         bitfield_to_boolean_mask(quality, None, good_mask_value=good))


def model_case(rng, out):
    """A star along a line and on an image, over ranges that start anywhere."""
    mode = str(rng.choice(["center", "linear_interp", "oversample", "nearest"], p=[
        0.3, 0.3, 0.35, 0.05]))
    factor = int(rng.integers(1, 12))
    first = [float(v) for v in np.round(rng.uniform(-6, 2, 2), int(rng.integers(0, 3)))]
    spans = [(start, start + int(rng.integers(-1, 9))) for start in first]
    sizes = [float(v) for v in rng.uniform(0.4, 3.0, 4)]
    line(out, "model", mode, [factor], [*spans[0], *spans[1]], sizes,
         result(lambda: discretize_model(
             Gaussian1D(sizes[0], sizes[1], sizes[2]), spans[0], mode=mode, factor=factor)),
         result(lambda: discretize_model(
             Gaussian2D(sizes[0], sizes[1], 0.0, sizes[2], sizes[3], 0.4), spans[0],
             y_range=spans[1], mode=mode, factor=factor)))


def kernel_case(rng, out):
    """Two kernels added, subtracted and scaled."""
    first = rng.normal(size=(2 * int(rng.integers(0, 4)) + 1, 2 * int(rng.integers(0, 4)) + 1))
    second = rng.normal(size=(2 * int(rng.integers(0, 2)) + 1, 2 * int(rng.integers(0, 2)) + 1))
    scale = float(rng.uniform(-2, 2))
    parts = []
    for kind, a, b in [(Kernel2D, first, second), (Kernel1D, first[0], second[0])]:
        for operation in ["add", "sub"]:
            pair = (kind(array=a), kind(array=b))
            parts.append(result(lambda p=pair, o=operation: kernel_arithmetics(*p, o).array))
        # AstroPy scales the kernel it is given too, and with it the array it was made of.
        parts.append(kernel_arithmetics(kind(array=a.copy()), scale, "mul").array)
    line(out, "kernel", first, second, [scale], *parts)


def main():
    """Writes 24 cases of each kind."""
    rng = np.random.default_rng(42156)
    out = []
    for _ in range(24):
        for case in [block_case, place_case, flags_case, model_case, kernel_case]:
            case(rng, out)
    Path(__file__).with_name("tools.txt").write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()

"""Records AstroPy 8.0.3's `CCDData` arithmetic for `arithmetic.byn` to check Baryon's against
(roadmap 4.2.15.5).

Usage: python3 -I arithmetic.py

It writes `arithmetic.txt`: 400 random cases from a fixed seed, eleven lines each. The first is
`operation|unit|unit|kind|kind|propagate|correlation|operand|rows|columns|rows|columns`, with a
kind of uncertainty `std`, `var`, `ivar` or `-` for each image, `propagate` true, false or None,
and the second operand an `image`, an `array` or a `number`. The next six are the first image's
pixels, uncertainty and mask, then the second's, `None` for none. The last four are the result:
`unit|kind|unit of the uncertainty`, or `error` when AstroPy raises, then its pixels,
uncertainty and mask.

Left out, since `docs/reference/astrobaryon-nddata.md` lists them as differences: a correlation
when only one image of a product has an uncertainty, where AstroPy stops with
`UnboundLocalError`, and a smaller image's mask or uncertainty in a sum with a larger one, which
AstroPy leaves in the smaller shape or refuses. `converted.py` has the sums of images in two
units.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import random
import warnings
from pathlib import Path

import numpy as np
from astropy.nddata import CCDData, InverseVariance, StdDevUncertainty, VarianceUncertainty

warnings.simplefilter("ignore")
np.seterr(all="ignore")

KINDS = {"std": StdDevUncertainty, "var": VarianceUncertainty, "ivar": InverseVariance}
UNITS = ["adu", "electron", "erg / (s cm2)", "", "adu / s", "Jy", "2 adu", "km(1/2)"]
OPERATIONS = ["add", "subtract", "multiply", "divide"]


def numbers(array):
    """An array on one line, `None` for none."""
    return "None" if array is None else " ".join(repr(float(v)) for v in np.ravel(array))


def flags(mask):
    """A mask on one line, `None` for none."""
    return "None" if mask is None else " ".join(str(int(v)) for v in np.ravel(mask))


def image(draw, shape):
    """Random pixels of every size and sign, one in 40 of them 0."""
    size = 10.0 ** draw.uniform(-6, 9)
    values = np.array([draw.gauss(0.4, 1.0) * size for _ in range(shape[0] * shape[1])])
    zero = np.array([draw.random() < 0.025 for _ in values])
    return np.where(zero, 0.0, values).reshape(shape)


def case(draw, count):
    """The eleven lines of one random case."""
    operation = OPERATIONS[count % 4]
    first = second = (draw.randint(1, 4), draw.randint(1, 5))
    operand = draw.choice(["image"] * 5 + ["array", "number"])
    smaller = operand != "number" and draw.random() < 0.15
    if operand == "number":
        second = (1, 1)
    elif smaller:
        second = draw.choice([(1, first[1]), (first[0], 1), (1, 1)])
    unit = draw.choice(UNITS)
    other = unit if operation in ("add", "subtract") and draw.random() < 0.9 else None
    other = draw.choice(UNITS) if other is None else other
    if operand != "image":
        other = ""
        if operation in ("add", "subtract"):
            unit = ""
    if operation in ("add", "subtract") and {unit, other} == {"adu", "2 adu"}:
        other = "electron"
    kind = draw.choice(["std", "std", "var", "ivar"])
    kinds = [kind if draw.random() < 0.8 else "-", kind if draw.random() < 0.8 else "-"]
    if draw.random() < 0.05:
        kinds[1] = draw.choice(list(KINDS))
    if operand != "image" or (smaller and operation in ("add", "subtract")):
        kinds[1] = "-"
    masks = [draw.random() < 0.5, draw.random() < 0.5 and operand == "image" and not smaller]
    correlation = draw.choice([0.0, 0.0, 0.5, -0.25, 1.0]) if operand == "image" else 0.0
    if "-" in kinds and operation in ("multiply", "divide"):
        correlation = 0.0
    propagate = draw.choice([True] * 8 + [False, None])
    if smaller and not propagate:
        propagate = True
    made = []
    lines = []
    for shape, text, uncertain, masked in zip([first, second], [unit, other], kinds, masks):
        data = image(draw, shape)
        spread = None if uncertain == "-" else abs(image(draw, shape))
        mask = None
        if masked:
            mask = np.array([draw.random() < 0.3 for _ in range(data.size)]).reshape(shape)
        lines += [numbers(data), numbers(spread), flags(mask)]
        uncertainty = None if spread is None else KINDS[uncertain](spread)
        made.append(CCDData(data, unit=text, uncertainty=uncertainty, mask=mask))
    header = [operation, unit, other, *kinds, propagate, correlation, operand, *first, *second]
    lines.insert(0, "|".join(str(field) for field in header))
    if operand == "array":
        made[1] = made[1].data
    elif operand == "number":
        made[1] = float(made[1].data[0, 0])
    try:
        out = getattr(made[0], operation)(
            made[1], propagate_uncertainties=propagate, uncertainty_correlation=correlation
        )
    except Exception as error:
        # AstroPy raises its own exceptions for units and kinds that do not go together.
        assert type(error).__name__ in (
            "UnitConversionError", "IncompatibleUncertaintiesException",
        ), error
        return lines + ["error", "None", "None", "None"]
    spread = out.uncertainty
    kind = "-|-" if spread is None else f"{spread.uncertainty_type}|{spread.unit}"
    array = None if spread is None else spread.array
    return lines + [f"{out.unit}|{kind}", numbers(out.data), numbers(array), flags(out.mask)]


def main():
    """Writes `arithmetic.txt`."""
    draw = random.Random(42155)
    lines = []
    for count in range(400):
        lines += case(draw, count)
    (Path(__file__).parent / "arithmetic.txt").write_text("\n".join(lines) + "\n")


main()

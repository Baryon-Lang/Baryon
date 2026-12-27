"""Writes `ref.txt`, what AstroPy 8.0.3 gives for the program `ref.byn` (roadmap 4.2.15.9).

Run it in this folder: `python ref.py`."""

import warnings
from pathlib import Path

import numpy as np
from astropy.io import fits
from astropy.nddata import InverseVariance, NDDataRef, StdDevUncertainty
from astropy.nddata import UnknownUncertainty, VarianceUncertainty
from astropy.units import UnitConversionError
from astropy.wcs import WCS

LINES = []
KINDS = {
    "std": StdDevUncertainty, "var": VarianceUncertainty, "ivar": InverseVariance,
    "unknown": UnknownUncertainty,
}


def show(*parts):
    """Adds a line of `parts`, as `print` writes them."""
    LINES.append(" ".join(str(part) for part in parts))


def quoted(unit):
    """`unit` as `ref.byn` prints it."""
    return "None" if unit is None else f"'{unit}'"


def shown(name, image):
    """Every part of `image`."""
    show(name, quoted(image.unit))
    show(image.data)
    if image.uncertainty is not None:
        show(image.uncertainty.uncertainty_type, quoted(image.uncertainty.unit))
        show(image.uncertainty.array)
    if image.mask is not None:
        show(image.mask)
    show(len(image.meta), image.wcs is None)


def made(data, kind, unit, masked):
    """The image `data` with a tenth of it as its uncertainty of the kind `kind`."""
    spread = None if kind == "none" else KINDS[kind](data * 0.1)
    return NDDataRef(data, spread, data > 3.5 if masked else None, unit=unit)


def every(first, second, name):
    """The product, the quotient and, where the units allow them, the sum and difference."""
    shown(f"{name} multiply", first.multiply(second))
    shown(f"{name} divide", first.divide(second))
    try:
        both = first.uncertainty is not None and second.uncertainty is not None
        # AstroPy stops when one image has no uncertainty and a correlation is given.
        shown(f"{name} add", first.add(second, uncertainty_correlation=0.25 if both else 0))
        shown(f"{name} subtract", first.subtract(second, propagate_uncertainties=None))
    except UnitConversionError:
        show(name, "no sum")


def converted(spread):
    """`spread` as each of the three kinds."""
    for kind in (StdDevUncertainty, VarianceUncertainty, InverseVariance):
        other = spread.represent_as(kind)
        show(other.uncertainty_type, quoted(other.unit))
        show(other.array)


def main():
    """Every case of `ref.byn`, in its order."""
    warnings.simplefilter("ignore")
    a = np.array([[1.5, 2.0, 3.25], [4.0, 5.5, 0.7]])
    b = np.array([[2.0, 3.0, 0.5], [1.25, 4.0, 9.0]])
    units = [None, "", "adu", "s"]
    for kind in ["none", "std", "var", "ivar"]:
        for i in range(4):
            for j in range(4):
                one = made(a, kind, units[i], i != 1)
                two = made(b, kind if j != 2 else "none", units[j], j == 3)
                every(one, two, f"{kind} {i} {j}")
    plain = NDDataRef(a, StdDevUncertainty(a * 0.1))
    shown("array", plain.add(b))
    shown("number", plain.divide(4.0))
    shown("adu", NDDataRef(a, unit="adu").multiply(2.0).subtract(NDDataRef(b, unit="adu")))
    cards = fits.Header()
    cards["EXPTIME"] = 30.0
    axes = WCS(naxis=2)
    axes.wcs.crpix = [2.0, 1.0]
    whole = NDDataRef(a, StdDevUncertainty(a), a > 3.0, axes, cards, "adu")
    part = whole[0:1, 1:]
    shown("slice", part)
    # The part's system is a wrapper without `crpix`, which is 1 less the first pixel's place.
    places = part.wcs.low_level_wcs.pixel_to_world_values(0, 0)
    show(*(1.0 - float(place) for place in places))
    shown("meta", whole.multiply(whole, handle_meta="first_found"))
    guess = made(a, "unknown", "adu", False)
    shown("unknown", guess)
    shown("kept", guess.multiply(b, propagate_uncertainties=False))
    for unit in ["adu", "electron / s", "s(1/2)", "erg / (s cm2)"]:
        converted(StdDevUncertainty(a, unit=unit))
        converted(VarianceUncertainty(a, unit=unit))
        converted(InverseVariance(a, unit=unit))
    converted(StdDevUncertainty(a))
    Path("ref.txt").write_text("\n".join(LINES) + "\n")


main()

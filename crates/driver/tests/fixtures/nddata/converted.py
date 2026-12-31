"""Prints what AstroPy 8.0.3 gives for the sums and differences of `converted.byn` that AstroPy
makes itself (roadmap 4.2.15.15).

Usage: python3 -I converted.py > converted.txt
"""

import warnings

import numpy as np
from astropy.nddata import CCDData, InverseVariance, NDDataRef, StdDevUncertainty, VarianceUncertainty

warnings.simplefilter("ignore")


def show(r):
    """Prints the pixels and the uncertainty of `r`."""
    print(r.unit, r.data.tolist())
    if r.uncertainty is not None:
        print(r.uncertainty.unit, r.uncertainty.array.tolist())


a = np.array([[1.1, 2.2], [3.3, 4.4]])
b = np.array([[100.1, 2.7], [33.3, 1000.0]])
for kind in (StdDevUncertainty, VarianceUncertainty, InverseVariance):
    x = CCDData(a, kind(a * 0.1), unit="Jy")
    y = CCDData(b, kind(b * 0.1), unit="mJy")
    show(x.add(y))
    show(y.add(x))
    if kind is StdDevUncertainty:
        show(x.subtract(y))
        show(y.subtract(x))
show(x.add(CCDData(b, unit="erg/(s cm2 Hz)")))
ratio = NDDataRef(a).add(NDDataRef(b, unit="m/km"))
print(ratio.unit is None, ratio.data.tolist())

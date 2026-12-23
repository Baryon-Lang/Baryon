"""Records the images Photutils 3.1.1's `make_model_image` draws, for `images.byn` to be checked
against: `python record.py > images.txt`. Each case is a line with its name, its count of sources
and the image's shape, a line for each column of its table, and the image's rows.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import warnings

import numpy as np
from astropy.modeling.models import Gaussian2D, Moffat2D
from astropy.table import Table
from photutils.datasets import make_model_image
from photutils.psf import CircularGaussianPRF, GaussianPSF

SHAPE = (24, 30)


def numbers(values):
    """Every value, as the shortest text that reads back as it."""
    return " ".join(repr(float(value)) for value in np.ravel(values))


def table(seed, limits):
    """Nine sources with each parameter drawn between its limits, some of them off the edges."""
    random = np.random.default_rng(seed)
    return Table({name: random.uniform(low, high, 9) for name, (low, high) in limits.items()})


def show(name, model, params, **options):
    """Draws one case and prints it."""
    image = make_model_image(SHAPE, model, params, **options)
    print(name, len(params), len(params.colnames), *image.shape)
    for column in params.colnames:
        print(column, numbers(params[column]))
    for row in image:
        print(numbers(row))


def main():
    """Prints every case."""
    warnings.simplefilter("ignore")
    places = {"x_0": (-4, 34), "y_0": (-4, 28)}
    stars = table(1, places | {"flux": (50, 500), "fwhm": (1.5, 4)})
    show("stars", CircularGaussianPRF(), stars, model_shape=(9, 12))
    ovals = table(2, places | {"flux": (50, 500), "x_fwhm": (2, 6), "theta": (0, 90)})
    ovals["local_bkg"] = np.linspace(-1, 3, 9)
    show("ovals", GaussianPSF(y_fwhm=2.0), ovals, model_shape=(15, 11))
    moffats = table(3, places | {"amplitude": (5, 50), "gamma": (2, 5)})
    moffats["amplitude"][3] = np.nan
    moffats["x_0"][5] = np.inf
    for method in ("center", "interp", "oversample"):
        show(method, Moffat2D(alpha=2.5), moffats, model_shape=(11, 13),
             discretize_method=method, discretize_oversample=5)
    galaxies = table(4, {"x_mean": (0, 30), "y_mean": (0, 24), "peak": (1, 9), "x_stddev": (1, 4)})
    show("galaxies", Gaussian2D(y_stddev=1.5, theta=0.4), galaxies, model_shape=(17, 17),
         x_name="x_mean", y_name="y_mean", params_map={"amplitude": "peak"},
         discretize_method="oversample", discretize_oversample=2)


if __name__ == "__main__":
    main()

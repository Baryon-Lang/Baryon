"""Records the images Photutils 3.2.0's `make_model_image` draws, for `images.byn` to be checked
against: `python record.py > images.txt`. Each case is a line with its name, its count of sources
and the image's shape, a line for each column of its table, and the image's rows.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import warnings

import numpy as np
from astropy.modeling.models import Box2D, Gaussian2D, Moffat2D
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
    write(name, params, make_model_image(SHAPE, model, params, **options))


def write(name, params, image):
    """Prints one case's table and image."""
    print(name, len(params), len(params.colnames), *image.shape)
    for column in params.colnames:
        print(column, numbers(params[column]))
    for row in image:
        print(numbers(row))


def boxed():
    """Prints the cases of the box each source is drawn on and of integrated pixels."""
    places = {"x_mean": (-4, 34), "y_mean": (-4, 28)}
    own = {"x_name": "x_mean", "y_name": "y_mean"}
    wide = table(5, places | {"x_stddev": (0.3, 3), "y_stddev": (0.3, 3), "theta": (-3, 3)})
    show("around", Gaussian2D(amplitude=5), wide, **own)
    show("factor", Gaussian2D(amplitude=5), wide, bbox_factor=1.7, **own)
    middle = {"x_0": (-4, 34), "y_0": (-4, 28)}
    show("flat", Box2D(amplitude=3), table(6, middle | {"x_width": (0.5, 9), "y_width": (1, 5)}))
    show("psf", GaussianPSF(y_fwhm=1.2, bbox_factor=2.5),
         table(7, middle | {"flux": (50, 500), "x_fwhm": (1, 4)}))
    shaped = table(8, middle | {"amplitude": (5, 50), "gamma": (2, 5)})
    sizes = [(3 + k, 15 - k) for k in range(9)]
    shaped["model_shape"] = sizes
    image = make_model_image(SHAPE, Moffat2D(alpha=2.5), shaped)
    integral = make_model_image(SHAPE, Moffat2D(alpha=2.5), shaped, discretize_method="integrate")
    shaped.remove_column("model_shape")
    write("shapes", shaped, image)
    write("integrate", shaped, integral)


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
    boxed()


if __name__ == "__main__":
    main()

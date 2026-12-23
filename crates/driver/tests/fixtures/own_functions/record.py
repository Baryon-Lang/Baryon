"""Records what Photutils computes with functions of a program's own, for `own.byn` to print the
same: a background and its noise, a PSF-matching window and a penalty operator (roadmap 4.7.34).

Run with Python 3.13, NumPy 2, AstroPy 8.0.3 and Photutils 3.1.1: `python record.py > own.txt`,
with the variables that `../rounded/README.md` sets.
"""

import warnings

import numpy as np
from astropy.stats import SigmaClip
from photutils.background import Background2D, LocalBackground
from photutils.psf_matching import create_matching_kernel, make_kernel, make_wiener_kernel


def show(name, values):
    """Prints a name and each number of `values` to ten digits, none as minus zero."""
    print(name, *(f"{value + 0.0:.9e}" for value in np.ravel(values)))


def lower_quartile(values, axis=None):
    """A background: the value a quarter of the pixels lie below."""
    return np.nanpercentile(values, 25.0, axis=axis)


def half_range(values, axis=None):
    """A noise: half the distance from the smallest pixel to the largest."""
    return (np.nanmax(values, axis=axis) - np.nanmin(values, axis=axis)) / 2.0


def cone(shape):
    """A window that falls in a straight line from the centre to the edges."""
    y = (np.arange(shape[0]) - (shape[0] - 1) / 2.0) / ((shape[0] - 1) / 2.0)
    x = (np.arange(shape[1]) - (shape[1] - 1) / 2.0) / ((shape[1] - 1) / 2.0)
    return np.maximum(0.0, 1.0 - np.hypot(y[:, None], x))


def gaussian(sigma_x, sigma_y):
    """A Gaussian PSF of 15 rows and 17 columns."""
    i, j = np.mgrid[:15, :17]
    return np.exp(-0.5 * (((j - 8.0) / sigma_x)**2 + ((i - 7.0) / sigma_y)**2))


def refused(name, call):
    """Prints a name and the error that `call` raises."""
    try:
        call()
    except ValueError as error:
        print(name, error)


def main():
    """Prints every case."""
    warnings.simplefilter("ignore")
    i, j = np.mgrid[:47, :58]
    data = 20.0 + 0.3 * i + 0.1 * j + ((37 * i + 61 * j) % 23) / 4.0
    data[(5 * i + 7 * j) % 97 == 0] += 300.0
    data[12, 9] = np.nan
    mask = np.zeros(data.shape, bool)
    mask[:14, 20:33] = (i + 2 * j)[:14, 20:33] % 5 > 0
    clips = {"none": None, "three": SigmaClip(sigma=3.0, maxiters=10),
             "two": SigmaClip(sigma=2.0, maxiters=3, cenfunc="mean"),
             "grown": SigmaClip(sigma=3.0, maxiters=5, grow=1.0)}
    for name, clip in clips.items():
        for box in ((10, 10), (9, 14)):
            both = Background2D(data, box, mask=mask, exclude_percentile=99.9, sigma_clip=clip,
                                bkg_estimator=lower_quartile, bkg_rms_estimator=half_range)
            show(f"{name} {box[1]} meshes", [both.background_median, both.background_rms_median])
            show(f"{name} {box[1]} mesh", both.background_mesh)
            show(f"{name} {box[1]} noise", both.background_rms_mesh)
            show(f"{name} {box[1]} counts", both.n_pixels_mesh)
            show(f"{name} {box[1]} map", both.background[::9, ::11])
    level = Background2D(data, 12, filter_size=1, exclude_percentile=99.9,
                         bkg_estimator=lower_quartile)
    show("default mesh", level.background_mesh)
    show("default noise", level.background_rms_mesh)
    ring = LocalBackground(4.0, 9.0, bkg_estimator=lower_quartile)
    show("rings", ring(data, [10.0, 25.5, 57.0, -40.0], [12.0, 6.2, 46.0, 3.0], mask=mask))
    show("ring", ring(data, 30.0, 30.0))

    source, target = gaussian(1.5, 1.3), gaussian(2.4, 2.1)
    across = np.array([[-1.0, 2.0, -1.0]])
    show("kernel", make_kernel(source, target, window=cone)[4:11, 4:13])
    show("old name", create_matching_kernel(source, target, window=cone)[7, 4:13])
    show("wiener", make_wiener_kernel(source, target, window=cone)[4:11, 4:13])
    show("named", make_wiener_kernel(source, target, penalty="laplacian", window=cone)[7, 4:13])
    show("operator", make_wiener_kernel(source, target, regularization=0.01,
                                        penalty=across)[4:11, 4:13])
    show("both", make_wiener_kernel(source, target, penalty=across, window=cone)[4:11, 4:13])
    refused("shape", lambda: make_kernel(source, target, window=lambda shape: cone((5, 7))))
    refused("range", lambda: make_kernel(source, target, window=lambda shape: 2.0 * cone(shape)))
    for name, penalty in (("even", np.ones((2, 3))), ("nan", np.full((3, 3), np.nan)),
                          ("zeros", np.zeros((3, 3))), ("large", np.ones((17, 3)))):
        refused(name, lambda: make_wiener_kernel(source, target, penalty=penalty))


if __name__ == "__main__":
    main()

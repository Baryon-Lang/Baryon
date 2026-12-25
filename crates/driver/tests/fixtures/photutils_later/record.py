"""Records what Photutils 3.2.0 gives where 3.1.1 gave a wrong answer, for `later.byn` to print the
same (roadmap 4.7.64).

Run with Python 3.13, NumPy 2, AstroPy 8.0.3 and Photutils 3.2.0: `python record.py > later.txt`,
with the variables that `../rounded/README.md` sets.
"""

import warnings

import numpy as np
from astropy.table import Table
from photutils.background import Background2D
from photutils.datasets import make_model_image
from photutils.detection import find_peaks
from photutils.psf import CircularGaussianPRF, ImagePSF, PSFPhotometry, SourceGrouper
from photutils.simulation import make_image


def bump(x, y, amplitude):
    """An image of 20 by 24 pixels with a round peak at `(x, y)`, of ratios of whole numbers."""
    rows, columns = np.mgrid[:20, :24]
    return amplitude / (1.0 + (columns - x) ** 2 + (rows - y) ** 2) ** 2


def peaks(name, image, threshold, mask):
    """Prints the peaks of `image`."""
    found = find_peaks(image, threshold, mask=mask)
    if found is None:
        print(name, "none")
        return
    print(name, "; ".join(f"{row['x_peak']} {row['y_peak']}" for row in found))


def show(name, image):
    """Prints every third pixel of every other row of `image`, and its sum, to eight digits."""
    print(name, f"{image.sum():.8e}")
    for row in image[::2, ::3]:
        print(" ".join(f"{value + 0.0:.8e}" for value in row))


def main():
    """Prints every case."""
    warnings.simplefilter("ignore")
    clear = np.zeros((20, 24), dtype=bool)

    broken = bump(7.0, 8.0, 50.0)
    broken[3, 18] = np.inf
    broken[15, 4] = -np.inf
    broken[12, 12] = np.nan
    peaks("infinite", broken, 1.0, clear)
    hidden = clear.copy()
    hidden[8, 7] = True
    peaks("masked", bump(7.0, 8.0, 50.0), 0.1, hidden)
    flat = np.full((20, 24), 5.0)
    flat[4, 4] = np.nan
    peaks("flat but for NaN", flat, 1.0, clear)
    flat[4, 4] = -100.0
    spot = clear.copy()
    spot[4, 4] = True
    peaks("flat but for a masked pixel", flat, 1.0, spot)
    peaks("all masked", flat, 1.0, ~clear)

    rows, columns = np.mgrid[:20, :20]
    wide = (rows // 10) * 10.0 + columns // 10 + 1
    covered = (rows < 10) & (columns < 10) & (rows * 10 + columns < 41)
    sky = Background2D(wide, (10, 10), exclude_percentile=41.0, filter_size=1, mask=covered)
    print("boxes", " ".join(f"{level:.1f}" for level in sky.background_mesh.ravel()))

    stars = Table({"x_0": [8.0, 12.0, 14.5], "y_0": [9.0, 10.0, 11.0], "flux": [100.0, 60.0, 80.0],
                   "fwhm": [2.0, 3.0, 2.5], "local_bkg": [2.0, 5.0, np.nan]})
    show("skies", make_model_image((20, 24), CircularGaussianPRF(), stars, model_shape=(9, 9)))
    rows, columns = np.mgrid[:7, :9]
    corner = 1.0 / ((rows - 3) ** 2 + (columns - 4) ** 2 + 1)
    # `make_image` is the later name of `make_model_image`, which 3.2.0 leaves as it was here.
    show("origin", make_image((20, 24), ImagePSF(corner, origin=(1.0, 2.0)),
                              Table({"x_0": [9.25], "y_0": [8.5], "flux": [10.0]})))

    field = bump(9.0, 9.0, 40.0) + bump(10.0, 9.0, 30.0)
    fits = PSFPhotometry(CircularGaussianPRF(fwhm=2.0), (1, 3), grouper=SourceGrouper(4.0),
                         aperture_radius=3.0)
    for row in fits(field, init_params=Table({"x": [9.0, 10.0], "y": [9.0, 9.0]})):
        print("few pixels", row["n_pixels_fit"], row["flags"], row["flux_fit"])


if __name__ == "__main__":
    main()

"""Record Photutils 3.2.0's `pixel_to_sky_covariance` and the places on the sky of the stars that
`PSFPhotometry` and `IterativePSFPhotometry` fit with `wcs` (roadmap 4.7.77).

Usage: python3 -I stars.py, after catalog.py, with the variables that `../rounded/README.md`
gives

For each of the 20 systems of `systems.fits` it writes to `stars.txt`, every float by `repr`:

- six positions, each `x y xx xy yy`, the last three its covariance in pixels; the errors of
  the fifth go wholly together, and the sixth is NaN;
- their covariances on the sky, four numbers each, square arcseconds;
- the first places `x y` of the stars fitted in the image of `catalog.txt`, the brightest pixel
  of each source, and a last one off the image;
- for `PSFPhotometry`, then for `IterativePSFPhotometry` in one pass, the longitude and latitude
  of each star, degrees, then `sky_position_lon_err`, `sky_position_lat_err` and
  `sky_position_err_covariance_lon_lat`, a line each.

Photutils' iterative photometry needs a finder: it is `DAOStarFinder(1000, 3)`, which finds none.
"""

import warnings
from pathlib import Path

import numpy as np
import photutils
from astropy.io import fits
from astropy.table import QTable
from astropy.wcs import WCS
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, IterativePSFPhotometry, PSFPhotometry
from photutils.utils import pixel_to_sky_covariance

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(getattr(values, "value", values)))


def covariances(rng):
    """Six random positions with their covariances in pixels."""
    found = []
    for k in range(6):
        x_err, y_err = np.round(rng.uniform(0.01, 0.5, 2), 3)
        shared = float(rng.uniform(-1.0, 1.0)) if k != 4 else 1.0
        found.append([*np.round(rng.uniform(0.0, 40.0, 2), 2), x_err * x_err,
                      shared * (x_err * y_err), y_err * y_err])
    found[5][0] = np.nan
    return np.array(found, dtype=float)


def main():
    """Writes `stars.txt`."""
    assert photutils.__version__ == "3.2.0", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(4777)
    recorded = (HERE / "catalog.txt").read_text().strip().split("\n")
    lines = []
    for number in range(20):
        w = WCS(fits.getheader(HERE / "systems.fits", number))
        given = covariances(rng)
        matrices = given[:, [2, 3, 3, 4]].reshape(6, 2, 2)
        lines.append(floats(given))
        lines.append(floats(pixel_to_sky_covariance(w, given[:, 0], given[:, 1], matrices)))
        data = np.array(recorded[15 * number + 1].split(), float).reshape(40, 40)
        labels = np.array(recorded[15 * number + 2].split(), int).reshape(40, 40)
        first = []
        for label in range(1, labels.max() + 1):
            y, x = np.unravel_index(np.argmax(np.where(labels == label, data, -np.inf)), (40, 40))
            first.append([x, y])
        first = np.array([*first, [60, 60]], float)
        lines.append(floats(first))
        start = QTable({"x": first[:, 0], "y": first[:, 1]})
        model = CircularGaussianPRF(fwhm=4.0)
        settings = {"aperture_radius": 4.0}
        once = PSFPhotometry(model, (7, 7), **settings)
        passes = IterativePSFPhotometry(model, (7, 7), DAOStarFinder(1000.0, 3.0), maxiters=1,
                                        **settings)
        for photometry in (once, passes):
            table = photometry(data, error=np.full(data.shape, 0.5), init_params=start, wcs=w)
            sphere = table["sky_position"].spherical
            lines.append(floats(np.column_stack([sphere.lon.degree, sphere.lat.degree])))
            for name in ("lon_err", "lat_err", "err_covariance_lon_lat"):
                lines.append(floats(table[f"sky_position_{name}"]))
    (HERE / "stars.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

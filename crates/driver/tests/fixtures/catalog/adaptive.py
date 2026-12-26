"""Record the adaptive moments Photutils 3.2.0 gives `SourceCatalog` for its tests (roadmap
4.7.80).

Usage: python3 -I adaptive.py, after apertures.py

Run it with Photutils 3.2.0, AstroPy 8.0.3 and NumPy 2.5.5 installed, on Baryon's correctly
rounded functions as `../rounded/README.md` says. It makes the 24 catalogs of `apertures.txt`
again, with the error image `0.01 * abs(data) + 1.5` and a turned and mirrored tangent projection,
and writes `adaptive.txt`: per case a line for each property in `NAMES`, every float by `repr`, then
`make_adaptive_apertures(scale=1.5)` as `apertures.txt` writes ellipses, and the circles, fluxes
and errors of `circular_photometry(radius, centroid="adaptive")`. The last line holds the same
properties' status for the first case with each limit of the fit set low.
"""

import pathlib
import warnings

import numpy as np
import photutils
from astropy.wcs import WCS
from photutils.segmentation import SegmentationImage, SourceCatalog

HERE = pathlib.Path(__file__).parent
LINES, ROWS, COLUMNS = 13, 45, 60
NAMES = (
    "adaptive_status", "n_iter_adaptive", "centroid_adaptive", "x_centroid_adaptive",
    "y_centroid_adaptive", "cutout_centroid_adaptive", "covariance_adaptive", "sigma_adaptive",
    "semimajor_axis_adaptive", "semiminor_axis_adaptive", "orientation_adaptive", "e1_adaptive",
    "e2_adaptive", "rho4_adaptive", "flux_adaptive", "masked_fraction_adaptive",
    "flux_adaptive_err", "centroid_adaptive_err", "x_centroid_adaptive_err",
    "y_centroid_adaptive_err", "centroid_adaptive_err_covariance",
    "centroid_adaptive_err_covariance_xy", "sky_centroid_adaptive", "sky_centroid_adaptive_err",
    "sky_centroid_adaptive_lon_err", "sky_centroid_adaptive_lat_err",
    "sky_centroid_adaptive_err_covariance", "sky_centroid_adaptive_err_covariance_lon_lat",
    "sky_orientation_adaptive",
)
LIMITS = ({"adaptive_max_iter": 5}, {"adaptive_max_shift": 0.05}, {"adaptive_max_moment": 3.0})


def numbers(values):
    """The values with `repr`, separated by spaces; positions on the sky as pairs of degrees."""
    if hasattr(values, "ra"):
        values = np.column_stack((values.ra.deg, values.dec.deg))
    return " ".join(repr(float(value)) for value in np.ravel(getattr(values, "value", values)))


def image(line, kind=float):
    """The image of one line."""
    return np.array(line.split(), dtype=kind).reshape(ROWS, COLUMNS)


def errors(data):
    """The error image of `data`."""
    return np.abs(data) * 0.01 + 1.5


def system():
    """The coordinate system of every case."""
    found = WCS(naxis=2)
    found.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    found.wcs.crpix = [30.5, 22.5]
    found.wcs.crval = [150.1, 2.2]
    found.wcs.cd = [[-4e-5, 3e-5], [3.5e-5, 4.5e-5]]
    return found


def catalog(case, **limits):
    """The catalog of the 13 lines `case`."""
    _, detected, width, _ = case[0].split()
    data, segm = image(case[3]), SegmentationImage(image(case[4], int))
    mask = (np.array(list(case[5])) == "1").reshape(ROWS, COLUMNS)
    settings = {"local_bkg_width": int(width), "wcs": system(), **limits}
    params = [float(word) for word in case[1].split()]
    if detected == "0":
        return SourceCatalog(data, segm, error=errors(data), mask=mask, kron_params=params,
                             **settings)
    first = SourceCatalog(data, segm, error=errors(data), kron_params=params, **settings)
    second = image(case[6])
    return SourceCatalog(second, segm, error=errors(second), mask=mask, detection_catalog=first,
                         **settings)


def shape(aperture):
    """The numbers of an ellipse or a circle, or None."""
    if aperture is None:
        return "None"
    if hasattr(aperture, "r"):
        return numbers([*aperture.positions, aperture.r])
    theta = aperture.theta.to_value("rad")
    return numbers([*aperture.positions, aperture.a, aperture.b, theta])


def lines(case):
    """The lines of `adaptive.txt` for the 13 lines `case`."""
    sources = catalog(case)
    radius = float(case[0].split()[3])
    found = [numbers(getattr(sources, name)) for name in NAMES]
    found.append("|".join(map(shape, sources.make_adaptive_apertures(scale=1.5))))
    found.append("|".join(map(shape, sources.make_circular_apertures(
        radius, centroid="adaptive"))))
    found += map(numbers, sources.circular_photometry(radius, centroid="adaptive"))
    return found


def main():
    """Writes the file."""
    if photutils.__version__ != "3.2.0":
        raise SystemExit(f"Photutils 3.2.0 is needed, not {photutils.__version__}")
    warnings.simplefilter("ignore")
    recorded = (HERE / "apertures.txt").read_text().strip().split("\n")
    found = []
    for at in range(0, len(recorded), LINES):
        found += lines(recorded[at:at + LINES])
    found.append(numbers([catalog(recorded[:LINES], **one).adaptive_status for one in LIMITS]))
    (HERE / "adaptive.txt").write_text("\n".join(found) + "\n")


main()

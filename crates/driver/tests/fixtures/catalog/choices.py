"""Record what Photutils 3.2.0 added to `SourceCatalog` for its tests: `segment_flux_area`, the
covariances of the centroids' errors, and photometry about each kind of centroid with each way of
treating other sources (roadmap 4.7.76).

Usage: python3 -I choices.py, after apertures.py

Run it with Photutils 3.2.0, AstroPy 8.0.3 and NumPy 2.5.5 installed, on Baryon's correctly
rounded functions as `../rounded/README.md` says. It makes the 24 catalogs of `apertures.txt`
again, with the error image `0.01 * abs(data) + 1.5`, and writes `choices.txt`. Per case, every
float by `repr`:

- `segment_flux_area` of each source;
- for the isophotal, windowed and quadratic centroids in turn, the 2 by 2 matrices
  `centroid..._err_covariance`, source after source, then `centroid..._err_covariance_xy`;
- for the same three centroids in turn, `make_circular_apertures(radius, centroid=)` as
  `apertures.txt` writes circles, then the fluxes and the errors of `circular_photometry(radius,
  centroid=, aperture_mask_method=)` for `correct`, `mask`, `none` and `None`, a line each;
- the fluxes and the errors of `kron_photometry(other, aperture_mask_method=)`, with the
  second Kron parameters of `apertures.txt`, for the same four.
"""

import pathlib
import warnings

import numpy as np
import photutils
from photutils.segmentation import SegmentationImage, SourceCatalog

HERE = pathlib.Path(__file__).parent
LINES, ROWS, COLUMNS = 13, 45, 60
METHODS = ("correct", "mask", "none", None)


def numbers(values):
    """The values with `repr`, separated by spaces."""
    return " ".join(repr(float(value)) for value in np.ravel(getattr(values, "value", values)))


def circles(apertures):
    """The line of a list of circles."""
    return "|".join("None" if a is None else numbers([*a.positions, a.r]) for a in apertures)


def image(line, kind=float):
    """The image of one line."""
    return np.array(line.split(), dtype=kind).reshape(ROWS, COLUMNS)


def errors(data):
    """The error image of `data`."""
    return np.abs(data) * 0.01 + 1.5


def catalog(case):
    """The catalog of the 13 lines `case`."""
    _, detected, width, _ = case[0].split()
    data, segm = image(case[3]), SegmentationImage(image(case[4], int))
    mask = (np.array(list(case[5])) == "1").reshape(ROWS, COLUMNS)
    settings = {"local_bkg_width": int(width)}
    params = [float(word) for word in case[1].split()]
    if detected == "0":
        return SourceCatalog(data, segm, error=errors(data), mask=mask, kron_params=params,
                             **settings)
    first = SourceCatalog(data, segm, error=errors(data), kron_params=params, **settings)
    second = image(case[6])
    return SourceCatalog(second, segm, error=errors(second), mask=mask, detection_catalog=first,
                         **settings)


def lines(case):
    """The lines of `choices.txt` for the 13 lines `case`."""
    sources = catalog(case)
    radius = float(case[0].split()[3])
    found = [numbers(sources.segment_flux_area)]
    for name in ("centroid", "centroid_win", "centroid_quad"):
        found.append(numbers(getattr(sources, f"{name}_err_covariance")))
        found.append(numbers(getattr(sources, f"{name}_err_covariance_xy")))
    for centroid in ("isophotal", "windowed", "quadratic"):
        found.append(circles(sources.make_circular_apertures(radius, centroid=centroid)))
        for method in METHODS:
            found += map(numbers, sources.circular_photometry(
                radius, centroid=centroid, aperture_mask_method=method))
    for method in METHODS:
        found += map(numbers, sources.kron_photometry(
            [float(word) for word in case[2].split()], aperture_mask_method=method))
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
    (HERE / "choices.txt").write_text("\n".join(found) + "\n")


main()

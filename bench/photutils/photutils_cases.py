"""The Photutils side of the Photutils-Baryon benchmark: each case `main.byn` has, on the same
field, written as a Photutils user writes it.

    python3 photutils_cases.py CASE DIRECTORY

prints the case's own time in seconds, taken with `time.perf_counter` around the work alone, and
its checksum, as `main.byn` prints them.
"""

import pathlib
import sys
import time
import warnings

import numpy as np
from astropy.table import QTable
from photutils.aperture import (
    AperturePhotometry,
    CircularAperture,
    PolygonAperture,
    RectangularAperture,
)
from photutils.background import Background2D
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, PSFPhotometry, SourceGrouper
from photutils.segmentation import SourceCatalog, deblend_sources, detect_sources

SKY = 10.0
THRESHOLD = 10.0
FWHM = 2.7


def background(image):
    """The background and its noise in boxes of 64 pixels, spread to every pixel."""
    start = time.perf_counter()
    found = Background2D(image, (64, 64), filter_size=(3, 3))
    level = found.background
    noise = found.background_rms
    return time.perf_counter() - start, level.sum() + noise.sum()


def star_finder(image):
    """`DAOStarFinder` over the whole field."""
    start = time.perf_counter()
    found = DAOStarFinder(THRESHOLD, FWHM)(image)
    seconds = time.perf_counter() - start
    return seconds, found["x_centroid"].sum() + found["flux"].sum()


def segments(image, case):
    """The time of the step of a segmentation `case` names, with those before it done first."""
    start = time.perf_counter()
    found = detect_sources(image, THRESHOLD, 10)
    seconds = time.perf_counter() - start
    if case == "detect":
        return seconds, found.n_labels + found.areas.sum()
    start = time.perf_counter()
    split = deblend_sources(image, found, 10, progress_bar=False)
    seconds = time.perf_counter() - start
    if case == "deblend":
        return seconds, split.n_labels + split.data.sum(dtype=float)
    start = time.perf_counter()
    catalog = SourceCatalog(image, split)
    flux = catalog.kron_flux
    x = catalog.x_centroid
    width = catalog.semimajor_axis.value
    total = flux.sum() + x.sum() + width.sum()
    if case == "catalog_all":
        for values in (
            catalog.orientation.value, catalog.eccentricity, catalog.perimeter.value, catalog.gini,
            catalog.min_value, catalog.max_value, catalog.segment_flux, catalog.x_centroid_quad,
            catalog.x_centroid_win, catalog.flux_radius(0.5).value,
        ):
            total += np.asarray(values).sum()
    return time.perf_counter() - start, total


def apertures(image, count, case):
    """`count` circles of 4 pixels across the field, or rectangles 9 by 5 pixels turned half a
    radian, or regular polygons of 16 corners 4 pixels from the centre, with exact overlap."""
    k = np.arange(count)
    side = image.shape[0]
    places = np.transpose((side * (k + 0.5) / count, side * ((k * 7919) % count + 0.5) / count))
    start = time.perf_counter()
    if case == "apertures":
        flux = AperturePhotometry(image, CircularAperture(places, 4.0)).flux
    elif case == "polygons":
        shape = PolygonAperture.from_regular_polygon(places, 16, 4.0)
        flux = AperturePhotometry(image, shape).flux
    else:
        flux = AperturePhotometry(image, RectangularAperture(places, 9.0, 5.0, theta=0.5)).flux
    return time.perf_counter() - start, flux.sum()


def psf(image, x, y, grouped):
    """Fits every star, by itself or with those within 10 pixels of it."""
    model = CircularGaussianPRF(fwhm=FWHM)
    grouper = SourceGrouper(10.0) if grouped else None
    start = time.perf_counter()
    photometry = PSFPhotometry(model, (5, 5), grouper=grouper, aperture_radius=4.0)
    found = photometry(image, init_params=QTable({"x": x, "y": y}))
    return time.perf_counter() - start, found["flux_fit"].sum()


def main():
    """Runs the case and prints its time and checksum."""
    warnings.simplefilter("ignore")
    case = sys.argv[1]
    directory = pathlib.Path(sys.argv[2])
    field = np.load(directory / "field.npy")
    image = field - SKY
    if case == "background":
        seconds, checksum = background(field)
    elif case == "star_finder":
        seconds, checksum = star_finder(image)
    elif case in ("apertures", "rectangles", "polygons"):
        seconds, checksum = apertures(image, 100_000, case)
    elif case in ("psf_alone", "psf_groups"):
        x, y = np.load(directory / "x.npy"), np.load(directory / "y.npy")
        seconds, checksum = psf(image, x, y, case == "psf_groups")
    else:
        seconds, checksum = segments(image, case)
    print(f"{seconds:.6f} {checksum:.12e}")


if __name__ == "__main__":
    main()

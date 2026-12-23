"""The survey field of `run.py` (roadmap 4.7.37), measured in Photutils step for step as `main.byn`
measures it in Baryon.

Usage: python3 survey.py <directory of the field> [keep]

Prints each step's name and seconds. With `keep`, each step's results are saved in the directory
as `photutils_<name>.npy`, outside the time.
"""

import pathlib
import sys
import time
import warnings

import numpy as np
from astropy.convolution import convolve
from astropy.stats import SigmaClip
from astropy.table import QTable
from photutils.aperture import AperturePhotometry, ApertureStats, CircularAnnulus, CircularAperture
from photutils.background import Background2D, MedianBackground
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, PSFPhotometry, SourceGrouper
from photutils.segmentation import (SourceCatalog, deblend_sources, detect_sources,
                                    make_2dgaussian_kernel)
from photutils.utils import calc_total_error


class Steps:
    """Times each step, and saves its results when `kept`."""

    def __init__(self, folder, kept):
        self.folder = folder
        self.kept = kept
        self.last = time.perf_counter()

    def done(self, name, **results):
        """Prints how long the step `name` took, then saves its results outside the time."""
        print(name, f"{time.perf_counter() - self.last:.6f}")
        if self.kept:
            for key, values in results.items():
                rows = np.atleast_2d(np.asarray(values, dtype=float))
                np.save(self.folder / f"photutils_{key}.npy", rows)
        self.last = time.perf_counter()


def main():
    """Measures the field in the directory of the first argument."""
    warnings.simplefilter("ignore")
    folder = pathlib.Path(sys.argv[1])
    image = np.load(folder / "field.npy")
    mask = np.load(folder / "mask.npy") != 0
    steps = Steps(folder, len(sys.argv) > 2)

    sky = Background2D(image, (64, 64), filter_size=(3, 3), mask=mask,
                       bkg_estimator=MedianBackground())
    level = sky.background
    noise = sky.background_rms
    data = image - level
    error = calc_total_error(data, noise, 1.0)
    steps.done("background", background=level[::50, ::50].ravel(), error=error[::50, ::50].ravel())

    smooth = convolve(data, make_2dgaussian_kernel(3.0, 5), mask=mask)
    steps.done("smooth", smooth=smooth[::50, ::50].ravel())

    found = detect_sources(smooth, 1.5 * noise, 10, mask=mask)
    steps.done("detect", areas=found.areas)

    split = deblend_sources(smooth, found, 10, n_levels=32, contrast=0.001, progress_bar=False)
    steps.done("deblend", split=split.areas)

    catalog = SourceCatalog(data, split, convolved_data=smooth, error=error, mask=mask,
                            local_bkg_width=24)
    columns = [
        catalog.x_centroid, catalog.y_centroid, catalog.kron_flux, catalog.kron_flux_err,
        catalog.segment_flux, catalog.segment_flux_err, catalog.semimajor_axis.value,
        catalog.semiminor_axis.value, catalog.orientation.value, catalog.eccentricity,
        catalog.flux_radius(0.5).value, catalog.local_background, catalog.max_value,
        catalog.area.value,
    ]
    steps.done("catalog", catalog=columns)

    measured = np.isfinite(catalog.x_centroid)
    places = np.transpose((catalog.x_centroid[measured], catalog.y_centroid[measured]))
    ring = ApertureStats(data, CircularAnnulus(places, 10, 15), mask=mask,
                         sigma_clip=SigmaClip(3.0))
    local = ring.median
    fluxes = []
    for radius in (3.0, 5.0, 8.0):
        summed = AperturePhotometry(data, CircularAperture(places, radius), error=error, mask=mask)
        fluxes += [summed.flux - local * np.pi * radius * radius, summed.flux_err]
    steps.done("apertures", sky=local, apertures=fluxes)

    stars = DAOStarFinder(100.0, 3.0)(data, mask=mask)
    x, y = stars["x_centroid"], stars["y_centroid"]
    steps.done("star_finder", stars=[x, y, stars["flux"], stars["sharpness"]])

    fit = PSFPhotometry(CircularGaussianPRF(fwhm=3.0), (5, 5), grouper=SourceGrouper(8.0),
                        aperture_radius=4.0)
    fitted = fit(data, error=error, mask=mask, init_params=QTable({"x": x, "y": y}))
    steps.done("psf", psf=[fitted[name] for name in ("x_fit", "y_fit", "flux_fit", "flux_err")],
               psf_flags=fitted["flags"])


if __name__ == "__main__":
    main()

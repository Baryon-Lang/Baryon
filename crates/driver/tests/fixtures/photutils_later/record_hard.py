"""Records what Photutils 3.2.0 gives for sources and stars without one good pixel, for `hard.byn`
to print the same (roadmap 4.7.72).

Run as `record.py` is: `python record_hard.py > hard.txt`.
"""

import warnings

import numpy as np
from astropy.table import Table
from photutils.aperture import ApertureStats, CircularAperture
from photutils.psf import CircularGaussianPRF, PSFPhotometry, SourceGrouper
from photutils.segmentation import SegmentationImage, SourceCatalog

from record import bump


def show(name, moments, central):
    """Prints two of each source's raw and central moments."""
    for k, (raw, about) in enumerate(zip(moments, central)):
        print(name, k, f"{raw[0, 0]:.8e} {raw[1, 2]:.8e} {about[0, 0]:.8e} {about[2, 0]:.8e}")


def main():
    """Prints every case."""
    warnings.simplefilter("ignore")
    rows, columns = np.mgrid[:20, :24]

    image = bump(7.0, 8.0, 50.0)
    mask = (rows >= 12) & (columns < 8)
    corner = (rows >= 12) & (columns >= 16)
    image[corner] = np.where((rows + columns)[corner] % 2 == 0, np.nan, np.inf)
    places = CircularAperture([(7.0, 8.0), (60.0, 5.0), (3.0, 16.0), (20.0, 16.0)], r=2.5)
    stats = ApertureStats(image, places, mask=mask)
    show("aperture", stats.moments, stats.moments_central)

    labels = np.zeros((20, 24), dtype=int)
    labels[6:11, 5:10] = 1
    labels[13:18, 17:22] = 2
    catalog = SourceCatalog(image, SegmentationImage(labels),
                            convolved_data=bump(8.0, 9.0, 40.0) + 1.0)
    show("source", catalog.moments, catalog.moments_central)
    for k in range(2):
        print("shape", k, f"{catalog.x_centroid[k]:.8e}", f"{catalog.fwhm[k].value:.8e}")

    field = bump(9.0, 9.0, 40.0) + bump(10.0, 9.0, 30.0)
    fits = PSFPhotometry(CircularGaussianPRF(fwhm=2.0), (1, 3), grouper=SourceGrouper(4.0),
                         aperture_radius=3.0)
    start = Table({"x": [9.0, 10.0], "y": [9.0, 9.0]})
    for row in fits(field, error=np.zeros((20, 24)), init_params=start):
        print("bad errors", row["n_pixels_fit"], row["flags"], row["flux_fit"])


if __name__ == "__main__":
    main()

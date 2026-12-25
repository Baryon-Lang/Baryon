"""Record Photutils 3.2.0's covariances of the centroids' errors on the sky for the tests of
`photutils.segmentation` (roadmap 4.7.76).

Usage: python3 -I covariances.py, after catalog.py, with the variables that
`../rounded/README.md` gives

It measures the 20 catalogs of `catalog.txt` again and writes `covariances.txt`, per system, for
the isophotal, windowed and quadratic centroids in turn, every float by `repr`:

- the 2 by 2 matrices `sky_centroid..._err_covariance`, source after source, square arcseconds;
- `sky_centroid..._err_covariance_lon_lat`.
"""

import warnings
from pathlib import Path

import numpy as np
import photutils
from astropy import units as u
from astropy.io import fits
from astropy.wcs import WCS
from photutils.segmentation import SegmentationImage, SourceCatalog

HERE = Path(__file__).parent


def main():
    """Writes `covariances.txt`."""
    assert photutils.__version__ == "3.2.0", photutils.__version__
    warnings.simplefilter("ignore")
    recorded = (HERE / "catalog.txt").read_text().strip().split("\n")
    lines = []
    for number in range(20):
        w = WCS(fits.getheader(HERE / "systems.fits", number))
        data = np.array(recorded[15 * number + 1].split(), float).reshape(40, 40)
        labels = np.array(recorded[15 * number + 2].split(), int).reshape(40, 40)
        cat = SourceCatalog(data, SegmentationImage(labels), error=np.full(data.shape, 0.5),
                            wcs=w)
        for kind in ("centroid", "centroid_win", "centroid_quad"):
            for ending in ("", "_lon_lat"):
                values = getattr(cat, f"sky_{kind}_err_covariance{ending}")
                values = np.ravel(values.to_value(u.arcsec**2))
                lines.append(" ".join(repr(float(value)) for value in values))
    (HERE / "covariances.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

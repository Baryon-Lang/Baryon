"""Record Photutils 3.1.1's sky properties of `SourceCatalog` for the tests of
`photutils.segmentation` (roadmap 4.7.6).

Usage: python3 -I catalog.py, after record.py

For each of the first 20 systems of `systems.fits` it makes a 40 by 40 image of a few round
and elongated sources on noise, rounded to 3 decimals so that it reads back exactly, finds its
sources with `detect_sources` (threshold 2, 5 pixels), and measures them with an error image of
0.5 everywhere and `wcs`. It writes `catalog.txt`, per system, every float by `repr`:

- `rows columns n`, with `n` the number of sources;
- the image, row by row; then the segmentation image's labels, row by row;
- `sky_centroid`, `sky_centroid_icrs`, `sky_centroid_win`, `sky_centroid_quad`,
  `sky_bbox_ll`, `sky_bbox_ul`, `sky_bbox_lr` and `sky_bbox_ur`, a line each, the longitude and
  latitude of each source in degrees;
- `sky_centroid_err`, `sky_centroid_win_err` and `sky_centroid_quad_err`, a line each,
  `east north` of each source in arcseconds;
- `sky_orientation`, degrees.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import warnings
from pathlib import Path

import astropy
import numpy as np
import photutils
from astropy import units as u
from astropy.io import fits
from astropy.wcs import WCS
from photutils.segmentation import SourceCatalog, detect_sources

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(getattr(values, "value", values)))


def degrees(coordinates):
    """Longitudes and latitudes of `coordinates` in their own frame, degrees."""
    sphere = coordinates.spherical
    return floats(np.column_stack([sphere.lon.degree, sphere.lat.degree]))


def image(rng):
    """A 40 by 40 image of a few sources on noise, rounded to 3 decimals."""
    y, x = np.mgrid[0:40, 0:40]
    data = rng.normal(0.0, 0.3, (40, 40))
    for _ in range(int(rng.integers(2, 5))):
        x0, y0 = rng.uniform(5, 35, 2)
        sx, sy = rng.uniform(1.0, 3.0, 2)
        turn = rng.uniform(0, np.pi)
        u_ = (x - x0) * np.cos(turn) + (y - y0) * np.sin(turn)
        v_ = -(x - x0) * np.sin(turn) + (y - y0) * np.cos(turn)
        data = data + rng.uniform(5, 40) * np.exp(-0.5 * ((u_ / sx) ** 2 + (v_ / sy) ** 2))
    return np.round(data, 3)


def main():
    """Writes `catalog.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261221)
    lines = []
    for number in range(20):
        w = WCS(fits.getheader(HERE / "systems.fits", number))
        data = image(rng)
        segm = detect_sources(data, 2.0, 5)
        cat = SourceCatalog(data, segm, error=np.full(data.shape, 0.5), wcs=w)
        lines.append(f"40 40 {cat.n_labels}")
        lines.append(floats(data))
        lines.append(" ".join(str(int(v)) for v in segm.data.ravel()))
        for name in ("sky_centroid", "sky_centroid_icrs", "sky_centroid_win",
                     "sky_centroid_quad", "sky_bbox_ll", "sky_bbox_ul", "sky_bbox_lr",
                     "sky_bbox_ur"):
            lines.append(degrees(getattr(cat, name)))
        for name in ("sky_centroid_err", "sky_centroid_win_err", "sky_centroid_quad_err"):
            lines.append(floats(getattr(cat, name).to_value(u.arcsec)))
        lines.append(floats(cat.sky_orientation.to_value(u.deg)))
    (HERE / "catalog.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

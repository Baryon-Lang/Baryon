"""Record Photutils 3.1.1's pixel areas for the tests of `photutils.utils` (roadmap 4.7.6).

Usage: python3 -I areas.py, after record.py

Reads the first 20 systems of `systems.fits`. Per system it writes `areas.txt`, 3 lines, every
float by `repr`:

- six pixel positions `x y`, the last of the fourth system not finite, then
  `compute_pixel_areas` at them, square arcseconds;
- an image's `ny nx`, the step given (0 for None, -1 for `interpolate=False`);
- `compute_pixel_area_map` of that image with that step: every 17th area in C order.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import warnings
from pathlib import Path

import astropy
import numpy as np
import photutils
from astropy.io import fits
from astropy.wcs import WCS
from photutils.utils import compute_pixel_area_map, compute_pixel_areas

HERE = Path(__file__).parent
STEPS = [0, -1, 1, 3, 5, 7, 200]


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def case(rng, number, w):
    """One system's lines."""
    x, y = rng.uniform(-50, 1050, (2, 6))
    if number == 3:
        x[5] = np.inf
    lines = [floats(np.column_stack([x, y])) + " " + floats(compute_pixel_areas(w, x, y))]
    ny, nx = (int(n) for n in rng.integers(30, 90, 2))
    step = STEPS[number % len(STEPS)]
    lines.append(f"{ny} {nx} {step}")
    if step == -1:
        areas = compute_pixel_area_map(w, (ny, nx), interpolate=False)
    else:
        areas = compute_pixel_area_map(w, (ny, nx), step=None if step == 0 else step)
    lines.append(floats(np.ravel(areas)[::17]))
    return lines


def main():
    """Writes `areas.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261222)
    lines = []
    for number in range(20):
        lines.extend(case(rng, number, WCS(fits.getheader(HERE / "systems.fits", number))))
    (HERE / "areas.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

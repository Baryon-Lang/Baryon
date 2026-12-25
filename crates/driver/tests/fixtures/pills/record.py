"""Records Photutils 3.2.0's pill apertures for the tests of `photutils.aperture` (roadmap
4.7.79).

    python3 -I record.py

Run it with Photutils 3.2.0, AstroPy 8.0.3 and NumPy 2.5.5, and with NumPy on correctly rounded
functions, as `../rounded/README.md` says. It writes, every float by `repr`:

- `pills.txt`, 300 cases on the 37 by 53 images of `images`, every other one an annulus. A line
  holds the method, its subpixels, whether errors and the mask are given, two positions, the sizes
  (`length width` or `length_in length_out width_in`), the angle in radians; then the area, the box
  of the first position, and for each position the sum and its error.
- `weights.txt`, for 40 of the cases the weights of the first position's mask.
- `errors.txt`, the message of each error that `errors.byn` raises, in its order.
"""

import math
import pathlib

import astropy.units as u
import numpy as np
import photutils
from astropy.coordinates import SkyCoord
from photutils.aperture import (PillAnnulus, PillAperture, SkyPillAnnulus, SkyPillAperture,
                                aperture_photometry)

HERE = pathlib.Path(__file__).resolve().parent
METHODS = (("exact", 1), ("center", 1), ("subpixel", 5), ("exact", 1))
TURNS = (0.0, 0.5 * math.pi, 0.25 * math.pi, -0.5 * math.pi, math.pi)


def images():
    """The image, its errors and its mask, from whole-number formulas, so exact."""
    i, j = np.mgrid[0:37, 0:53]
    return ((31 * i + 17 * j) % 101 / 4.0, 0.5 + (7 * i + 3 * j) % 13 / 8.0,
            (5 * i + 11 * j) % 23 == 0)


def sizes(rng, number, ring):
    """The sizes of a pill: long, tiny, thinner than a pixel, or a circle."""
    kind = number // 2 % 5
    width = float(rng.uniform(1.0, 9.0) if kind < 2 else rng.uniform(0.05, 1.2))
    length = width if kind == 4 else width + float(rng.uniform(0.0, 30.0 if kind < 3 else 1.5))
    if ring:
        return (length, length + float(rng.uniform(0.1, 8.0)), width)
    return (length, width)


def case(rng, number, data, error, mask):
    """One case's line, and its first mask's weights."""
    ring = number % 2 == 1
    method, subpixels = METHODS[int(rng.integers(4))]
    with_error, with_mask = int(rng.integers(2)), int(rng.integers(2))
    positions = np.column_stack([rng.uniform(-3, 56, 2), rng.uniform(-3, 40, 2)])
    if number % 3 == 0:
        positions = np.rint(positions * 2.0) / 2.0
    size = sizes(rng, number, ring)
    theta = TURNS[number % 5] if number % 4 == 0 else float(rng.uniform(-4.0, 7.0))
    aperture = (PillAnnulus if ring else PillAperture)(positions, *size, theta=theta)
    table = aperture_photometry(data, aperture, error=error if with_error else None,
                                mask=mask if with_mask else None, method=method,
                                subpixels=subpixels)
    box = aperture[0].bbox
    out = [aperture.area, box.ixmin, box.ixmax, box.iymin, box.iymax]
    for k in range(2):
        out.append(table["aperture_sum"][k])
        out.append(table["aperture_sum_err"][k] if with_error else math.nan)
    given = [with_error, with_mask, *positions.ravel(), *size, theta]
    line = " ".join([method, str(subpixels), *(repr(float(value)) for value in given + out)])
    weights = aperture[0].to_mask(method=method, subpixels=subpixels).data
    return line, " ".join(repr(float(value)) for value in weights.ravel())


def errors():
    """The messages of `errors.byn`."""
    place = SkyCoord(10.0 * u.deg, 20.0 * u.deg)
    calls = [
        lambda: PillAperture((1.0, 2.0), 3.0, 4.0),
        lambda: PillAperture((1.0, 2.0), 0.0, 4.0),
        lambda: PillAperture((1.0, 2.0), 3.0, -1.0),
        lambda: PillAnnulus((1.0, 2.0), 5.0, 5.0, 2.0),
        lambda: PillAnnulus((1.0, 2.0), 5.0, 8.0, 6.0),
        lambda: SkyPillAperture(place, 3.0 * u.arcsec, 4.0 * u.arcsec),
        lambda: SkyPillAnnulus(place, 5.0 * u.arcsec, 4.0 * u.arcsec, 2.0 * u.arcsec),
        lambda: SkyPillAnnulus(place, 5.0 * u.arcsec, 8.0 * u.arcsec, 6.0 * u.arcsec),
    ]
    lines = []
    for call in calls:
        try:
            call()
        except ValueError as problem:
            lines.append(str(problem))
    assert len(lines) == len(calls)
    return lines


def main():
    """Writes the three files."""
    assert photutils.__version__ == "3.2.0", photutils.__version__
    rng = np.random.default_rng(20261224)
    data, error, mask = images()
    cases = [case(rng, number, data, error, mask) for number in range(300)]
    (HERE / "pills.txt").write_text("\n".join(line for line, _ in cases) + "\n")
    (HERE / "weights.txt").write_text("\n".join(weights for _, weights in cases[:40]) + "\n")
    (HERE / "errors.txt").write_text("\n".join(errors()) + "\n")


if __name__ == "__main__":
    main()

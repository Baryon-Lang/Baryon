"""Record AstroPy 8.0.3's SIP distortions for the tests of `astrobaryon.wcs` (roadmap 3.32.1).

Usage: python3 -I sip.py

Writes `sip.fits` beside itself, 60 header-only HDUs each holding a random TAN-SIP system with
`A`/`B` polynomials of order 2 to 5 and, in two cases of three, `AP`/`BP` inverses, distortions
of up to a few pixels at the edge of a 2048-pixel image, and every sixth a hundred times
stronger, so that some points fail to converge. It reads them back as `fits.getheader` does
and writes `sip.txt`: per HDU, 30 pixels
`x y`, 0-based; `pix2foc`, `sip_pix2foc` and `sip_foc2pix` (on the `sip_pix2foc` results, or
`none` without inverses) of those pixels, origin 0; `all_pix2world`; and `all_world2pix` of
those world coordinates, origin 0, with its defaults, as pixels or the line `NoConvergence
<niter> <divergent indexes> | <slow indexes>` and the best solution. Every float by `repr`.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import warnings
from pathlib import Path

import astropy
import numpy as np
from astropy.io import fits
from astropy.wcs import WCS, NoConvergence

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def header(rng, case):
    """A random TAN-SIP header."""
    cards = fits.Header()
    cards["NAXIS"] = 2
    cards["NAXIS1"] = 2048
    cards["NAXIS2"] = 2048
    cards["CTYPE1"] = "RA---TAN-SIP"
    cards["CTYPE2"] = "DEC--TAN-SIP"
    cards["CRPIX1"] = float(rng.uniform(900, 1100))
    cards["CRPIX2"] = float(rng.uniform(900, 1100))
    cards["CRVAL1"] = float(rng.uniform(0, 360))
    cards["CRVAL2"] = float(rng.uniform(-80, 80))
    scale = rng.uniform(1e-5, 3e-4)
    angle = np.radians(rng.uniform(0, 360))
    cards["CD1_1"] = float(-scale * np.cos(angle))
    cards["CD1_2"] = float(scale * np.sin(angle))
    cards["CD2_1"] = float(scale * np.sin(angle))
    cards["CD2_2"] = float(scale * np.cos(angle))
    order = int(rng.integers(2, 6))
    strength = 100.0 if case % 6 == 5 else 1.0
    for name in ("A", "B"):
        cards[f"{name}_ORDER"] = order
        for p in range(order + 1):
            for q in range(order - p + 1):
                if 2 <= p + q:
                    size = strength / 1000.0 ** (p + q)
                    cards[f"{name}_{p}_{q}"] = float(rng.uniform(-size, size))
    if case % 3 != 2:
        inverse = order + 1
        for name in ("AP", "BP"):
            cards[f"{name}_ORDER"] = inverse
            for p in range(inverse + 1):
                for q in range(inverse - p + 1):
                    if 1 <= p + q:
                        size = 1.0 / 1000.0 ** (p + q)
                        cards[f"{name}_{p}_{q}"] = float(rng.uniform(-size, size))
    return cards


def case(rng, cards):
    """One case's lines."""
    w = WCS(cards)
    pixels = np.column_stack([rng.uniform(-200, 2248, 30), rng.uniform(-200, 2248, 30)])
    lines = [floats(pixels)]
    lines.append(floats(w.pix2foc(pixels, 0)))
    relative = w.sip_pix2foc(pixels, 0)
    lines.append(floats(relative))
    lines.append(floats(w.sip_foc2pix(relative, 0)) if w.sip.ap is not None else "none")
    world = w.all_pix2world(pixels, 0)
    lines.append(floats(world))
    try:
        lines.append(floats(w.all_world2pix(world, 0)))
        lines.append("converged")
    except NoConvergence as error:
        lines.append(floats(error.best_solution))
        divergent = [] if error.divergent is None else list(error.divergent)
        slow = [] if error.slow_conv is None else list(error.slow_conv)
        lines.append(f"NoConvergence {error.niter} "
                     + " ".join(str(k) for k in divergent) + " | "
                     + " ".join(str(k) for k in slow))
    return lines


def main():
    """Writes `sip.fits` and `sip.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261220)
    hdus = [fits.PrimaryHDU(header=header(rng, 0))]
    hdus += [fits.ImageHDU(header=header(rng, number)) for number in range(1, 60)]
    fits.HDUList(hdus).writeto(HERE / "sip.fits", overwrite=True)
    lines = []
    for number in range(60):
        lines += case(rng, fits.getheader(HERE / "sip.fits", ext=number))
    (HERE / "sip.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

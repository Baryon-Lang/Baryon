"""Write the FITS headers for the tests of `astrobaryon.wcs` (roadmap 3.32.1) and what AstroPy
8.0.3 reads from them.

Usage: python3 -I headers.py

Run it with AstroPy 8.0.3 installed. It writes four files beside itself, each a primary HDU
whose header holds a two-axis world coordinate system in one of the ways FITS allows:
`cd.fits`, a TAN system with a `CD` matrix and `RADESYS` over a 10 by 8 image; `pc.fits`, SIN
with `PC` and `CDELT` and `LONPOLE`; `crota.fits`, a Galactic CAR system with the older
`CROTA2`; and `pv.fits`, CEA with its latitude axis first and `PV1_1`. It also writes
`headers.txt`: for each file, its name and the world coordinates AstroPy's `WCS(header)` gives
for the 0-based pixels (0.25, 0.5), (4.5, 3.25) and (9, 7), each to nine decimals, then the pixels
those map back to.
"""

import warnings
from pathlib import Path

import astropy
import numpy as np
from astropy.io import fits
from astropy.wcs import WCS

HERE = Path(__file__).parent

HEADERS = {
    "cd": [("CTYPE1", "RA---TAN"), ("CTYPE2", "DEC--TAN"), ("CRPIX1", 5.5), ("CRPIX2", 4.5),
           ("CRVAL1", 150.1163), ("CRVAL2", 2.2055), ("CD1_1", -1.5e-4), ("CD1_2", 2.0e-5),
           ("CD2_1", 2.1e-5), ("CD2_2", 1.49e-4), ("CUNIT1", "deg"), ("CUNIT2", "deg"),
           ("RADESYS", "ICRS")],
    "pc": [("WCSAXES", 2), ("CTYPE1", "RA---SIN"), ("CTYPE2", "DEC--SIN"), ("CRPIX1", 3.0),
           ("CRPIX2", 2.0), ("CRVAL1", 83.63), ("CRVAL2", 22.01), ("CDELT1", -0.002),
           ("CDELT2", 0.002), ("PC1_1", 0.98), ("PC1_2", -0.17), ("PC2_1", 0.17),
           ("PC2_2", 0.98), ("LONPOLE", 180.0), ("RADESYS", "FK5"), ("EQUINOX", 2000.0)],
    "crota": [("WCSAXES", 2), ("CTYPE1", "GLON-CAR"), ("CTYPE2", "GLAT-CAR"), ("CRPIX1", 1.0),
              ("CRPIX2", 1.0), ("CRVAL1", 10.0), ("CRVAL2", 0.0), ("CDELT1", -0.5),
              ("CDELT2", 0.25), ("CROTA2", 30.0)],
    "pv": [("WCSAXES", 2), ("CTYPE1", "DEC--CEA"), ("CTYPE2", "RA---CEA"), ("CRPIX1", 2.0),
           ("CRPIX2", 3.0), ("CRVAL1", -10.0), ("CRVAL2", 200.0), ("CDELT1", 0.4),
           ("CDELT2", -0.3), ("PV1_1", 0.7)],
}
PIXELS = [(0.25, 0.5), (4.5, 3.25), (9.0, 7.0)]


def main():
    """Writes the four files and `headers.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    warnings.simplefilter("ignore")
    lines = []
    for name, cards in HEADERS.items():
        header = fits.Header(cards)
        data = np.zeros((8, 10), dtype=np.float32) if name == "cd" else None
        fits.PrimaryHDU(data=data, header=header).writeto(HERE / f"{name}.fits", overwrite=True)
        w = WCS(fits.getheader(HERE / f"{name}.fits"))
        lines.append(name)
        for x, y in PIXELS:
            first, second = w.pixel_to_world_values(x, y)
            px, py = w.world_to_pixel_values(first, second)
            lines.append(f"{float(first):.9f} {float(second):.9f} {float(px):.9f} {float(py):.9f}")
    (HERE / "headers.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

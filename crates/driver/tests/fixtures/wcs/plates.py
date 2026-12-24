"""Record where AstroPy 8.0.3 puts the pixels of Digitized Sky Survey images, for the tests of
`astrobaryon.wcs` (issue #2862).

Usage: python3 -I plates.py

Run it with AstroPy 8.0.3 installed. It writes `plates.fits`, one header-only HDU for each case of
`CASES`, an invented plate solution with terms of the size real ones have, and `plates.txt`, which
`plates.byn` must print: for each case its name, `CRPIXi`, `CRVALi`, `RADESYS` and `EQUINOX`, and
the world coordinates of the 0-based pixels (0, 0), (150.25, 220.5) and (899, 899) to ten decimals. Each case
runs in a process of its own, `plates.py NUMBER`, because AstroPy 8.0.3 may crash on the second
plate it reads.
"""

import subprocess
import sys
import warnings
from pathlib import Path

import astropy
from astropy.io import fits
from astropy.wcs import WCS

HERE = Path(__file__).parent
X = [67.2, -0.21, 1.3, 1.2e-6, 5.1e-6, -3.6e-5, 0.0, 2.3e-6, 1.1e-7, 2.4e-6, 1.7e-7]
Y = [67.3, 0.22, -0.6, -7.1e-6, 1.8e-5, -5.2e-6, 0.0, 2.2e-6, 1.2e-8, 2.1e-6, -1.4e-8]
SOUTH = {"PLTRAH": 14, "PLTRAM": 37, "PLTRAS": 46.5, "PLTDECSN": "-", "PLTDECD": 60,
         "PLTDECM": 12, "PLTDECS": 59.25, "EQUINOX": 2000.0, "CNPIX1": 8860, "CNPIX2": 1708,
         "XPIXELSZ": 25.28445, "YPIXELSZ": 25.28445, "PPO3": 176616.5, "PPO6": 177193.75,
         **{f"AMDX{k + 1}": value for k, value in enumerate(X)},
         **{f"AMDY{k + 1}": value for k, value in enumerate(Y)}}
NEAR = {"CTYPE1": "RA---TAN", "CTYPE2": "DEC--TAN", "CRPIX1": 450.0, "CRPIX2": 450.0,
        "CRVAL1": 217.48, "CRVAL2": -62.69, "CD1_1": -4.7e-4, "CD1_2": 1.1e-5, "CD2_1": 1.4e-5,
        "CD2_2": 4.7e-4, "CROTA2": -1.5}
CASES = {
    "a plate alone": SOUTH,
    "a plate beside a system near to it": {**NEAR, **SOUTH},
    "a northern plate over 0 hours": {**SOUTH, "PLTRAH": 0, "PLTRAM": 1, "PLTDECSN": "+",
                                      "CNPIX1": 6500, "CNPIX2": 12000},
    "a plate near the pole": {**SOUTH, "PLTDECSN": "+", "PLTDECD": 88, "XPIXELSZ": 15.0,
                              "YPIXELSZ": 15.1},
    "the round terms": {**SOUTH, "AMDX7": 1.0e-6, "AMDY7": -2.0e-6, "AMDX12": 3.0e-7,
                        "AMDY12": 2.0e-7, "AMDX13": 1.0e-11, "AMDY13": -2.0e-11},
    "a plate without EQUINOX": {**{key: value for key, value in SOUTH.items()
                                   if key != "EQUINOX"}, "EPOCH": 1950.0},
}


def recorded(name: str) -> str:
    """The lines of `plates.txt` for the case `name`."""
    w = WCS(fits.Header(list(CASES[name].items())))
    lines = [name, " ".join(f"{value:.6f}" for value in [*w.wcs.crpix, *w.wcs.crval])]
    lines.append(f"{w.wcs.radesys} {w.wcs.equinox}")
    for pixel in [(0.0, 0.0), (150.25, 220.5), (899.0, 899.0)]:
        first, second = w.pixel_to_world_values(*pixel)
        lines.append(f"{first:.10f} {second:.10f}")
    return "\n".join(lines) + "\n"


def main() -> None:
    assert astropy.__version__ == "8.0.3", astropy.__version__
    warnings.simplefilter("ignore")
    if len(sys.argv) > 1:
        print(recorded(list(CASES)[int(sys.argv[1])]), end="", flush=True)
        return
    hdus = [fits.PrimaryHDU()]
    lines = ""
    for number, (name, cards) in enumerate(CASES.items()):
        header = fits.Header([("OBJECT", name), *cards.items()])
        hdus.append(fits.ImageHDU(header=header))
        command = [sys.executable, "-I", __file__, str(number)]
        lines += subprocess.run(command, check=True, capture_output=True, text=True).stdout
    fits.HDUList(hdus).writeto(HERE / "plates.fits", overwrite=True)
    (HERE / "plates.txt").write_text(lines)


if __name__ == "__main__":
    main()

"""Makes the files the programs of `docs/reference/astropy-data-programs.md` read, beside this
script: four exposures of one field with cosmic rays, `raw/img00.fits` to `raw/img03.fits`, a
spectrum with two emission lines, `spec.fits`, and the light curve of a variable star, `lc.fits`.
Run with AstroPy 8.0.3 and NumPy 2.5.5: `python make_files.py`.
"""

from pathlib import Path

import numpy as np
from astropy.io import fits
from astropy.wcs import WCS

HERE = Path(__file__).resolve().parent


def images(random: np.random.Generator) -> None:
    """Three stars on a noisy sky, each exposure with five pixels a cosmic ray hit."""
    (HERE / "raw").mkdir(exist_ok=True)
    rows, columns = np.mgrid[0:60, 0:80]
    wcs = WCS(naxis=2)
    wcs.wcs.crpix = [40.5, 30.5]
    wcs.wcs.cdelt = [-0.0002, 0.0002]
    wcs.wcs.crval = [150.1, 2.2]
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    for night in range(4):
        image = 100 + random.normal(0, 5, (60, 80))
        for x, y, height in [(20.3, 15.2, 900), (60.1, 40.7, 1500), (35.5, 30.5, 400)]:
            image += height * np.exp(-((columns - x) ** 2 + (rows - y) ** 2) / (2 * 1.8**2))
        for _ in range(5):
            image[random.integers(60), random.integers(80)] += 5000
        header = wcs.to_header()
        header["OBJECT"] = "M 101"
        header["EXPTIME"] = (30.0 + night, "seconds")
        header["FILTER"] = "r" if night % 2 else "g"
        header["DATE-OBS"] = f"2026-01-{10 + night:02d}T03:00:00"
        header["OBSERVER"] = "  smith "
        name = HERE / f"raw/img{night:02d}.fits"
        fits.writeto(name, image.astype("f4"), header, overwrite=True)


def table(name: str, extension: str, columns: list[fits.Column]) -> None:
    """Writes a table of `columns` as the HDU `extension` of the file `name`."""
    hdu = fits.BinTableHDU.from_columns(columns, name=extension)
    hdu.writeto(HERE / name, overwrite=True)


def main() -> None:
    """Makes every file."""
    random = np.random.default_rng(42)
    images(random)
    wave = np.linspace(6500, 6640, 281)
    flux = 1.0 + 0.001 * (wave - 6570) + random.normal(0, 0.05, wave.size)
    for centre, height, width in [(6564.6, 3.2, 2.1), (6585.3, 1.1, 2.0)]:
        flux += height * np.exp(-((wave - centre) ** 2) / (2 * width**2))
    table("spec.fits", "SPECTRUM", [
        fits.Column("wavelength", "D", unit="Angstrom", array=wave),
        fits.Column("flux", "E", array=flux),
    ])
    time = np.sort(random.uniform(0, 40, 250))
    mag = 14.2 + 0.3 * np.sin(2 * np.pi * time / 3.217 + 0.4) + random.normal(0, 0.03, time.size)
    table("lc.fits", "LC", [
        fits.Column("time", "D", unit="d", array=time),
        fits.Column("mag", "D", unit="mag", array=mag),
        fits.Column("err", "D", unit="mag", array=np.full(time.size, 0.03)),
    ])


main()

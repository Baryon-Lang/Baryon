"""Makes the files the programs of `docs/reference/astropy-programs.md` read: `gaia.csv` and
`mine.csv`, a made-up catalog with Gaia's columns and sources measured near some of its stars ten
years later, and `image.fits`, two stars on a flat sky. Run it in this directory with AstroPy 8.0.3:
`python make_files.py`.
"""

import numpy as np
from astropy.io import fits
from astropy.wcs import WCS


def catalogs() -> None:
    """Writes the two tables."""
    random = np.random.default_rng(5)
    count = 60
    ra = 83.8 + random.uniform(-0.5, 0.5, count)
    dec = -5.4 + random.uniform(-0.5, 0.5, count)
    pmra = random.normal(0, 30, count)
    pmdec = random.normal(0, 30, count)
    parallax = random.normal(2.5, 1.5, count)
    magnitude = random.uniform(8, 20, count)
    with open("gaia.csv", "w") as out:
        out.write("source_id,ra,dec,parallax,pmra,pmdec,phot_g_mean_mag\n")
        for i in range(count):
            out.write(f"{3017364063330465152 + i * 128},{ra[i]:.9f},{dec[i]:.9f},{parallax[i]:.4f},"
                      f"{pmra[i]:.3f},{pmdec[i]:.3f},{magnitude[i]:.4f}\n")
    years = 10.4 / 3.6e6
    with open("mine.csv", "w") as out:
        out.write("name,RA,DEC,flux\n")
        for k, i in enumerate(random.choice(count, 12, False)):
            east = pmra[i] * years / np.cos(np.radians(dec[i])) + random.normal(0, 5e-5)
            north = pmdec[i] * years + random.normal(0, 5e-5)
            out.write(f"src{k:02d},{ra[i] + east:.7f},{dec[i] + north:.7f},"
                      f"{random.uniform(10, 1000):.2f}\n")


def image() -> None:
    """Writes the image."""
    system = WCS(naxis=2)
    system.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    system.wcs.crval = [150.11, 2.205]
    system.wcs.crpix = [40.5, 32.5]
    system.wcs.cdelt = [-1.2 / 3600, 1.2 / 3600]
    random = np.random.default_rng(3)
    data = random.normal(100, 5, (64, 80)).astype("f4")
    y, x = np.mgrid[:64, :80]
    for ra, dec in ((150.105, 2.202), (150.115, 2.208)):
        column, row = system.wcs_world2pix([[ra, dec]], 0)[0]
        star = 800 * np.exp(-((x - column) ** 2 + (y - row) ** 2) / 8)
        data += star.astype("f4")
    header = system.to_header()
    header["OBJECT"] = "test field"
    fits.PrimaryHDU(data, header).writeto("image.fits", overwrite=True)


catalogs()
image()

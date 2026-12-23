"""Write the light curves of this directory, in the layout of the files of the TESS and Kepler
telescopes, and print the times AstroPy 8.0.3's reader gives them.

Run with AstroPy 8.0.3 and NumPy 2 from this directory: `python3 -W ignore generate.py`. The values
come from fixed seeds, so the files come out the same each time.
"""

import numpy as np
from astropy.io import fits
from astropy.timeseries import TimeSeries

ROWS = 6


def write(name, telescope, table, column, start, reference, seed):
    """Writes the file `name`: six rows from the day `start` after the date `reference`, two of
    them without a time and one without a flux, with the times in the column `column`."""
    rng = np.random.default_rng(seed)
    primary = fits.PrimaryHDU()
    primary.header["TELESCOP"] = telescope
    times = start + np.arange(ROWS) * 0.0204
    times[[1, 4]] = np.nan
    flux = rng.normal(1000, 5, ROWS).astype("f4")
    flux[2] = np.nan
    quality = np.array([0, 8, 0, 128, 0, 0])
    place = rng.random(ROWS).astype("f4")
    columns = [
        fits.Column(column, "D", unit=f"BJD - {reference}, days", array=times),
        fits.Column("TIMECORR", "E", unit="d", array=rng.random(ROWS).astype("f4")),
        fits.Column("SAP_FLUX", "E", unit="e-/s", array=flux),
        fits.Column("QUALITY", "J", array=quality),
        fits.Column("POS_CORR1", "E", unit="pixels", array=place),
        fits.Column("MOM_CENTR1", "D", unit="pixels", array=100.0 + rng.random(ROWS)),
    ]
    curve = fits.BinTableHDU.from_columns(columns, name=table)
    curve.header["EXTVER"] = 1
    curve.header["TELESCOP"] = telescope
    curve.header["TIMESYS"] = "TDB"
    curve.header["BJDREFI"] = reference
    curve.header["BJDREFF"] = 0.0
    fits.HDUList([primary, curve]).writeto(name, overwrite=True)


def main():
    write("tess.fits", "TESS", "LIGHTCURVE", "TIME", 1325.25, 2457000, 0)
    write("kepler.fits", "Kepler", "LIGHTCURVE", "T", 131.5, 2454833, 1)
    write("pixels.fits", "TESS", "PIXELS", "TIME", 1325.25, 2457000, 0)
    for name in ["tess.fits", "kepler.fits"]:
        series = TimeSeries.read(name, format=name)
        print(series["time", "sap_flux", "quality", "pos_corr1", "mom_centr1"])
        print(series.time.jd1.tolist(), series.time.jd2.tolist())


main()

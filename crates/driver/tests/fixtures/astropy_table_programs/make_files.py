"""Write the files that the programs of docs/reference/astropy-table-programs.md read.

Run with AstroPy 8.0.3 and NumPy 2: `python3 make_files.py`. The stars and exposures are made up.
"""

import warnings

import astropy.units as u
import numpy as np
from astropy.table import Table

warnings.simplefilter("ignore")
random = np.random.default_rng(45)

# `vizier.vot`: a catalog with VizieR's names, missing magnitudes, types and numbers.
count = 40
ra = random.uniform(56.0, 57.5, count)
dec = random.uniform(23.4, 24.8, count)
bright = np.round(random.uniform(3.0, 11.0, count), 2)
bright[random.random(count) < 0.1] = np.nan
stars = Table()
stars["HIP"] = np.ma.masked_array(np.arange(17500, 17500 + count, dtype="i4"), random.random(count) < 0.2)
stars["RAJ2000"] = ra * u.deg
stars["DEJ2000"] = dec * u.deg
stars["Vmag"] = bright * u.mag
stars["SpType"] = random.choice(["B8V", "A0V", "G2V", ""], count)
stars["Plx"] = np.round(random.normal(7.3, 0.4, count), 2) * u.mas
stars["e_Plx"] = np.round(random.uniform(0.02, 2.5, count), 2) * u.mas
stars.write("vizier.vot", format="votable", overwrite=True)

# `gaia.fits`: most of the same stars in another order, a fraction of an arcsecond away.
found = random.permutation(count)[:30]
gaia = Table()
gaia["source_id"] = (66 * 10**15 + found).astype("i8")
gaia["ra"] = (ra[found] + random.normal(0.0, 0.2 / 3600.0, 30)) * u.deg
gaia["dec"] = (dec[found] + random.normal(0.0, 0.2 / 3600.0, 30)) * u.deg
gaia["pmra"] = np.round(random.normal(20.0, 1.5, 30), 2) * u.mas / u.yr
gaia.write("gaia.fits", overwrite=True)

# `log.csv`: what a telescope wrote down in three nights, in no order.
rows = []
for night in range(3):
    for hour in np.sort(random.uniform(20.0, 29.0, 6)):
        when = np.datetime64("2024-03-01T00:00:00.000") + np.timedelta64(int((24 * night + hour) * 3.6e6), "ms")
        kind = random.choice(["M31", "M45", "Vega"])
        rows.append((str(when), kind, random.choice([30.0, 60.0, 300.0]), round(random.uniform(1.0, 2.4), 3)))
random.shuffle(rows)
log = Table(rows=rows, names=["date_obs", "object", "exptime", "airmass"])
log.write("log.csv", overwrite=True)

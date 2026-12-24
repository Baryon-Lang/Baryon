"""Records `updated.fits`, the file AstroPy 8.0.3 leaves after the changes that `CHANGES` in
`tests/build/fits_update_mode.rs` makes with `mode="update"`, for the test to compare byte for byte.
Run it here: `python3 record.py`."""

import numpy as np
from astropy.io import fits

NAME = "updated.fits"

fits.writeto(NAME, np.arange(6, dtype="f4").reshape(2, 3), overwrite=True)
fits.append(NAME, np.arange(4, dtype="i2"), fits.Header([("EXTNAME", "SCI")]))
with fits.open(NAME, mode="update") as hdul:
    hdul[0].header["OBJECT"] = ("Vega", "a star")
    hdul[0].data = hdul[0].data * np.float32(2.0)
    hdul.append(fits.ImageHDU(np.arange(4, dtype="f8"), name="NEW"))
    hdul.flush()
    hdul["SCI"].header["EXPTIME"] = 30.0
    hdul["NEW"].header["HISTORY"] = "made by a pipeline " * 6
    del hdul[0].header["OBJECT"]
with fits.open(NAME, mode="update") as hdul:
    for card in range(40):
        hdul["SCI"].header[f"K{card}"] = card
    hdul.insert(1, fits.ImageHDU(np.zeros((2, 2), dtype="u1"), name="MASK"))
    del hdul["NEW"]

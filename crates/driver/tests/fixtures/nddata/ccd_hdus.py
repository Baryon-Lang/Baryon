"""Writes `ccd_hdus.txt`, what `ccd_hdus.byn` prints, from AstroPy 8.0.3's `CCDData.to_hdu`
(roadmap 4.2.19.29). Run it in this folder, after `containers.py`:

    python3 ccd_hdus.py
"""

import hashlib
import warnings
from pathlib import Path

from astropy.io import fits
from astropy.nddata import CCDData

HERE = Path(__file__).parent


def digest(hdul):
    """The SHA-256 of the file `hdul` is written as."""
    path = HERE / "ccd_hdus.fits"
    hdul.writeto(path, overwrite=True)
    text = hashlib.sha256(path.read_bytes()).hexdigest()
    path.unlink()
    return text


warnings.simplefilter("ignore")
lines = []
for name in ["written_1", "written_2", "written_3", "read_3", "read_6", "read_7", "read_9"]:
    ccd = CCDData.read(HERE / f"{name}.fits")
    lines.append(f"{name} {len(ccd.header)} {ccd.size} {ccd.ndim}")
    lines.append(digest(ccd.to_hdu()))
    lines.append(digest(ccd.to_hdu(hdu_mask=None, hdu_uncertainty="")))
    lines.append(digest(ccd.to_hdu("DQ", "ERR", key_uncertainty_type="KIND")))
    extension = ccd.to_hdu(as_image_hdu=True)
    extension.insert(0, fits.PrimaryHDU())
    lines.append(digest(extension))
ccd = CCDData.read(HERE / "read_1.fits")
lines.append(" ".join(ccd.to_hdu()[0].header.keys()))
lines.append(" ".join(hdu.name for hdu in ccd.to_hdu()))
ccd = CCDData.read(HERE / "written_1.fits")
ccd.write(HERE / "ccd_kind.fits", hdu_uncertainty="ERR", key_uncertainty_type="KIND")
for key in ["KIND", "UTYPE"]:
    again = CCDData.read(HERE / "ccd_kind.fits", hdu_uncertainty="ERR", key_uncertainty_type=key)
    lines.append(f"{again.uncertainty.uncertainty_type} {again.mask is None}")
again = CCDData.read(HERE / "ccd_kind.fits", hdu_uncertainty=None, hdu_mask=None)
lines.append(f"{again.uncertainty is None} {again.mask is None}")
again = CCDData.read(HERE / "ccd_kind.fits", hdu="err", unit="adu")
lines.append(f"{again.data.sum()!s} {again.header['EXTNAME']}")
try:
    CCDData.read(HERE / "ccd_kind.fits", hdu="sci")
except KeyError as error:
    lines.append(error.args[0])
(HERE / "ccd_kind.fits").unlink()
(HERE / "ccd_hdus.txt").write_text("\n".join(lines) + "\n")

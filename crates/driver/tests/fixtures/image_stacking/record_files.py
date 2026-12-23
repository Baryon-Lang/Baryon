"""Writes the frames in `files` and what AstroPy and NumPy read from them, `files.txt`: every kind
of number a frame's file may hold, and files that `stack` must refuse.

Run with AstroPy 8.0.3 and NumPy: `python3 record_files.py`.
"""

from pathlib import Path

import numpy as np
from astropy.io import fits

HERE = Path(__file__).parent
SHAPE = (5, 7)
draw = np.random.default_rng(5)
whole = draw.integers(0, 250, SHAPE)
real = draw.normal(size=SHAPE) * 9
real[2, 3] = np.nan
lines = []


def shown(name: str, values: np.ndarray) -> None:
    """Adds the values of the file `name` to `files.txt`."""
    numbers = " ".join("nan" if np.isnan(v) else repr(float(v)) for v in values.ravel())
    lines.append(f"{name}: {numbers}")


def image(name: str, values: np.ndarray, **cards: float) -> None:
    """Writes a FITS file of `values` as they are stored, with `cards`, and shows its numbers."""
    path = HERE / "files" / name
    fits.PrimaryHDU(values).writeto(path, overwrite=True)
    if cards:
        written = bytearray(path.read_bytes())
        end = written.index(b"END" + b" " * 77)
        text = b"".join(f"{key:<8}= {value:>20}".ljust(80).encode() for key, value in cards.items())
        written[end : end + len(text) + 80] = text + b"END".ljust(80)
        path.write_bytes(written)
        numbers = values * cards["BSCALE"] + float(str(cards["BZERO"]).replace("D", "E"))
        shown(name, np.where(values == cards["BLANK"], np.nan, numbers))
    else:
        shown(name, fits.getdata(path).astype("f8"))


image("u8.fits", whole.astype("u1"))
image("i16.fits", (whole * 50 - 3000).astype("i2"))
image("u16.fits", (whole * 200).astype("u2"))
image("i32.fits", (whole * 100000).astype("i4"))
image("i64.fits", (whole * 10**9).astype("i8"))
image("f32.fits", real.astype("f4"))
image("f64.fits", real)
stored = (whole * 50).astype("i2")
stored[1, 2] = -32768
image("scaled.fits", stored, BSCALE=0.1, BZERO="1.5D2", BLANK=-32768)
second = fits.HDUList([fits.PrimaryHDU(), fits.ImageHDU(real.astype("f4"))])
second.writeto(HERE / "files/second.fits", overwrite=True)
shown("second.fits", fits.getdata(HERE / "files/second.fits").astype("f8"))

for kind in ["u1", "i1", "<u2", ">i2", "<i4", ">u4", "<i8", "<u8", "<f4", ">f8"]:
    name = kind.replace("<", "").replace(">", "big_") + ".npy"
    np.save(HERE / "files" / name, (whole // 2).astype(kind))
    shown(name, whole // 2)

np.save(HERE / "files/columns.npy", np.asfortranarray(real))
np.save(HERE / "files/one_axis.npy", real[0])
np.save(HERE / "files/complex.npy", real + 0j)
fits.PrimaryHDU(np.ones((2, 3, 4))).writeto(HERE / "files/cube.fits", overwrite=True)
fits.CompImageHDU(np.ones((20, 20), "i2")).writeto(HERE / "files/packed.fits", overwrite=True)
for name in ["f64.fits", "big_f8.npy"]:
    whole_file = (HERE / "files" / name).read_bytes()
    cut = whole_file[:3000] if name.endswith("fits") else whole_file[:200]
    (HERE / "files" / f"cut_{name}").write_bytes(cut)
(HERE / "files.txt").write_text("\n".join(lines) + "\n")

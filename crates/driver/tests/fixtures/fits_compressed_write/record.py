"""Writes the fixture of `tests/build/fits_compressed.rs`'s write tests (roadmap 4.2.5.3).

`images.fits` holds every image the test compresses, one HDU each from HDU 1 on,
`readback.fits` what AstroPy reads back from the file it writes for each, in the same HDU, and
`cases.txt` one line each: its name, HDU, type, rank, `compression_type`, tile shape,
`quantize_level`, `quantize_method`, `dither_seed`, then what Baryon's file must match:

- `crc <crc32> <bytes>`: the CRC-32 and length of the file AstroPy 8.0.3 writes for it, which
  Baryon's must equal byte for byte (Rice, PLIO, HCOMPRESS and uncompressed tiles of whole
  numbers or of floats that every tile quantized, and the 64-bit whole numbers the first three
  narrow to 32 bits);
- `exact`: AstroPy's gzip tiles carry the time of writing, so the test reads the file back and
  checks every pixel, NaN for NaN;
- `quantized`: floats quantized into gzip tiles, or with a tile that did not quantize and fell
  back to gzip, which carry the time too, so the test reads the file back and checks every
  pixel against `readback.fits`'s, bit for bit, NaN for NaN: the same whole numbers, steps
  and zero points as AstroPy's;
- `seed <zdither0>`: as `quantized`, and the header's `ZDITHER0` is the one AstroPy picks.

Run with AstroPy 8.0.3 and NumPy: `python3 record.py`.
"""

import warnings
import zlib

import numpy as np
from astropy.io import fits

warnings.simplefilter("ignore")
rng = np.random.default_rng(4253)


def whole(kind, shape, spread):
    """Smooth whole numbers of `kind` with noise `spread`, kept inside the type's range."""
    info = np.iinfo(kind)
    middle = (max(info.min, -(2**40)) + min(info.max, 2**40)) / 2
    ramp = np.linspace(0, 3 * spread, shape[1])[None, :]
    values = middle + ramp + rng.normal(0, spread, shape)
    return np.clip(np.round(values), max(info.min, -(2**40)), min(info.max, 2**40)).astype(kind)


def floats(kind, shape, sigma):
    """A ramp plus Gaussian noise of `sigma`, with a NaN and a few exact zeros."""
    values = 500.0 + np.linspace(0, 40, shape[1])[None, :] + rng.normal(0, sigma, shape)
    values[2, 3] = np.nan
    values[1, 1:4] = 0.0
    return values.astype(kind)


mask = np.zeros((12, 40), dtype="i2")
mask[2:5, 3:30] = 3
mask[7, :] = 1
mask[9, 5] = 4000
big = np.zeros((2, 4100), dtype="i4")
big[0, 2:] = 16777215
big[1, ::7] = rng.integers(0, 16777216, big[1, ::7].shape)
full = rng.integers(0, 2**32, (6, 70), dtype="u4")
cases = [
    ("rice_u8", whole("u1", (12, 40), 9), "RICE_1", None, 16.0, -1, 0),
    ("rice_i8", whole("i1", (9, 23), 6), "RICE_1", (4, 5), 16.0, -1, 0),
    ("rice_i16", whole("i2", (12, 40), 900), "RICE_1", None, 16.0, -1, 0),
    ("rice_u16", whole("u2", (9, 23), 300), "RICE_1", (5, 7), 16.0, -1, 0),
    ("rice_i32", whole("i4", (12, 40), 70000), "RICE_1", None, 16.0, -1, 0),
    ("rice_u32", full, "RICE_1", (3, 70), 16.0, -1, 0),
    ("rice_i64", whole("i4", (9, 23), 50).astype("i8"), "RICE_1", None, 16.0, -1, 0),
    ("rice_u64", whole("u4", (9, 23), 50).astype("u8"), "RICE_1", None, 16.0, -1, 0),
    ("plio_mask", mask, "PLIO_1", (6, 20), 16.0, -1, 0),
    ("plio_big", big, "PLIO_1", (2, 4100), 16.0, -1, 0),
    ("plio_u8", whole("u1", (9, 23), 2), "PLIO_1", (9, 23), 16.0, -1, 0),
    ("plio_i64", mask.astype("i8"), "PLIO_1", None, 16.0, -1, 0),
    ("none_i16", whole("i2", (9, 23), 900), "NOCOMPRESS", (4, 4), 16.0, -1, 0),
    ("none_f32", floats("f4", (9, 23), 2.0), "NOCOMPRESS", None, 0.0, -1, 0),
    ("none_i64", whole("i8", (9, 23), 2**35), "NOCOMPRESS", None, 16.0, -1, 0),
    ("none_u64", whole("u8", (9, 23), 2**35), "NOCOMPRESS", (2, 23), 16.0, -1, 0),
    ("gzip1_u8", whole("u1", (12, 40), 9), "GZIP_1", None, 16.0, -1, 0),
    ("gzip1_i64", whole("i8", (9, 23), 2**35), "GZIP_1", (4, 6), 16.0, -1, 0),
    ("gzip1_f64", floats("f8", (9, 23), 2.0), "GZIP_1", None, 0.0, -1, 0),
    ("gzip2_i16", whole("i2", (12, 40), 900), "GZIP_2", (5, 9), 16.0, -1, 0),
    ("gzip2_u32", whole("u4", (9, 23), 70000), "GZIP_2", None, 16.0, -1, 0),
    ("gzip2_f32", floats("f4", (12, 40), 2.0), "GZIP_2", None, 0.0, -1, 0),
    ("quant_round", floats("f4", (12, 40), 2.0), "RICE_1", None, -0.5, -1, 0),
    ("quant_noise", floats("f4", (12, 40), 2.0), "RICE_1", None, 16.0, -1, 0),
    ("quant_dither1", floats("f4", (12, 40), 2.0), "RICE_1", (4, 10), -0.25, 1, 7),
    ("quant_dither2", floats("f8", (9, 23), 2.0), "GZIP_2", None, -1.0, 2, 10000),
    ("quant_checksum", floats("f4", (12, 40), 2.0), "GZIP_1", (3, 12), 8.0, 1, -1),
    ("quant_short", floats("f4", (8, 8), 2.0), "RICE_1", None, 16.0, 1, 3),
    ("line_i16", whole("i2", (1, 300), 900)[0], "RICE_1", (64,), 16.0, -1, 0),
    ("line_u16", whole("u2", (1, 90), 300)[0], "GZIP_1", None, 16.0, -1, 0),
    ("line_mask", mask[7:10].reshape(-1), "PLIO_1", (50,), 16.0, -1, 0),
    ("line_f32", floats("f4", (4, 50), 2.0)[2], "GZIP_2", None, 0.0, -1, 0),
    ("cube_i32", whole("i4", (12, 40), 900).reshape(3, 8, 20), "RICE_1", (2, 3, 7), 16.0, -1, 0),
    ("cube_u8", whole("u1", (12, 40), 9).reshape(4, 6, 20), "NOCOMPRESS", None, 16.0, -1, 0),
    ("cube_i64", whole("i8", (12, 40), 2**35).reshape(2, 12, 20), "GZIP_1", (1, 5, 20), 16.0, -1,
     0),
    ("cube_f64", floats("f8", (12, 40), 2.0).reshape(3, 4, 40), "RICE_1", (1, 2, 40), -0.5, 1, 77),
    ("quant_tile_f32", floats("f4", (12, 40), 2.0), "RICE_1", (12, 40), 16.0, 1, 5),
    ("quant_tile_f64", floats("f8", (12, 40), 2.0), "RICE_1", (6, 40), 4.0, 2, 9),
    ("quant_plain_f64", floats("f8", (12, 40), 2.0), "GZIP_2", (3, 40), 16.0, -1, 0),
    ("hcompress_i16", whole("i2", (40, 50), 900), "HCOMPRESS_1", None, 16.0, -1, 0),
    ("hcompress_last", whole("i2", (35, 9), 30), "HCOMPRESS_1", None, 16.0, -1, 0),
    ("hcompress_u8", whole("u1", (12, 40), 9), "HCOMPRESS_1", None, 16.0, -1, 0),
    ("hcompress_flat", np.full((8, 60), 7, "i2"), "HCOMPRESS_1", (8, 60), 16.0, -1, 0),
    ("hcompress_u32", full, "HCOMPRESS_1", (6, 33), 16.0, -1, 0),
    ("hcompress_i64", whole("i4", (9, 23), 50).astype("i8"), "HCOMPRESS_1", (5, 9), 16.0, -1, 0),
    ("hcompress_f32", floats("f4", (12, 40), 2.0), "HCOMPRESS_1", (6, 20), 16.0, 1, 5),
    ("hcompress_f64", floats("f8", (12, 40), 2.0), "HCOMPRESS_1", None, -0.5, -1, 0),
    ("hcompress_cube", whole("i4", (12, 40), 900).reshape(3, 8, 20), "HCOMPRESS_1", (1, 8, 20),
     16.0, -1, 0),
]
hdus = [fits.PrimaryHDU()]
backs = [fits.PrimaryHDU()]
lines = []
for number, (name, data, codec, tile, level, method, seed) in enumerate(cases, start=1):
    hdus.append(fits.ImageHDU(data))
    settings = dict(compression_type=codec, quantize_level=level)
    settings.update(quantize_method=method, dither_seed=seed)
    if tile is not None:
        settings["tile_shape"] = tile
    fits.CompImageHDU(data, **settings).writeto("astropy.fits", overwrite=True)
    raw = open("astropy.fits", "rb").read()
    backs.append(fits.ImageHDU(fits.getdata("astropy.fits", 1)))
    shown = tile if tile is not None else (1,) * (data.ndim - 1) + (data.shape[-1],)
    quantized = data.dtype.kind == "f" and level != 0.0
    whole = not quantized
    if quantized:
        with fits.open("astropy.fits", disable_image_compression=True) as written:
            whole = bool(np.all(written[1].data["ZSCALE"] != 0))
    whole_numbers = data.dtype.kind != "f" or whole
    if codec in ("RICE_1", "PLIO_1", "HCOMPRESS_1", "NOCOMPRESS") and whole_numbers:
        check = f"crc {zlib.crc32(raw)} {len(raw)}"
    elif not quantized:
        check = "exact"
    else:
        check = "quantized"
    if seed == -1:
        with fits.open("astropy.fits", disable_image_compression=True) as written:
            check = f"seed {written[1].header['ZDITHER0']}"
    dtype = data.dtype.newbyteorder("=").name
    kind = {"uint8": "u8", "int8": "i8", "int16": "i16", "uint16": "u16", "int32": "i32",
            "uint32": "u32", "int64": "i64", "uint64": "u64", "float32": "f32",
            "float64": "f64"}[dtype]
    tiles = ",".join(str(size) for size in shown)
    lines.append(f"{name} {number} {kind} {data.ndim} {codec} {tiles} {level} {method} {seed} "
                 + check)
fits.HDUList(hdus).writeto("images.fits", overwrite=True)
fits.HDUList(backs).writeto("readback.fits", overwrite=True)
open("cases.txt", "w").write("\n".join(lines) + "\n")

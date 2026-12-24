"""Writes the tile-compressed images of `tests/build/fits_compressed.rs` with AstroPy 8.0.3,
and `compressed.txt`, the pixels AstroPy reads from each (roadmap 4.2.5.3).

Each codec gets one file, `<codec>.fits`: an empty primary HDU, then one compressed image HDU
for each case below. A line of `compressed.txt` names a file, an HDU, `f`, `i` or `u` for how
the test reads it (as `f64`s, exact for every image here, or as `i64`s or `u64`s), the rank, the
shape, then every pixel in row-major order: Python's shortest text of each float, `nan` for NaN.

Run with `/path/to/python -I record.py` in this directory; it needs AstroPy and NumPy. The
pixels come out the same on every run; the files' bytes do not, since AstroPy stamps each
gzipped tile with the time and seeds `ZDITHER0` from the clock where no seed is given.
"""

import warnings

import numpy as np
from astropy.io import fits

rng = np.random.default_rng(4253)


def smooth(shape, scale, dtype):
    """A smooth field with noise, as an image of the sky is."""
    grids = np.meshgrid(*[np.linspace(0.0, 3.0, n) for n in shape], indexing="ij")
    field = sum(np.sin(grid * (k + 1)) for k, grid in enumerate(grids))
    return (field * scale + rng.normal(0.0, scale / 20.0, shape)).astype(dtype)


def integers(shape, low, high, dtype):
    return rng.integers(low, high, shape).astype(dtype)


def mask(shape, longest=40):
    """Runs of a few values, as a mask or a segmentation image has."""
    image = np.zeros(shape, dtype=np.int32)
    flat = image.reshape(-1)
    at = 0
    while at < flat.size:
        run = int(rng.integers(1, longest))
        flat[at : at + run] = int(rng.choice([0, 0, 1, 5, 4095, 4096, 70000, 16777215]))
        at += run
    return image


def floats(shape, dtype, nans=0):
    image = smooth(shape, 100.0, dtype)
    if nans:
        flat = image.reshape(-1)
        flat[rng.choice(flat.size, nans, replace=False)] = np.nan
    return image


def with_zeros(shape, dtype):
    image = floats(shape, dtype)
    image.reshape(-1)[::7] = 0.0
    return image


# (image, keywords of CompImageHDU) for each case; a codec lists the cases it takes.
INTEGER = [
    (integers((7, 9), 0, 256, np.uint8), {"tile_shape": (3, 4)}),
    (integers((7, 9), -128, 128, np.int8), {"tile_shape": (7, 9)}),
    (smooth((20, 31), 2000.0, np.int16), {"tile_shape": (5, 31)}),
    (integers((20, 31), -32768, 32768, np.int16), {"tile_shape": (8, 8)}),
    (integers((13, 17), 0, 65536, np.uint16), {"tile_shape": (13, 17)}),
    (smooth((16, 16), 1.0e8, np.int32), {"tile_shape": (4, 16)}),
    (integers((9, 11), -(2**31), 2**31, np.int32), {"tile_shape": (9, 1)}),
    (integers((40,), -1000, 1000, np.int16), {"tile_shape": (16,)}),
    (integers((3, 5, 7), -500, 500, np.int32), {"tile_shape": (2, 2, 3)}),
    (integers((3, 5, 7), 0, 2**32, np.uint32), {"tile_shape": (1, 5, 7)}),
    (np.zeros((6, 6), np.int16), {"tile_shape": (6, 6)}),
    (np.full((4, 70), -7, np.int32), {"tile_shape": (1, 70)}),
]
WIDE = [
    (integers((5, 6), -(2**62), 2**62, np.int64), {"tile_shape": (2, 6)}),
    (integers((5, 6), 0, 2**63, np.uint64), {"tile_shape": (5, 6)}),
]
FLOAT = [
    (floats((12, 20), np.float32), {"tile_shape": (4, 20)}),
    (floats((12, 20), np.float64), {"tile_shape": (12, 5)}),
    (floats((12, 20), np.float32, nans=9), {"tile_shape": (3, 20)}),
    (
        floats((12, 20), np.float32),
        {"tile_shape": (4, 20), "quantize_method": 1, "dither_seed": 17},
    ),
    (
        floats((20, 40), np.float32, nans=5),
        {"tile_shape": (10, 40), "quantize_method": 1, "dither_seed": 9999},
    ),
    (
        with_zeros((12, 20), np.float32),
        {"tile_shape": (6, 20), "quantize_method": 2, "dither_seed": 3},
    ),
    (
        floats((12, 20), np.float64),
        {"tile_shape": (12, 20), "quantize_method": 1, "dither_seed": 1},
    ),
    (
        floats((12, 20), np.float32),
        {"tile_shape": (4, 20), "quantize_level": 4.0, "quantize_method": 1, "dither_seed": 5},
    ),
    (
        floats((12, 20), np.float32),
        {"tile_shape": (4, 20), "quantize_level": -0.01, "dither_seed": 5},
    ),
    (np.full((6, 8), 3.25, np.float32), {"tile_shape": (6, 8)}),
]
# A tile of more than 10,000 pixels runs off the end of the dither's random numbers.
LONG = [
    (
        floats((200, 60), np.float32),
        {"tile_shape": (200, 60), "quantize_method": 1, "dither_seed": 8},
    ),
]
CASES = {
    "NOCOMPRESS": INTEGER + WIDE + FLOAT,
    "GZIP_1": INTEGER + WIDE + FLOAT,
    "GZIP_2": INTEGER + WIDE + FLOAT,
    "RICE_1": INTEGER + FLOAT + LONG,
    "PLIO_1": [
        (mask((20, 30)).astype(np.int32), {"tile_shape": (5, 30)}),
        (mask((20, 30)).clip(0, 32767).astype(np.int16), {"tile_shape": (20, 30)}),
        (mask((40,)).clip(0, 255).astype(np.uint8), {"tile_shape": (40,)}),
        (mask((3, 4, 50)), {"tile_shape": (1, 4, 50)}),
        (np.zeros((5, 5), np.int32), {"tile_shape": (5, 5)}),
        (mask((10, 30), longest=3), {"tile_shape": (10, 30)}),
        (integers((10, 30), 0, 12, np.int32), {"tile_shape": (2, 30)}),
        (mask((2, 9000), longest=6000), {"tile_shape": (2, 9000)}),
    ],
    # `hcomp_scale` above 1 loses detail; tiles are 4 pixels or more on each of two sides.
    "HCOMPRESS_1": [
        (smooth((20, 31), 2000.0, np.int16), {"tile_shape": (20, 31)}),
        (smooth((45, 38), 300.0, np.int32), {"tile_shape": (16, 38), "hcomp_scale": 4}),
        (smooth((45, 38), 300.0, np.int32), {"tile_shape": (15, 17), "hcomp_scale": 25}),
        (integers((9, 11), -(2**31), 2**31, np.int32), {"tile_shape": (9, 6)}),
        (integers((13, 17), 0, 256, np.uint8), {"tile_shape": (13, 17), "hcomp_scale": 3}),
        (integers((13, 17), 0, 65536, np.uint16), {"tile_shape": (9, 13)}),
        (np.full((64, 70), -7, np.int32), {"tile_shape": (64, 70)}),
        (np.zeros((6, 6), np.int16), {"tile_shape": (6, 6), "hcomp_smooth": 1}),
        (integers((3, 5, 7), -500, 500, np.int32), {"tile_shape": (1, 5, 7)}),
        (floats((12, 20), np.float32, nans=9), {"tile_shape": (6, 20)}),
        (
            floats((12, 20), np.float64),
            {"tile_shape": (12, 20), "quantize_method": 1, "dither_seed": 1},
        ),
        # The header keeps the 3.5, the tiles 3.
        (smooth((21, 26), 900.0, np.int32), {"tile_shape": (21, 26), "hcomp_scale": 3.5}),
        # Below 2, a negative one too, nothing is lost, so there is nothing to smooth.
        (
            smooth((19, 22), 900.0, np.int32),
            {"tile_shape": (19, 22), "hcomp_scale": -3, "hcomp_smooth": 1},
        ),
    ],
}


def text(value):
    return repr(float(value)) if np.isfinite(value) else "nan"


def main():
    lines = []
    for codec, cases in CASES.items():
        hdus = [fits.PrimaryHDU()]
        for image, keywords in cases:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                hdus.append(fits.CompImageHDU(image, compression_type=codec, **keywords))
        path = f"{codec}.fits"
        fits.HDUList(hdus).writeto(path, overwrite=True)
        for ext in range(1, len(hdus)):
            read = fits.getdata(path, ext)
            wide = read.dtype.kind in "iu" and read.dtype.itemsize == 8
            kind = ("u" if read.dtype.kind == "u" else "i") if wide else "f"
            values = [str(int(v)) for v in read.reshape(-1)] if wide else [
                text(v) for v in read.reshape(-1)
            ]
            shape = ",".join(str(n) for n in read.shape)
            lines.append(f"{path} {ext} {kind} {read.ndim} {shape} " + " ".join(values))
    # Smoothing on reading, of a tile that lost detail, is not read: the test expects its error.
    image = np.arange(64, dtype=np.int16).reshape(8, 8)
    keywords = {"tile_shape": (8, 8), "hcomp_scale": 5, "hcomp_smooth": 1}
    hdu = fits.CompImageHDU(image, compression_type="HCOMPRESS_1", **keywords)
    hdu.writeto("smoothed.fits", overwrite=True)
    with open("compressed.txt", "w") as out:
        out.write("\n".join(lines) + "\n")


main()

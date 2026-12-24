"""Writes `modes.txt`, what each PNG file of `../png/images.txt` holds in every mode of `images`.

A line is a name, the mode the file opens in, and the CRC-32 of its samples in each mode of
`MODES`. Pillow 13.0.0 converts among its own 8-bit modes, starting from the colours `pypng`
0.20220715.0 reads. It has no 16-bit or float colour, so NumPy works those out here, from the rules
the reference page states. Run it from this directory with those three packages installed.
"""

import zlib

import numpy as np
import png
from PIL import Image

SUFFIXES = {8: "", 16: ";16", 32: ";F"}
CODES = ["L", "LA", "RGB", "RGBA"]
TOPS = {8: 255, 16: 65535}
TYPES = {8: "u1", 16: "<u2", 32: "<f4"}


def name_of(depth, channels):
    """The mode of `depth` bits a sample and `channels` channels."""
    name = CODES[channels - 1] + SUFFIXES[depth]
    return "I;16" if name == "L;16" else name


MODES = [(depth, channels) for depth in (8, 16, 32) for channels in (1, 2, 3, 4)]


def opened(data):
    """The picture in the PNG file `data` and its bits a sample: 16 when the file has them, else
    8, with palettes as their colours and transparent colours as alpha."""
    reader = png.Reader(bytes=data)
    reader.preamble()
    if reader.bitdepth == 16 and reader.trns is None:
        width, height, rows, info = reader.read()
    elif reader.bitdepth == 16:
        width, height, rows, info = reader.asDirect()
    elif reader.colormap or reader.trns is not None:
        width, height, rows, info = reader.asRGBA8() if reader.trns else reader.asRGB8()
        if reader.trns and reader.greyscale and not reader.colormap:
            pixels = np.vstack([np.asarray(row) for row in rows]).reshape(height, width, 4)
            return pixels[:, :, [0, 3]].astype("u1"), 8
    else:
        width, height, rows, info = reader.read()
    pixels = np.vstack([np.asarray(row, dtype=np.int64) for row in rows])
    pixels = pixels.reshape(height, width, info["planes"])
    if reader.bitdepth < 8 and info["planes"] == 1 and not reader.colormap:
        pixels = pixels * 255 // (2**reader.bitdepth - 1)
    if reader.bitdepth == 16:
        return pixels.astype("<u2"), 16
    return pixels.astype("u1"), 8


def changed(pixels, depth, wanted):
    """`pixels` of `depth` bits a sample at `wanted` bits, their scale kept."""
    if depth == wanted:
        return pixels
    if wanted == 32:
        return (pixels.astype("f4") / np.float32(TOPS[depth])).astype("<f4")
    if depth == 32:
        steps = np.floor(np.clip(pixels.astype("f8"), 0, 1) * TOPS[wanted] + 0.5)
        return steps.astype(TYPES[wanted])
    whole = pixels.astype(np.int64)
    return (whole * 257 if wanted == 16 else (whole + 128) // 257).astype(TYPES[wanted])


def regrouped(pixels, depth, channels):
    """`pixels` with `channels` channels: by Pillow at 8 bits, else by its rules in NumPy."""
    held = pixels.shape[2]
    if depth == 8:
        plane = pixels[:, :, 0] if held == 1 else pixels
        converted = Image.fromarray(plane).convert(CODES[channels - 1])
        return np.asarray(converted).reshape(pixels.shape[0], pixels.shape[1], channels)
    color = pixels[:, :, : 3 if held >= 3 else 1]
    if channels >= 3:
        color = np.broadcast_to(color, (*pixels.shape[:2], 3))
    elif held >= 3 and depth == 16:
        grey = (color.astype(np.int64) @ np.array([19595, 38470, 7471]) + 32768) >> 16
        color = grey.astype("<u2")[:, :, None]
    elif held >= 3:
        wide = color.astype("f8")
        grey = 0.299 * wide[:, :, 0] + 0.587 * wide[:, :, 1] + 0.114 * wide[:, :, 2]
        color = grey.astype("<f4")[:, :, None]
    if channels in (1, 3):
        return color
    opaque = np.full((*pixels.shape[:2], 1), 1 if depth == 32 else 65535, TYPES[depth])
    alpha = pixels[:, :, held - 1 :] if held in (2, 4) else opaque
    return np.concatenate([color, alpha], axis=2)


def converted(pixels, depth, wanted, channels):
    """`pixels` of `depth` bits in the mode of `wanted` bits and `channels` channels, with the
    channels changed at the finer of the two."""
    between = max(depth, wanted)
    if pixels.shape[2] == channels:
        return changed(pixels, depth, wanted)
    return changed(regrouped(changed(pixels, depth, between), between, channels), between, wanted)


with open("../png/images.txt") as files, open("modes.txt", "w") as out:
    for line in files:
        name, text, height, width, channels, check = line.split()
        pixels, depth = opened(bytes.fromhex(text))
        assert pixels.shape == (int(height), int(width), int(channels)), name
        assert zlib.crc32(pixels.tobytes()) == int(check), name
        checks = [
            zlib.crc32(np.ascontiguousarray(converted(pixels, depth, *mode)).tobytes())
            for mode in MODES
        ]
        # The colour type 3 of the header is a picture with a palette.
        mode = "P" if bytes.fromhex(text)[25] == 3 else name_of(depth, pixels.shape[2])
        print(name, mode, *checks, file=out)

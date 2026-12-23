"""Writes `qoi.txt` and `qoi_damaged.txt`, the files that `qoi.byn` reads (roadmap 4.8.19.4).

Every file is built here from the specification of QOI or the manual page of farbfeld, and the
picture noted beside it is the one it was built from. The script also prints where Pillow, which
reads QOI, sees another picture. Needs NumPy and Pillow: `python3 record_qoi.py`.
"""

import io
import struct
import zlib

import numpy as np
from PIL import Image

RANDOM = np.random.default_rng(22)
END = bytes(7) + b"\1"


def head(width, height, channels, space=0):
    """The header of a QOI file."""
    return b"qoif" + struct.pack(">IIBB", width, height, channels, space)


def place(pixel):
    """Where a pixel goes among the 64 seen lately."""
    red, green, blue, alpha = pixel
    return (red * 3 + green * 5 + blue * 7 + alpha * 11) % 64


def signed(step):
    """`step` between two bytes as the shorter way round, -128 to 127."""
    return (step + 128) % 256 - 128


def pieces(pixels, forms=("seen", "small", "large")):
    """The `pixels`, each four numbers, as pieces of the kinds in `forms`, whole ones and runs."""
    out, seen, before, run = b"", [(0, 0, 0, 0)] * 64, (0, 0, 0, 255), 0
    for pixel in pixels:
        pixel = tuple(int(value) for value in pixel)
        if pixel == before:
            run += 1
            if run == 62:
                out, run = out + bytes([0xC0 | 61]), 0
            continue
        if run:
            out, run = out + bytes([0xC0 | run - 1]), 0
        red, green, blue = (signed(pixel[i] - before[i]) for i in range(3))
        if "seen" in forms and seen[place(pixel)] == pixel:
            out += bytes([place(pixel)])
        elif pixel[3] != before[3]:
            out += b"\xff" + bytes(pixel)
        elif "small" in forms and all(-2 <= step <= 1 for step in (red, green, blue)):
            out += bytes([0x40 | red + 2 << 4 | green + 2 << 2 | blue + 2])
        elif (
            "large" in forms
            and -32 <= green <= 31
            and all(-8 <= step - green <= 7 for step in (red, blue))
        ):
            out += bytes([0x80 | green + 32, red - green + 8 << 4 | blue - green + 8])
        else:
            out += b"\xfe" + bytes(pixel[:3])
        seen[place(pixel)] = pixel
        before = pixel
    return out + (bytes([0xC0 | run - 1]) if run else b"")


def pictures():
    """Pictures that need every kind of piece, by name."""
    noise = RANDOM.integers(0, 256, (6, 9, 4))
    yield "noise", noise
    walk = RANDOM.integers(-2, 2, (8, 12, 4)).reshape(-1, 4).cumsum(axis=0).reshape(8, 12, 4) % 256
    walk[..., 3] = 255
    yield "walk", walk
    slope = (RANDOM.integers(-32, 32, (96, 1)) + RANDOM.integers(-8, 8, (96, 4))).cumsum(
        axis=0
    ) % 256
    slope[:, 3] = 255
    yield "slope", slope.reshape(8, 12, 4)
    few = noise.reshape(-1, 4)[:5][RANDOM.integers(0, 5, (9, 9))]
    yield "few-colours", few
    for length in (1, 61, 62, 63, 124, 125):
        line = np.zeros((1, length + 2, 4), int)
        line[..., 3] = 255
        line[0, 0] = line[0, -1] = (1, 2, 3, 255)
        yield f"run-{length}", line
    black = np.zeros((3, 40, 4), int)
    yield "clear", black
    black = black.copy()
    black[..., 3] = 255
    yield "black", black


def good():
    """Each file that must be read, by name, with its picture."""
    for name, picture in pictures():
        height, width = picture.shape[:2]
        shown = picture.astype(np.uint8)
        body = pieces(picture.reshape(-1, 4))
        yield f"write-{name}-4", head(width, height, 4) + body + END, shown
        solid = picture.copy()
        solid[..., 3] = 255
        body = pieces(solid.reshape(-1, 4))
        yield f"write-{name}-3", head(width, height, 3) + body + END, shown[..., :3]
        for forms in ((), ("small",), ("large",), ("seen",)):
            body = pieces(picture.reshape(-1, 4), forms)
            kind = "-".join(forms) or "whole"
            yield f"{name}-{kind}", head(width, height, 4, 1) + body + END, shown
    fine = head(2, 1, 3) + b"\xfe\1\2\3\xfe\4\5\6"
    yield "no-end", fine, np.array([[[1, 2, 3], [4, 5, 6]]], np.uint8)
    yield "long-run", head(2, 1, 3) + b"\xfd" + END, np.zeros((1, 2, 3), np.uint8)
    for width, height in ((1, 1), (5, 3)):
        deep = RANDOM.integers(0, 65536, (height, width, 4)).astype(np.uint16)
        body = b"farbfeld" + struct.pack(">II", width, height) + deep.astype(">u2").tobytes()
        yield f"write-farbfeld-{width}", body, deep


def damaged():
    """Files with one thing wrong, by name."""
    yield "empty", b""
    yield "not-qoi", b"qoig" + bytes(30)
    yield "cut-header", head(2, 2, 3)[:13]
    yield "zero-width", head(0, 2, 3) + bytes(20)
    yield "zero-height", head(2, 0, 3) + bytes(20)
    yield "two-channels", head(2, 2, 2) + bytes(20)
    yield "strange-space", head(2, 2, 3, 2) + bytes(20)
    yield "past-limit", head(2000, 2000, 3) + bytes(20)
    yield "few-bytes", head(1000, 1000, 3) + bytes(20)
    yield "cut-pixels", head(2, 2, 3) + b"\0\0\0"
    yield "cut-whole", head(2, 1, 3) + b"\0\xfe\1\2"
    yield "cut-alpha", head(2, 1, 4) + b"\0\xff\1\2\3"
    yield "cut-step", head(2, 1, 3) + b"\0\x80"
    yield "farbfeld-cut-header", b"farbfeld\0\0\0\1\0\0\0"
    yield "farbfeld-zero", b"farbfeld\0\0\0\0\0\0\0\1" + bytes(8)
    yield "farbfeld-past-limit", b"farbfeld" + struct.pack(">II", 2000, 2000)
    yield "farbfeld-cut", b"farbfeld\0\0\0\1\0\0\0\1" + bytes(7)


def main():
    """Writes both lists, checking the first against Pillow."""
    seen = 0
    with open("qoi.txt", "w") as out:
        for name, data, picture in good():
            crc = zlib.crc32(picture.tobytes())
            print(name, data.hex(), *picture.shape, 8 * picture.itemsize, crc, file=out)
            if picture.itemsize == 2:
                continue
            try:
                found = np.asarray(Image.open(io.BytesIO(data)))
            except (OSError, ValueError, IndexError) as error:
                print(f"{name}: Pillow says {error}")
                continue
            same = np.array_equal(found, picture)
            seen += same
            if not same:
                print(f"{name}: Pillow differs")
    print(f"{seen} pictures are the same in Pillow")
    with open("qoi_damaged.txt", "w") as out:
        for name, data in damaged():
            print(name, data.hex() or "-", file=out)


if __name__ == "__main__":
    main()

"""Writes `turns.txt`, files with a note that says how the camera was held, and what they show, and
`pages.txt`, a TIFF file of two pages.

A line is a name, the file in hexadecimal, and the width, the height and the RGB samples, in
hexadecimal, of the picture that Pillow 13.0.0's `ImageOps.exif_transpose` makes of it. Run it from
this directory with NumPy and Pillow installed.
"""

import io
import struct

import numpy as np
from PIL import Image, ImageOps

COLORS = np.array(
    [
        [[230, 40, 40], [40, 200, 40], [50, 50, 220]],
        [[250, 250, 250], [20, 20, 20], [220, 200, 40]],
    ],
    np.uint8,
)


def note(orientation, order):
    """An Exif note with nothing but `orientation`, in the byte `order` of `struct`."""
    head = b"II" if order == "<" else b"MM"
    entry = struct.pack(order + "HHIHH", 274, 3, 1, orientation, 0)
    tail = struct.pack(order + "I", 0)
    return b"Exif\0\0" + head + struct.pack(order + "HIH", 42, 8, 1) + entry + tail


def line(name, data):
    """The line for the file `data`."""
    shown = ImageOps.exif_transpose(Image.open(io.BytesIO(data))).convert("RGB")
    print(name, data.hex(), *shown.size, shown.tobytes().hex(), file=OUT)


def saved(image, **options):
    """The bytes of the file that Pillow makes of `image`."""
    out = io.BytesIO()
    image.save(out, **options)
    return out.getvalue()


with open("turns.txt", "w") as OUT:
    small = Image.fromarray(COLORS)
    large = Image.fromarray(COLORS.repeat(8, 0).repeat(8, 1))
    for turn in range(1, 9):
        line(f"tiff-{turn}", saved(small, format="TIFF", tiffinfo={274: turn}))
        order = "<" if turn % 2 else ">"
        line(f"jpeg-{turn}", saved(large, format="JPEG", quality=95, exif=note(turn, order)))
    line("no-note", saved(large, format="JPEG", quality=95))
    line("no-such-turn", saved(large, format="JPEG", quality=95, exif=note(9, "<")))
    damaged = bytearray(note(6, "<"))
    damaged[10] = 200  # the first page now starts past the end of the note
    data = saved(large, format="JPEG", quality=95)
    segment = b"\xff\xe1" + struct.pack(">H", len(damaged) + 2) + damaged
    print("damaged-note", (data[:2] + segment + data[2:]).hex(), *large.size,
          Image.open(io.BytesIO(data)).tobytes().hex(), file=OUT)
with open("pages.txt", "w") as OUT:
    pages = [Image.new("L", (3, 2), 9), Image.new("RGB", (5, 4), (1, 2, 3))]
    print(saved(pages[0], format="TIFF", save_all=True, append_images=pages[1:]).hex(), file=OUT)

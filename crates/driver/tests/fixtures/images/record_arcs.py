"""Writes `arcs.txt`, the pixels Pillow 13.0.0 covers with arcs, chords, slices of a pie and polygons.

Each line is a shape as `arcs.byn` reads it: its kind, its width, 0 when it is filled, its two
angles, its numbers, `=`, and the CRC-32 of a picture 61 pixels wide and 47 high with the shape in
white. The shapes come from a fixed seed and reach past every side of the picture. Run it from this
directory with Pillow installed. A number and a seed given to it make another list, for a longer
comparison by hand.
"""

import random
import sys
import zlib

from PIL import Image, ImageDraw

SIZE = (61, 47)
FIXED = [
    ("arc", 1, (0, 360), [5, 5, 50, 40]),
    ("arc", 1, (0, 0), [5, 5, 50, 40]),
    ("arc", 3, (30, 1000), [5, 5, 50, 40]),
    ("arc", 3, (300, 30), [5, 5, 50, 40]),
    ("arc", 2, (10, 200), [7, 7, 7, 7]),
    ("chord", 0, (0, 180), [5, 5, 50, 40]),
    ("chord", 2, (90, 270), [5, 5, 40, 40]),
    ("chord", 0, (20, 20), [5, 5, 40, 40]),
    ("pieslice", 0, (0, 90), [5, 5, 50, 40]),
    ("pieslice", 0, (45, 46), [0, 0, 60, 46]),
    ("pieslice", 4, (0, 270), [5, 5, 50, 40]),
    ("pieslice", 30, (200, 300), [5, 5, 50, 40]),
    ("pieslice", 0, (0, 45), [-20000, -20000, 20000, 20000]),
    ("arc", 2, (285.349, 645.349), [5, 5, 50, 40]),
    ("chord", 2, (292.204, 652.204), [5, 5, 40, 40]),
    ("pieslice", 0, (200.1756887032014, 560.1756887032013), [5, 5, 50, 40]),
    ("polygon", 0, (0, 0), [5, 5, 50, 5, 50, 5, 20, 40]),
    ("polygon", 1, (0, 0), [5, 5, 50, 5]),
    ("polygon", 5, (0, 0), [5, 5, 50, 20]),
    ("polygon", 3, (0, 0), [5, 5, 50, 5, 50, 40, 5, 40, 5, 5]),
    ("polygon", 0, (0, 0), [30, 2, 40, 44, 5, 15, 55, 15, 20, 44]),
]


def shapes(count, seed):
    """The shapes above, and `count` more."""
    yield from FIXED
    chance = random.Random(seed)
    for i in range(count):
        kind = ["arc", "chord", "pieslice", "polygon"][i % 4]
        width = chance.choice([0, 0, 1, 2, 3, 5, 9, 25])
        if kind == "polygon":
            corners = [chance.randint(-15, 75) for _ in range(2 * chance.choice([2, 3, 3, 4, 5, 8]))]
            if chance.random() < 0.3:
                corners[3] = corners[1]
            yield kind, width, (0, 0), corners
            continue
        x0, y0, x1, y1 = [chance.randint(-15, 75) for _ in range(4)]
        box = [min(x0, x1), min(y0, y1), max(x0, x1), max(y0, y1)]
        step = chance.choice([90, 45, 30, 1, 0])
        angles = [
            chance.randint(-720, 720) // step * step if step else round(chance.uniform(-720, 720), 3)
            for _ in range(2)
        ]
        yield kind, max(width, 1) if kind == "arc" else width, angles, box


count, seed = (int(word) for word in sys.argv[1:]) if len(sys.argv) > 1 else (800, 1)
with open("arcs.txt", "w") as out:
    for kind, width, angles, numbers in shapes(count, seed):
        image = Image.new("L", SIZE)
        draw = ImageDraw.Draw(image)
        places = [numbers] if kind == "polygon" else [numbers, *angles]
        if kind == "arc":
            draw.arc(*places, fill=255, width=width)
        elif width == 0:
            getattr(draw, kind)(*places, fill=255)
        else:
            getattr(draw, kind)(*places, outline=255, width=width)
        print(kind, width, *angles, *numbers, "=", zlib.crc32(image.tobytes()), file=out)

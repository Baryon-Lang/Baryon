"""Writes `shapes.txt`, the pixels Pillow 13.0.0 covers with lines, rectangles and ellipses, and
`colors.txt`, the pixels it makes of colours written as text.

Each line of the first is a shape as `shapes.byn` reads it: its kind, its width, 0 when it is
filled, its numbers, `=`, and the CRC-32 of a picture 61 pixels wide and 47 high with the shape in
white. The shapes come from a fixed seed and reach past every side of the picture. Each line of the
second is a mode, a colour and its samples. Run it from this directory with Pillow installed.
"""

import random
import zlib

from PIL import Image, ImageColor, ImageDraw

SIZE = (61, 47)
FIXED = [
    ("line", 1, [5, 5, 5, 5]),
    ("line", 4, [5, 5, 5, 5]),
    ("line", 1, [0, 0, 60, 46]),
    ("line", 1, [60, 46, 0, 0]),
    ("line", 3, [-100, 20, 200, 20]),
    ("line", 3, [20, -100, 20, 200]),
    ("rectangle", 0, [0, 0, 60, 46]),
    ("rectangle", 40, [10, 10, 30, 20]),
    ("rectangle", 1, [7, 7, 7, 7]),
    ("rectangle", 0, [70, 50, 80, 60]),
    ("ellipse", 0, [0, 0, 60, 46]),
    ("ellipse", 1, [7, 7, 7, 7]),
    ("ellipse", 1, [7, 7, 8, 30]),
    ("ellipse", 1, [7, 7, 30, 7]),
    ("ellipse", 50, [10, 10, 30, 20]),
    ("ellipse", 3, [-2000, -1500, 40, 30]),
    ("ellipse", 1, [-20000, 5, 20000, 40]),
]


def shapes():
    """The shapes above, and 600 more."""
    yield from FIXED
    chance = random.Random(1)
    for i in range(600):
        numbers = [chance.randint(-15, 75) for _ in range(4)]
        kind = ["line", "rectangle", "ellipse"][i % 3]
        if kind == "line":
            for _ in range(chance.choice([0, 0, 1, 3])):
                numbers += [chance.randint(-15, 75) for _ in range(2)]
            yield kind, chance.choice([1, 1, 2, 3, 4, 5, 8, 13, 20]), numbers
        else:
            x0, y0, x1, y1 = numbers
            box = [min(x0, x1), min(y0, y1), max(x0, x1), max(y0, y1)]
            yield kind, chance.choice([0, 0, 1, 2, 3, 5, 9, 25]), box


with open("shapes.txt", "w") as out:
    for kind, width, numbers in shapes():
        image = Image.new("L", SIZE)
        draw = ImageDraw.Draw(image)
        if kind == "line":
            draw.line(numbers, fill=255, width=width)
        elif width == 0:
            getattr(draw, kind)(numbers, fill=255)
        else:
            getattr(draw, kind)(numbers, outline=255, width=width)
        print(kind, width, *numbers, "=", zlib.crc32(image.tobytes()), file=out)

TEXTS = list(ImageColor.colormap) + [
    "#f80", "#F80", "#f80c", "#ff8800", "#FF8800", "#12345678", "RGB(1, 2, 3)", "rgb( 10 ,20,255 )",
    "rgba(1, 2, 3, 0)", "DarkSlateGray",
]
with open("colors.txt", "w") as out:
    for mode in ["L", "LA", "RGB", "RGBA"]:
        for text in TEXTS:
            color = ImageColor.getcolor(text, mode)
            samples = color if isinstance(color, tuple) else (color,)
            print(mode, text, " ".join(map(str, samples)), sep="|", file=out)

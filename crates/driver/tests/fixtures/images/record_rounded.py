"""Writes `rounded.txt`, the pixels Pillow 13.0.0 gives a rectangle with round corners.

Each line is a shape as `rounded.byn` reads it: the four edges, the radius, the width of the outline,
the corners as four digits, or `-` for a call without them, the filling and the outline, each a
number or `-`, `=`, and the CRC-32 of a grey picture 61 pixels wide and 47 high with the shape on
black. The shapes come from a fixed seed and reach past every side of the picture. Pillow refuses to
draw some shapes with a straight corner and a large radius, and those are left out. Run it from this
directory with Pillow installed. A number and a seed given to it make another list, for a longer
comparison by hand.
"""

import random
import sys
import zlib

from PIL import Image, ImageDraw

SIZE = (61, 47)


def main() -> None:
    """Writes the list."""
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 700
    source = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 72)
    with open("rounded.txt", "w", encoding="ascii") as file:
        for _ in range(count):
            left, top = source.randint(-12, 55), source.randint(-12, 42)
            box = (left, top, left + source.randint(0, 45), top + source.randint(0, 45))
            radius = source.choice([0, 1, 4.5, 8, 200, round(source.uniform(0, 25), 3)])
            width = source.choice([0, 1, 1, 2, 3, source.randint(4, 30)])
            corners = tuple(source.random() < 0.6 for _ in range(4))
            digits = "".join(str(int(corner)) for corner in corners)
            if source.random() < 0.5:
                corners, digits = None, "-"
            fill, outline = source.choice([(100, None), (None, 200), (100, 200), (90, 90)])
            image = Image.new("L", SIZE)
            draw = ImageDraw.Draw(image)
            try:
                draw.rounded_rectangle(box, radius, fill, outline, width, corners=corners)
            except ValueError:
                continue
            colors = ["-" if color is None else color for color in (fill, outline)]
            words = [*box, float(radius), width, digits, *colors, "=", zlib.crc32(image.tobytes())]
            print(*words, file=file)


main()

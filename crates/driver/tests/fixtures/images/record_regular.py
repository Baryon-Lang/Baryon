"""Writes `regular.txt`, the pixels Pillow 13.0.0 gives a polygon of equal sides.

Each line is a shape as `regular.byn` reads it: the centre and the radius of the circle around it,
the number of sides, the rotation, the width of the outline, the filling and the outline, each a
number or `-`, `=`, and the CRC-32 of a grey picture 61 pixels wide and 47 high with the shape on
black. The shapes come from a fixed seed and reach past every side of the picture. Run it from this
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
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 400
    source = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 77)
    with open("regular.txt", "w", encoding="ascii") as file:
        for _ in range(count):
            x, y = float(source.randint(-8, 68)), float(source.randint(-8, 54))
            if source.random() < 0.4:
                x, y = round(x + source.random(), 3), round(y + source.random(), 3)
            radius = source.choice([0.2, 1.0, 20.0, 90.0, round(source.uniform(1, 40), 3)])
            sides = source.choice([3, 4, 5, 6, 8, source.randint(3, 100)])
            rotation = source.choice([0.0, 30.0, 45.0, -90.0, round(source.uniform(-900, 900), 3)])
            width = source.choice([0, 1, 1, 2, 3, source.randint(4, 20)])
            fill, outline = source.choice([(100, None), (None, 200), (100, 200), (90, 90)])
            image = Image.new("L", SIZE)
            draw = ImageDraw.Draw(image)
            draw.regular_polygon((x, y, radius), sides, rotation, fill, outline, width)
            colors = ["-" if color is None else color for color in (fill, outline)]
            words = [x, y, radius, sides, rotation, width, *colors]
            print(*words, "=", zlib.crc32(image.tobytes()), file=file)


main()

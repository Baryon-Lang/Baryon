"""Writes `places.txt`, what Pillow 13.0.0's `Image.transform` makes of a picture by each method.

Each line is a call as `places.byn` reads it: the mode, the method, the filter, the fill colour or
`-`, the new width and height, the numbers, `=`, and the CRC-32 of the new samples. The picture is
the one `pattern` draws, 23 pixels wide and 17 high. The calls come from a fixed seed. Run it from
this directory with NumPy and Pillow installed. A number and a seed given to it make another list,
for a longer comparison by hand.
"""

import random
import sys
import zlib

import numpy as np
from PIL import Image

WIDTH, HEIGHT = 23, 17
CHANNELS = {"L": 1, "LA": 2, "RGB": 3, "RGBA": 4}
METHODS = ["AFFINE", "EXTENT", "PERSPECTIVE", "QUAD"]
FIXED = [
    ("RGB", "AFFINE", "NEAREST", "-", 23, 17, [1, 0, 0, 0, 1, 0]),
    ("RGB", "AFFINE", "NEAREST", "-", 40, 30, [0.5, 0, 0, 0, 0.5, 0]),
    ("RGBA", "AFFINE", "BICUBIC", "red", 30, 30, [1, 0.3, -5, -0.1, 1, 0]),
    ("L", "AFFINE", "NEAREST", "-", 20, 20, [1, 0.5, 40000, 0.25, 1, 3]),
    ("L", "AFFINE", "NEAREST", "-", 20, 20, [2000, 0.5, -20000.25, 0.25, 1, 3]),
    ("RGB", "EXTENT", "BILINEAR", "-", 60, 60, [2.5, 1.25, 20.5, 15]),
    ("RGB", "EXTENT", "NEAREST", "-", 23, 17, [23, 17, 0, 0]),
    ("L", "PERSPECTIVE", "NEAREST", "white", 31, 29, [1, 0, 0, 0, 1, 0, -0.1, 0]),
    ("L", "PERSPECTIVE", "BICUBIC", "white", 31, 29, [1, 0, 0, 0, 1, 0, 0, -0.08]),
    ("RGB", "QUAD", "BICUBIC", "-", 23, 17, [0, 0, 0, 17, 23, 17, 23, 0]),
    ("RGB", "AFFINE", "NEAREST", "blue", 0, 5, [1, 0, 0, 0, 1, 0]),
]


def pattern(mode: str) -> Image.Image:
    """The picture that is looked up."""
    row, column, channel = np.indices((HEIGHT, WIDTH, CHANNELS[mode]))
    samples = (37 * column + 91 * row + 53 * channel + column * row * (channel + 1)) % 256
    return Image.fromarray(np.squeeze(samples.astype(np.uint8)), mode)


def numbers(source: random.Random, method: str, width: int, height: int) -> list[float]:
    """Random numbers for a method, near those that keep the picture in sight."""
    digits = source.choice([0, 1, 2, 17])
    if method == "EXTENT":
        found = [source.uniform(-5, WIDTH + 5), source.uniform(-5, HEIGHT + 5)]
        found += [source.uniform(-5, WIDTH + 5), source.uniform(-5, HEIGHT + 5)]
    elif method == "QUAD":
        found = []
        for x, y in [(0, 0), (0, HEIGHT), (WIDTH, HEIGHT), (WIDTH, 0)]:
            found += [x + source.uniform(-6, 6), y + source.uniform(-6, 6)]
    else:
        across, down = WIDTH / width, HEIGHT / height
        found = [across + source.uniform(-0.5, 0.5), source.uniform(-0.5, 0.5)]
        found += [source.uniform(-6, 6), source.uniform(-0.5, 0.5)]
        found += [down + source.uniform(-0.5, 0.5), source.uniform(-6, 6)]
        if method == "AFFINE" and source.random() < 0.3:
            found[1] = found[3] = 0.0
        if method == "PERSPECTIVE":
            found += [source.uniform(-0.03, 0.03), source.uniform(-0.03, 0.03)]
    return [round(number, digits) for number in found]


def calls(count: int, seed: int) -> list[tuple]:
    """The fixed calls and `count` random ones."""
    source = random.Random(seed)
    found = list(FIXED)
    for _ in range(count):
        method = source.choice(METHODS)
        width, height = source.randint(1, 50), source.randint(1, 50)
        filter = source.choice(["NEAREST", "BILINEAR", "BICUBIC"])
        color = source.choice(["-", "white", "#4080c0"])
        data = numbers(source, method, width, height)
        found.append((source.choice(list(CHANNELS)), method, filter, color, width, height, data))
    return found


def turns() -> int:
    """The sum of the CRC-32s of the 16-bit grey picture turned by every 5 degrees, the number that
    `places.byn` prints for its own."""
    words = Image.fromarray(np.asarray(pattern("L")).astype(np.uint16) * 251)
    turned = [words.rotate(angle, expand=angle % 2 == 0) for angle in range(0, 360, 5)]
    return sum(zlib.crc32(np.asarray(picture).tobytes()) for picture in turned)


def main() -> None:
    """Writes the list, and prints the sum of `turns`."""
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 400
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else 48
    with open("places.txt", "w", encoding="ascii") as file:
        for mode, method, filter, color, width, height, data in calls(count, seed):
            made = pattern(mode).transform(
                (width, height),
                Image.Transform[method],
                data,
                Image.Resampling[filter],
                fillcolor=None if color == "-" else color,
            )
            words = " ".join(repr(float(number)) for number in data)
            check = zlib.crc32(made.tobytes())
            print(mode, method, filter, color, width, height, words, "=", check, file=file)
    print(turns())


main()

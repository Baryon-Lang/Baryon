"""Writes `pillow_methods.txt`: what `pillow_methods.byn` prints, made by Pillow 13.0.0 with the
same calls.

Pillow leaves the order of `getcolors` open, and `images` puts the most frequent colour first, so
they are sorted here. Run it from this directory with Pillow and NumPy installed.
"""

import zlib

import numpy as np
from PIL import Image, ImageDraw, ImageStat

lines = []


def drawn(channels, height, width, state):
    """Noise from 0 to 255, as `drawn` of `pillow_methods.byn` makes it."""
    values = np.empty(height * width * channels, dtype=np.int64)
    for i in range(len(values)):
        state = (state * 1103515245 + 12345) & 0x7FFFFFFF
        values[i] = (state >> 15) * 255 // 65535
    return Image.fromarray(values.reshape(height, width, channels).astype("u1").squeeze())


def show(name, image):
    """One line of the list."""
    check = zlib.crc32(image.tobytes())
    lines.append(f"{name} {image.mode} {image.width} {image.height} {check}")


def measured(name, stat):
    """What `ImageStat` finds, a line for each channel."""
    for i in range(len(stat.count)):
        whole = f"{stat.count[i]} {int(stat.sum[i])} {int(stat.sum2[i])} {stat.median[i]}"
        lines.append(f"{name} {whole} {stat.extrema[i]}")
        numbers = [stat.mean[i], stat.rms[i], stat.var[i], stat.stddev[i]]
        lines.append(" ".join(f"{number:.9g}" for number in numbers))


def shapes(image, mask, colors):
    """The shapes and pastes of `on_grey`, `in_color` and `with_alpha`, in their `colors`."""
    paper = image.copy()
    draw = ImageDraw.Draw(paper)
    draw.rectangle((2, 3, 12, 9), fill=colors[0])
    draw.rectangle((14, 3, 25, 12), fill=colors[1], outline=colors[2], width=2)
    draw.rectangle((1, 1, 29, 21), outline=colors[3])
    draw.ellipse((5, 5, 20, 18), fill=colors[4])
    draw.ellipse((8, 2, 28, 20), fill=colors[5], outline=colors[6], width=3)
    draw.ellipse((3, 3, 9, 19), outline=colors[7])
    draw.line([(0, 22), (30, 0), (30, 10)], fill=colors[8], width=2)
    show("shapes", paper)
    paper.paste(colors[9], (4, 4, 9, 30))
    paper.paste(colors[10], (0, 0, 31, 23), mask)
    show("paste", paper)


mask = drawn(1, 23, 31, 7)
pictures = [drawn(1, 23, 31, 1), drawn(3, 23, 31, 2), drawn(4, 23, 31, 3)]
for image in pictures:
    other = drawn(len(image.mode), 23, 31, 9)
    for factor in [1, 2, 3, 4, 5, 7, 40]:
        show(f"reduce {factor}", image.reduce(factor))
    for sides in [(4, 2), (1, 3), (5, 1), (50, 2)]:
        show(f"reduce {sides[0]} {sides[1]}", image.reduce(sides))
    show("composite", Image.composite(image, other, mask))
    pairs = image.getextrema()
    lines.append(f"extrema {[pairs] if image.mode == 'L' else list(pairs)}")
    colors = image.point(lambda v: v // 128 * 128).getcolors()
    colors = [(n, [c] if image.mode == "L" else list(c)) for n, c in colors]
    for count, samples in sorted(colors, key=lambda pair: (-pair[0], pair[1])):
        lines.append(f"{count} {samples}")
    lines.append(f"too many {image.getcolors(10) is None}")
    measured("stat", ImageStat.Stat(image))
    measured("masked", ImageStat.Stat(image, mask))
    for expand in [False, True]:
        for angle in [30, 90, 133]:
            turned = image.rotate(angle, expand=expand, fillcolor="#c86432")
            show(f"rotate {angle}", turned)
            smooth = image.rotate(angle, Image.BILINEAR, expand, fillcolor="orange")
            show(f"rotate mean {angle}", smooth)
            cubic = image.rotate(angle, Image.BICUBIC, expand, (3, 4), (5, -6), "white")
            show(f"rotate cubic {angle}", cubic)
sepia = (0.393, 0.769, 0.189, 0, 0.349, 0.686, 0.168, 0, 0.272, 0.534, 0.131, 0)
show("sepia", pictures[1].convert("RGB", sepia))
bent = (1.5, -0.7, 0.25, 10.5, -1, 2, 0.1, -30, 0.3, 0.3, 0.3, 0.5)
show("bent", pictures[1].convert("RGB", bent))
show("weights", pictures[1].convert("L", (0.5, 0.25, 0.1, 3)))
shapes(pictures[0], mask, [200, 0, 255, 77, 17, 1, 250, 128, 99, 33, 222])
three = [
    (200, 0, 9), (0, 1, 2), (255, 254, 3), (77, 78, 79), (17, 18, 19), (1, 2, 3), (250, 0, 250),
    (128, 0, 0), (99, 98, 97), (33, 34, 35), (222, 0, 111),
]
shapes(pictures[1], mask, three)
shapes(pictures[2], mask, three)
four = [
    (200, 0, 9, 128), (0, 1, 2, 3), (255, 254, 3, 4), (77, 78, 79, 80), (17, 18, 19, 20),
    (1, 2, 3, 4), (250, 0, 250, 0), (128, 0, 0, 255), (99, 98, 97, 96), (33, 34, 35, 36),
    (222, 0, 111, 40),
]
shapes(pictures[2], mask, four)
above, below = drawn(4, 90, 80, 5), drawn(4, 90, 80, 6)
show("over", Image.alpha_composite(below, above))
show("over grey", Image.alpha_composite(below.convert("LA"), above.convert("LA")))

with open("pillow_methods.txt", "w") as out:
    out.write("\n".join(lines) + "\n")

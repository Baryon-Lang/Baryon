"""Writes `pillow.txt`: what `pillow.byn` prints, made by Pillow 13.0.0 with the same calls.

Each line is a case, the mode and size of its picture, and the CRC-32 of the samples. Pillow refuses
some changes for pictures with alpha; those are done here on the colours, and the alpha is put back.
Run it from this directory with Pillow and NumPy installed.
"""

import zlib

import numpy as np
from PIL import Image, ImageChops, ImageEnhance, ImageFilter, ImageOps

FIXED = [
    "BLUR", "CONTOUR", "DETAIL", "EDGE_ENHANCE", "EDGE_ENHANCE_MORE", "EMBOSS", "FIND_EDGES",
    "SHARPEN", "SMOOTH", "SMOOTH_MORE",
]
lines = []


def drawn(channels, height, width, state, low=0, high=255):
    """Noise from `low` to `high`, as `drawn` of `pillow.byn` makes it."""
    values = np.empty(height * width * channels, dtype=np.int64)
    for i in range(len(values)):
        state = (state * 1103515245 + 12345) & 0x7FFFFFFF
        values[i] = low + (state >> 15) * (high - low) // 65535
    return Image.fromarray(values.reshape(height, width, channels).astype("u1").squeeze())


def show(name, image):
    """One line of the list."""
    check = zlib.crc32(image.tobytes())
    lines.append(f"{name} {image.mode} {image.width} {image.height} {check}")


def on_colors(change, image):
    """`change` on the colours of `image`, whose alpha stays."""
    if "A" not in image.mode:
        return change(image)
    out = change(image.convert(image.mode[:-1]))
    out.putalpha(image.getchannel("A"))
    return out


for image in [drawn(1, 23, 31, 1, 40, 190), drawn(3, 23, 31, 2, 30, 200), drawn(4, 23, 31, 3)]:
    mode = image.mode
    other = drawn(len(mode), 23, 31, 9)
    small = drawn(len(mode), 9, 12, 5)
    mask = drawn(1, 23, 31, 7).point(lambda v: 0 if v < 100 else v)
    show("source", image)
    for band in image.split():
        show("band", band)
    show("merge", Image.merge(mode, image.split()[::-1]))
    show("point", image.point(lambda v: v * 1.2))
    show("point int", image.point(lambda v: v * 2 - 100))
    for alpha in [0.0, 0.3, 1.0, 1.7, -0.5]:
        show(f"blend {alpha}", Image.blend(image, other, alpha))
    print_counts = image.histogram()
    lines.append(f"counts {len(print_counts)} {sum(i * n for i, n in enumerate(print_counts))}")
    masked = image.histogram(mask)
    lines.append(f"masked {sum(masked)} {sum(i * n for i, n in enumerate(masked))}")
    pasted = image.copy()
    pasted.paste(small, (3, 4, 15, 13))
    pasted.paste("#336699", (10, 10, 20, 30))
    pasted.paste("orange", (0, 0, 31, 23), mask)
    show("paste", pasted)
    show("box", image.resize((17, 40), Image.Resampling.LANCZOS, (2.5, 1.25, 28.75, 20.5)))
    show("box near", image.resize((17, 40), Image.Resampling.NEAREST, (2.5, 1.25, 28.75, 20.5)))
    show("box one", image.resize((40, 9), Image.Resampling.BILINEAR, (0, 5, 31, 14)))
    for name in FIXED:
        show(name, image.filter(getattr(ImageFilter, name)))
    weights = [1, 2, 0, 0, -3, 1, 1, 0, 2]
    show("kernel", image.filter(ImageFilter.Kernel((3, 3), weights)))
    show("kernel offset", image.filter(ImageFilter.Kernel((3, 3), weights, 2.5, 20)))
    wide = [(i * 7) % 5 - 1 for i in range(25)]
    show("kernel wide", image.filter(ImageFilter.Kernel((5, 5), wide, 30)))
    for radius in [0, 0.4, 1, 2.5, 7, 40]:
        show(f"box blur {radius}", image.filter(ImageFilter.BoxBlur(radius)))
        show(f"gaussian {radius}", image.filter(ImageFilter.GaussianBlur(radius)))
        show(f"unsharp {radius}", image.filter(ImageFilter.UnsharpMask(radius, 150, 3)))
    show("gaussian two", image.filter(ImageFilter.GaussianBlur((3, 0.7))))
    show("box two", image.filter(ImageFilter.BoxBlur((0, 2))))
    for size in [1, 3, 5, 9, 41]:
        show(f"median {size}", image.filter(ImageFilter.MedianFilter(size)))
        show(f"min {size}", image.filter(ImageFilter.MinFilter(size)))
        show(f"max {size}", image.filter(ImageFilter.MaxFilter(size)))
        show(f"rank {size}", image.filter(ImageFilter.RankFilter(size, size * size // 3)))
        coarse = image.point(lambda v: v // 40 * 40)
        show(f"mode {size}", coarse.filter(ImageFilter.ModeFilter(size)))
    for factor in [0.0, 0.5, 1.0, 1.8]:
        show(f"color {factor}", ImageEnhance.Color(image).enhance(factor))
        show(f"contrast {factor}", ImageEnhance.Contrast(image).enhance(factor))
        show(f"brightness {factor}", ImageEnhance.Brightness(image).enhance(factor))
        show(f"sharpness {factor}", ImageEnhance.Sharpness(image).enhance(factor))
    show("add", ImageChops.add(image, other))
    show("add scale", ImageChops.add(image, other, 1.7, -20))
    show("subtract", ImageChops.subtract(image, other))
    show("subtract scale", ImageChops.subtract(image, other, 0.5, 100))
    show("multiply", ImageChops.multiply(image, other))
    show("screen", ImageChops.screen(image, other))
    show("difference", ImageChops.difference(image, small))
    show("lighter", ImageChops.lighter(image, other))
    show("darker", ImageChops.darker(image, other))
    show("negative", ImageChops.invert(image))
    show("offset", ImageChops.offset(image, 5, -7))
    show("offset one", ImageChops.offset(image, 5))
    for size in [(20, 20), (60, 20), (9, 70), (31, 23), (62, 46)]:
        show(f"contain {size[0]}", ImageOps.contain(image, size))
        show(f"cover {size[0]}", ImageOps.cover(image, size))
        show(f"fit {size[0]}", ImageOps.fit(image, size))
        show(f"fit bleed {size[0]}", ImageOps.fit(image, size, bleed=0.1, centering=(0.2, 1.0)))
        show(f"pad {size[0]}", ImageOps.pad(image, size, color="teal", centering=(0.3, 0.9)))
    show("scale", ImageOps.scale(image, 1.55))
    show("expand", ImageOps.expand(image, 5, "red"))
    show("expand four", ImageOps.expand(image, (1, 2, 3, 4)))
    show("crop", ImageOps.crop(image, 3))
    show("crop two", ImageOps.crop(image, (4, 1)))
    show("flip", ImageOps.flip(image))
    show("mirror", ImageOps.mirror(image))
    show("grayscale", ImageOps.grayscale(image))
    show("invert", on_colors(ImageOps.invert, image))
    show("posterize", on_colors(lambda im: ImageOps.posterize(im, 3), image))
    show("solarize", on_colors(lambda im: ImageOps.solarize(im, 90), image))
    show("autocontrast", on_colors(ImageOps.autocontrast, image))
    show("autocontrast 5", on_colors(lambda im: ImageOps.autocontrast(im, 5), image))
    cut = on_colors(lambda im: ImageOps.autocontrast(im, (2, 20), 60, mask), image)
    show("autocontrast cut", cut)
    tone = on_colors(lambda im: ImageOps.autocontrast(im, 1, preserve_tone=True), image)
    show("autocontrast tone", tone)
    show("equalize", on_colors(ImageOps.equalize, image))
    show("equalize mask", on_colors(lambda im: ImageOps.equalize(im, mask), image))
    grey = image.convert("L")
    show("colorize", ImageOps.colorize(grey, "navy", "#ffeecc"))
    three = ImageOps.colorize(grey, "black", "white", "red", 20, 220, 100)
    show("colorize three", three)

with open("pillow.txt", "w") as out:
    out.write("\n".join(lines) + "\n")

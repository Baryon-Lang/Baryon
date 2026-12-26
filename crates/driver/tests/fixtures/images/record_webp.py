"""Writes `webp.npy`, the bytes of WebP files one after another, and `webp_colors.npy`, the samples
that Pillow, with Google's libwebp, reads from them, for `webp.byn`; and `notes.webp`, with a colour
profile and a camera's notes that say to turn it. Run it here: `python3 record_webp.py`, with NumPy
and Pillow 13.

Pillow writes the first ones. It leaves out much that the format allows, so the others are made by
`odd_picture` below: sound lossy pictures (RFC 6386) of random modes and coefficients, with the
simple filter, several parts, and four kinds of squares.
"""

import io
import random
import re
import struct
from pathlib import Path

import numpy as np
from PIL import Image, ImageCms, ImageSequence

TABLES = Path(__file__).parents[3] / "library" / "vp8_tables.byn"


def table(name):
    """The numbers in the body of the function `name` of the library's file of tables."""
    text = TABLES.read_text()
    body = text[text.index(f"def {name}(") :]
    body = body[body.index("[\n") : body.index("]\n")]
    return [int(number) for number in re.findall(r"\d+", body)]


MODES, ODDS = table("mode_odds"), table("number_odds")
STAY = [255] * 1056
for place, value in zip(*[iter(table("change_odds"))] * 2):
    STAY[place] = value

BANDS = [0, 1, 2, 3, 6, 4, 5, 6, 6, 6, 6, 6, 6, 6, 6, 7]
RANGES = [
    (5, [159]), (7, [165, 145]), (11, [173, 148, 140]), (19, [176, 155, 140, 135]),
    (35, [180, 157, 141, 134, 130]),
    (67, [254, 254, 243, 230, 196, 177, 153, 140, 133, 130, 129]),
]


class Flags:
    """The coder of RFC 6386, section 7, with a number as long as it needs to be."""

    def __init__(self):
        self.low, self.range, self.bits = 0, 255, 0

    def flag(self, odds, bit):
        """Writes `bit`, where a 0 has the probability `odds`, in parts of 256, and gives it."""
        split = 1 + ((self.range - 1) * odds >> 8)
        if bit:
            self.low += split
            self.range -= split
        else:
            self.range = split
        while self.range < 128:
            self.range *= 2
            self.low *= 2
            self.bits += 1
        return bit

    def number(self, value, size):
        """Writes a number of `size` bits."""
        for k in reversed(range(size)):
            self.flag(128, value >> k & 1)

    def signed(self, value, size):
        """Writes one with a sign, or that there is none."""
        self.flag(128, value != 0)
        if value:
            self.number(abs(value), size)
            self.flag(128, value < 0)

    def data(self):
        """The bytes."""
        size = self.bits + 8
        more = -size % 8 + 16
        return (self.low << more).to_bytes((size + more) // 8, "big")


def put_level(flags, odds, level):
    """Writes a coefficient of 2 or more without its sign (13.2)."""
    if not flags.flag(odds[3], level > 4):
        if flags.flag(odds[4], level > 2):
            flags.flag(odds[5], level == 4)
        return
    kind = max(k for k in range(6) if RANGES[k][0] <= level)
    if not flags.flag(odds[6], kind > 1):
        flags.flag(odds[7], kind)
    elif not flags.flag(odds[8], kind > 3):
        flags.flag(odds[9], kind == 3)
    else:
        flags.flag(odds[10], kind == 5)
    first, bits = RANGES[kind]
    for k, each in enumerate(bits):
        flags.flag(each, level - first >> len(bits) - 1 - k & 1)


def put_block(rng, flags, odds, kind, near, first, density):
    """Writes random coefficients of a block, and says whether there are any (13.3)."""
    place, context, may_end = first, near, True
    end = first if rng.random() > density else rng.randrange(first, 17)
    while place < 16:
        here = odds[264 * kind + 33 * BANDS[place] + 11 * context :][:11]
        if may_end and not flags.flag(here[0], place < end):
            break
        level = 0 if rng.random() < 0.5 else min(2047, int(rng.expovariate(0.3)) + 1)
        place += 1
        may_end = level > 0
        context = min(level, 2)
        if not flags.flag(here[1], level > 0):
            continue
        if flags.flag(here[2], level > 1):
            put_level(flags, here, level)
        flags.flag(128, rng.randrange(2))
    return place > first


def put_small_mode(flags, odds, mode):
    """Writes how a block of 4 by 4 is predicted (11.2)."""
    for k in range(3):
        if not flags.flag(odds[k], mode != k):
            return
    if not flags.flag(odds[3], mode in (4, 7, 8, 9)):
        if flags.flag(odds[4], mode != 3):
            flags.flag(odds[5], mode == 6)
    elif flags.flag(odds[6], mode != 4) and flags.flag(odds[7], mode != 7):
        flags.flag(odds[8], mode == 9)


def put_head(rng, flags, seed, parts):
    """Writes what comes before the squares (19.2), and gives the probabilities of the kinds of
    squares, empty without any, and of the coefficients."""
    kinds, tree = seed // 2 % 3, []  # none, added to the picture's numbers, or in their place
    flags.number(0, 2)
    flags.flag(128, kinds > 0)
    if kinds:
        flags.number(3, 2)
        flags.flag(128, kinds == 2)
        for _ in range(4):
            flags.signed(rng.randrange(0, 128) if kinds == 2 else rng.randrange(-40, 40), 7)
        for _ in range(4):
            flags.signed(rng.randrange(0, 64) if kinds == 2 else rng.randrange(-30, 30), 6)
        tree = [rng.randrange(1, 256) for _ in range(3)]
        for each in tree:
            flags.flag(128, 1)
            flags.number(each, 8)
    flags.flag(128, seed % 2)  # the simple filter
    flags.number(rng.randrange(64), 6)
    flags.number(rng.randrange(8), 3)
    if flags.flag(128, seed // 6 % 2):
        flags.flag(128, 1)
        for _ in range(8):
            flags.signed(rng.randrange(-20, 21), 6)
    flags.number(parts, 2)
    flags.number(rng.randrange(1, 100), 7)
    for _ in range(5):
        flags.signed(rng.randrange(-15, 16), 4)
    flags.flag(128, 1)
    odds = list(ODDS)
    for k in range(1056):
        if flags.flag(STAY[k], rng.random() < 0.1):
            odds[k] = rng.randrange(1, 256)
            flags.number(odds[k], 8)
    flags.flag(128, 1)
    flags.number(128, 8)
    return tree, odds


def odd_picture(seed):
    """The bytes of a file with a random lossy picture."""
    rng = random.Random(seed)
    width, height = rng.randrange(1, 50), rng.randrange(1, 50)
    count, density = rng.randrange(4), rng.random()
    head, parts = Flags(), [Flags() for _ in range(1 << count)]
    tree, odds = put_head(rng, head, seed, count)
    across, down = (width + 15) // 16, (height + 15) // 16
    above, near = [0] * 4 * across, [[0] * 9 for _ in range(across)]
    for row in range(down):
        beside, was, part = [0] * 4, [0] * 9, parts[row % len(parts)]
        for column in range(across):
            if tree:
                kind = rng.randrange(4)
                head.flag(tree[0], kind >> 1)
                head.flag(tree[1 + (kind >> 1)], kind & 1)
            skips = head.flag(128, rng.random() < 0.3)
            mode = rng.choice([0, 1, 2, 3, 10, 10, 10])
            if head.flag(145, mode != 10):
                if head.flag(156, mode in (1, 3)):
                    head.flag(128, mode == 1)
                else:
                    head.flag(163, mode == 2)
            for k in range(16):
                up, left, small = 4 * column + k % 4, k // 4, mode
                if mode == 10:
                    small = rng.randrange(10)
                    put_small_mode(head, MODES[90 * above[up] + 9 * beside[left] :][:9], small)
                above[up] = beside[left] = small
            colors = rng.randrange(4)
            if head.flag(142, colors != 0) and head.flag(114, colors != 2):
                head.flag(183, colors == 1)
            held = near[column]
            if skips:
                for k in range(8 if mode == 10 else 9):
                    held[k] = was[k] = 0
                continue
            if mode != 10:
                held[8] = was[8] = put_block(rng, part, odds, 1, held[8] + was[8], 0, density)
            for k in range(24):
                up, left, kind = k % 4, k // 4, 3 if mode == 10 else 0
                if k >= 16:
                    first = 4 + (k - 16) // 4 * 2
                    up, left, kind = first + k % 2, first + k % 4 // 2, 2
                start = int(kind == 0)
                found = put_block(rng, part, odds, kind, held[up] + was[left], start, density)
                held[up] = was[left] = found
    first, rest = head.data(), [part.data() for part in parts]
    body = struct.pack("<I", len(first) << 5 | 1 << 4)[:3] + b"\x9d\x01\x2a"
    body += struct.pack("<HH", width, height) + first
    body += b"".join(struct.pack("<I", len(part))[:3] for part in rest[:-1]) + b"".join(rest)
    body += bytes(len(body) % 2)
    return b"RIFF" + struct.pack("<I", len(body) + 12) + b"WEBPVP8 " + struct.pack(
        "<I", len(body)
    ) + body


def saved(picture, **options):
    """The bytes of the file that Pillow writes."""
    file = io.BytesIO()
    picture.save(file, "WEBP", **options)
    return file.getvalue()


def files():
    """The bytes of every file."""
    rng = np.random.default_rng(1)
    row, column = np.mgrid[0:45, 0:67]
    waves = np.dstack([
        128 + 90 * np.sin(column / 9) + 30 * np.cos(row / 3), 3 * column + row,
        120 + 60 * np.sin((column + row) / 5) + rng.integers(0, 30, row.shape),
    ])
    photo = Image.fromarray(np.clip(waves, 0, 255).astype(np.uint8))
    clear = photo.copy()
    clear.putalpha(Image.fromarray(np.clip(300 - 9 * np.hypot(column - 30, row - 20), 0, 255)
                                   .astype(np.uint8)))
    made = [saved(Image.new("RGB", (1, 1), "#010203"), lossless=True)]
    for count in (2, 4, 13, 200):
        palette = rng.integers(0, 256, (count, 3), np.uint8)
        tiles = palette[(column // 5 * (row // 3)) % count]
        made.append(saved(Image.fromarray(tiles), lossless=True))
    for method, quality in ((0, 0), (4, 75), (6, 100)):
        for picture in (photo, clear):
            made.append(saved(picture, lossless=True, method=method, quality=quality, exact=True))
    for method, quality in ((0, 95), (4, 5), (4, 75), (6, 100)):
        made.append(saved(photo, method=method, quality=quality))
        made.append(saved(clear, method=method, quality=quality, alpha_quality=quality))
    frames = []
    for k in range(4):
        frame = Image.new("RGBA", (40, 30), "#20408080" if k == 2 else "#00000000")
        frame.paste(clear.crop((9 * k, 5, 9 * k + 20, 25)), (6 * k, 2 * k))
        frames.append(frame)
    for lossless in (True, False):
        options = {"save_all": True, "append_images": frames[1:], "lossless": lossless}
        made.append(saved(frames[0], **options))
    return made + [odd_picture(seed) for seed in range(24)]


held, colors = files(), []
for file in held:
    for frame in ImageSequence.Iterator(Image.open(io.BytesIO(file))):
        samples = np.array(frame)
        if samples.shape[2] == 4:
            samples[samples[:, :, 3] == 0] = 0  # what is clear has no colour to compare
        colors.append(samples.ravel())
np.save("webp.npy", np.frombuffer(b"".join(held), np.uint8))
np.save("webp_colors.npy", np.concatenate(colors))

camera = Image.Exif()
camera[0x010F], camera[0x0112] = "Baryon Optics", 6
screen = bytearray(ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes())
screen[24:36] = bytes(12)  # the time it was made, which would differ at each run
picture = Image.new("RGB", (24, 16), "#ff8000")
picture.paste("#0000ff", (0, 0, 8, 8))
picture.save("notes.webp", lossless=True, exif=camera.tobytes(), icc_profile=bytes(screen))

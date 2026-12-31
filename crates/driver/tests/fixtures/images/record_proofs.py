"""Writes the reference files of `proofs.byn`: five colour profiles of printers made here, one for
each kind of table, a small picture, and how it looks printed by Little CMS, which Pillow brings
along. Run it here: `python3 record_proofs.py`, with NumPy and Pillow 13.

The printer is made up: each ink takes light away as a filter does, on paper that is a little
yellow, and black ink takes the place of the grey that the other three share.
"""

import io
import struct

import numpy as np
from PIL import Image, ImageCms
from record_profiles import fixed, formula, name, places, table

WHITE = np.array([0.9642, 1.0, 0.8249])
PAPER = np.array([0.84, 0.88, 0.66])
# What is left of X, Y and Z under each ink in full: cyan, magenta, yellow, black.
INKS = np.array([[0.17, 0.27, 0.86], [0.38, 0.20, 0.26], [0.83, 0.88, 0.10], [0.03, 0.03, 0.03]])
FLAGS = ImageCms.Flags


def lab(xyz):
    """Lab of `xyz`, which goes from 0 to the white of profiles."""
    t = xyz / WHITE
    f = np.where(t > 216 / 24389, np.cbrt(t), (24389 / 27 * t + 16) / 116)
    x, y, z = f[..., 0], f[..., 1], f[..., 2]
    return np.stack([116 * y - 16, 500 * (x - y), 200 * (y - z)], -1)


def light(colors):
    """The XYZ of `colors` in Lab."""
    y = (colors[..., 0] + 16) / 116
    f = np.stack([y + colors[..., 1] / 500, y, y - colors[..., 2] / 200], -1)
    return np.where(f > 6 / 29, f**3, (116 * f - 16) * 27 / 24389) * WHITE


def printed(inks):
    """The XYZ beside white paper of `inks`, whose last axis has three or four, 0 to 1."""
    left = np.ones(inks.shape[:-1] + (3,))
    for k in range(inks.shape[-1]):
        left = left * (1 + inks[..., k : k + 1] * (INKS[k] - 1))
    return left * WHITE


def inks_for(xyz, count, strength):
    """The ink that comes nearest to `xyz`, `strength` of it: found by Newton's method, with no more
    than all and no less than none of each. Black ink stands for part of the darkest greys."""
    share = np.clip(xyz / WHITE, 1e-4, 1)
    black = np.clip(1.0 - 1.2 * np.cbrt(share).min(-1, keepdims=True), 0, 1)[..., : count - 3]
    ink = np.full(xyz.shape, 0.5)
    for _ in range(40):
        made = np.cbrt(printed(np.concatenate([ink, black], -1)) / WHITE)
        slopes = []
        for k in range(3):
            more = ink.copy()
            more[..., k] += 0.001
            moved = np.cbrt(printed(np.concatenate([more, black], -1)) / WHITE)
            slopes.append((moved - made) / 0.001)
        step = np.linalg.solve(
            np.stack(slopes, -1) - 1e-6 * np.eye(3), (np.cbrt(share) - made)[..., None]
        )
        ink = np.clip(ink + np.clip(step[..., 0], -0.3, 0.3), 0, 1)
    return np.clip(np.concatenate([ink, black], -1) * strength, 0, 1)


def grid(count, side):
    """The places of a grid of `side` colours along each of `count` axes, 0 to 1."""
    axis = np.linspace(0, 1, side)
    return np.stack(np.meshgrid(*[axis] * count, indexing="ij"), -1)


def numbers(values, width):
    """`values`, 0 to 1, as whole numbers of `width` bytes."""
    most = 255 if width == 1 else 65535
    return np.round(np.clip(values, 0, 1) * most).astype(">u2" if width == 2 else "u1").tobytes()


def as_lab(places_, is_old):
    """The colours in Lab at the places 0 to 1 of a table; `is_old` as `mft2` counts them."""
    scaled = places_ * (65535 / 65280 if is_old else 1)
    return np.stack(
        [scaled[..., 0] * 100, scaled[..., 1] * 255 - 128, scaled[..., 2] * 255 - 128], -1
    )


def from_lab(colors, is_old):
    """The places 0 to 1 in a table for `colors` in Lab."""
    most = 65280 / 65535 if is_old else 1
    return (colors + np.array([0, 128, 128])) / np.array([100, 255, 255]) * most


def old_table(width, cells, inputs, outputs, side, bend, matrix=np.eye(3)):
    """A table of version 2, `mft1` or `mft2` by the `width` of its numbers. The curves before the
    grid are a power, `bend`, and those after it are straight."""
    kind = b"mft1" if width == 1 else b"mft2"
    head = kind + bytes(4) + bytes([inputs, outputs, side, 0]) + fixed(matrix.ravel())
    count = 256 if width == 1 else 33
    if width == 2:
        head += struct.pack(">HH", count, 2)
    steps = np.linspace(0, 1, count)
    curves = np.tile(steps**bend, inputs)
    ends = np.tile(np.linspace(0, 1, 256 if width == 1 else 2), outputs)
    return head + b"".join(numbers(part, width) for part in [curves, cells, ends])


def new_table(is_from_ink, cells, inputs, outputs, side):
    """A table of version 4, `mAB ` from ink or `mBA ` to it, with all of its parts."""
    straight, bent = formula(0, [1.0]), formula(3, [2.0, 0.9, 0.1, 0.2, 0.05])
    level = table([0, 21000, 44000, 65535])
    near = straight * 3  # beside the colours
    inner = level * 3
    outer = bent * (inputs if is_from_ink else outputs)
    matrix = fixed([0.99, 0.01, 0, 0, 1, 0, 0, 0.01, 0.99, 0, 0, 0])
    corner = bytes([side] * inputs + [0] * (16 - inputs)) + bytes([2, 0, 0, 0])
    parts = [near, matrix, inner, corner + numbers(cells, 2), outer]
    held, at = b"", []
    for part in parts:
        at.append(32 + len(held))
        held += part + bytes(-len(part) % 4)
    kind = b"mAB " if is_from_ink else b"mBA "
    return kind + bytes(4) + bytes([inputs, outputs, 0, 0]) + struct.pack(">5I", *at) + held


def profile(kind):
    """One of the five: `mft2` and `mft1` for four inks, both with Lab; the tables of version 4;
    `mft2` with XYZ and a matrix for a printer that takes red, green and blue; and one that has a
    single pair of tables for all intents."""
    count, is_light = 3 if kind == 3 else 4, kind == 3
    width, side = 1 if kind == 1 else 2, 5
    is_old = kind in (0, 4)
    tags = [(b"desc", name(f"Printer {kind}", kind == 2)), (b"wtpt", places(PAPER))]
    # The curves before the grid are taken back out of the places that it stands for.
    given = grid(count, side) ** (1 / 1.2)
    out = printed(1 - given if is_light else given)
    cells = out / (1 + 32767 / 32768) if is_light else from_lab(lab(out), is_old)
    into = []
    for strength in [0.9, 1.0, 1.05]:
        at = grid(3, 9)
        colors = at * (1 + 32767 / 32768) if is_light else light(as_lab(at, is_old))
        ink = inks_for(colors, count, strength)
        into.append(1 - ink if is_light else ink)
    if kind == 2:
        tags += [(key, new_table(True, cells, 4, 3, side)) for key in [b"A2B0", b"A2B1"]]
        for k in range(3):
            tags.append((b"B2A%d" % k, new_table(False, into[k], 3, 4, 9)))
    else:
        back = old_table(width, cells, count, 3, side, 1.2)
        tags += [(key, back) for key in [b"A2B0", b"A2B1"][: 1 if kind == 4 else 2]]
        squeeze = np.diag([0.98, 1.0, 0.97]) if is_light else np.eye(3)
        for k in range(1 if kind == 4 else 3):
            tags.append((b"B2A%d" % k, old_table(width, into[k], 3, count, 9, 1.0, squeeze)))
    start = 132 + 12 * len(tags)
    listed, held, places_ = struct.pack(">I", len(tags)), b"", {}
    for key, data in tags:
        data += bytes(-len(data) % 4)
        if data not in places_:  # the same table for two tags is there once
            places_[data] = start + len(held)
            held += data
        listed += key + struct.pack(">II", places_[data], len(data))
    head = struct.pack(">III", start + len(held), 0, 0x04400000 if kind == 2 else 0x02400000)
    head += b"prtr" + (b"RGB XYZ " if is_light else b"CMYKLab ")
    head += struct.pack(">6H", 2026, 1, 1, 0, 0, 0) + b"acsp" + bytes(28)
    return head + fixed(WHITE) + bytes(48) + listed + held


def look(data, kind, picture, intent, keeps_black, shows_paper):
    """`picture` as Little CMS prints it by the profile `data` and shows it on a screen."""
    screen = ImageCms.createProfile("sRGB")
    printer = ImageCms.getOpenProfile(io.BytesIO(data))
    mode, exact = "RGB" if kind == 3 else "CMYK", FLAGS.NOOPTIMIZE
    black = FLAGS.BLACKPOINTCOMPENSATION
    there = ImageCms.buildTransform(
        screen, printer, "RGB", mode, intent, exact | (black if keeps_black else 0)
    )
    back = ImageCms.buildTransform(
        printer, screen, mode, "RGB", 3 if shows_paper else 1, exact | (0 if shows_paper else black)
    )
    return np.asarray(ImageCms.applyTransform(ImageCms.applyTransform(picture, there), back))


def is_compared(kind, intent, shows_paper):
    """Whether Little CMS and ISO 18619 mean the same black. For a version 4 profile the library
    takes one fixed black for the perceptual and the saturation intent, and for a printer that takes
    red, green and blue, or has one pair of tables, it finds the black in another way."""
    return kind < 2 or (shows_paper and (kind != 2 or intent in (1, 3)))


def main():
    """Writes the files. What is not compared stays 0."""
    held = [profile(kind) for kind in range(5)]
    longest = max(len(data) for data in held)
    np.save(
        "proofs.npy", np.stack([np.frombuffer(d.ljust(longest, b"\0"), np.uint8) for d in held])
    )
    with open("printer.icc", "wb") as file:
        file.write(held[0])
    rng = np.random.default_rng(4)
    samples = rng.integers(0, 256, (12, 24, 3)).astype(np.uint8)
    samples[0] = np.linspace(0, 255, 24).round()[:, None]
    np.save("proofs_in.npy", samples)
    picture = Image.fromarray(samples)
    made = []
    for kind, data in enumerate(held):
        for intent, keeps_black, shows_paper in [
            (1, True, False), (1, False, True), (3, False, True), (0, True, False),
            (2, True, True),
        ]:
            printed_ = np.zeros_like(samples)
            if is_compared(kind, intent, shows_paper):
                printed_ = look(data, kind, picture, intent, keeps_black, shows_paper)
            made.append(printed_)
    np.save("proofs_to.npy", np.stack(made).reshape(5, 5, 12, 24, 3))


if __name__ == "__main__":
    main()

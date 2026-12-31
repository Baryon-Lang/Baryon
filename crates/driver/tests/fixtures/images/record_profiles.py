"""Writes the reference files of `profiles.byn`: 36 colour profiles made here, of four sets of
primaries with nine kinds of curve, a small picture, and the picture turned into sRGB and out of it
by Little CMS, which Pillow brings along. Run it here: `python3 record_profiles.py`, with NumPy and
Pillow 13.
"""

import io
import struct

import numpy as np
from PIL import Image, ImageCms

# As the profiles of Display P3, Adobe RGB (1998), ProPhoto RGB and sRGB have them, under D50.
PRIMARIES = [
    [(0.5151, 0.2412, -0.0011), (0.2920, 0.6922, 0.0419), (0.1571, 0.0666, 0.7841)],
    [(0.6097, 0.3111, 0.0195), (0.2053, 0.6257, 0.0609), (0.1492, 0.0632, 0.7446)],
    [(0.7977, 0.2880, 0.0), (0.1352, 0.7119, 0.0), (0.0313, 0.0001, 0.8249)],
    [(0.4361, 0.2225, 0.0139), (0.3851, 0.7169, 0.0971), (0.1431, 0.0606, 0.7141)],
]
SRGB = [2.4, 1 / 1.055, 0.055 / 1.055, 1 / 12.92, 0.04045]


def fixed(numbers):
    """`numbers` with 16 bits after the point."""
    return b"".join(struct.pack(">i", round(x * 65536)) for x in numbers)


def places(numbers):
    """What a tag of the type `XYZ` holds."""
    return b"XYZ \0\0\0\0" + fixed(numbers)


def table(numbers):
    """What a tag of the type `curv` holds."""
    return b"curv\0\0\0\0" + struct.pack(f">I{len(numbers)}H", len(numbers), *numbers)


def formula(kind, numbers):
    """What a tag of the type `para` holds."""
    return b"para\0\0\0\0" + struct.pack(">HH", kind, 0) + fixed(numbers)


def name(text, is_new):
    """What the tag `desc` holds in version 4, when it `is_new`, or 2."""
    if is_new:
        head = struct.pack(">II2s2sII", 1, 12, b"en", b"US", 2 * len(text), 28)
        return b"mluc\0\0\0\0" + head + text.encode("utf-16-be")
    return b"desc\0\0\0\0" + struct.pack(">I", len(text) + 1) + text.encode() + bytes(79)


def profile(tags, version):
    """The bytes of a profile with `tags`."""
    start = 132 + 12 * len(tags)
    listed, held = struct.pack(">I", len(tags)), b""
    for key, data in tags:
        data += bytes(-len(data) % 4)
        listed += key + struct.pack(">II", start + len(held), len(data))
        held += data
    head = struct.pack(">III", start + len(held), 0, version) + b"mntrRGB XYZ "
    head += struct.pack(">6H", 2026, 1, 1, 0, 0, 0) + b"acsp" + bytes(28)
    return head + fixed([0.9642, 1.0, 0.8249]) + bytes(48) + listed + held


steps = np.linspace(0, 1, 256)
light = np.where(steps <= 0.04045, steps / 12.92, ((steps + 0.055) / 1.055) ** 2.4)


def main():
    """Writes the files."""
    curves = [
        table([]),
        table([round(1.8 * 256)]),
        table(np.round(65535 * light).astype(int)),
        table(np.round(65535 * np.linspace(0, 1, 17) ** 2.1).astype(int)),
        formula(0, [2.2]),
        formula(1, SRGB[:3]),
        formula(2, [2.0, 0.93, 0.05, 0.02]),
        formula(3, SRGB),
        formula(4, [*SRGB, 0.0, 0.0]),
    ]
    picture = np.random.default_rng(4890).integers(0, 256, (8, 32, 3)).astype(np.uint8)
    picture[:4] = np.arange(0, 256, 2).reshape(4, 32, 1)
    screen = ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB"))
    source = Image.fromarray(picture)
    held, to_screen, from_screen = [], [], []
    for primaries in PRIMARIES:
        for curve in curves:
            is_new = len(held) % 2 == 1
            tags = [(b"desc", name(f"Profile {len(held)}", is_new))]
            tags.append((b"wtpt", places([0.9642, 1.0, 0.8249])))
            for letter, primary in zip([b"r", b"g", b"b"], primaries):
                tags += [(letter + b"XYZ", places(primary)), (letter + b"TRC", curve)]
            data = profile(tags, 0x04400000 if is_new else 0x02400000)
            made = ImageCms.ImageCmsProfile(io.BytesIO(data))
            # Relative colorimetric, each pixel by itself and with full precision.
            settings = {"renderingIntent": 1, "flags": 0x0140}
            turned = ImageCms.profileToProfile(source, made, screen, **settings)
            to_screen.append(np.asarray(turned))
            turned = ImageCms.profileToProfile(source, screen, made, **settings)
            from_screen.append(np.asarray(turned))
            held.append(np.frombuffer(data, np.uint8))
    longest = max(len(data) for data in held)
    np.save("profiles.npy", np.stack([np.pad(data, (0, longest - len(data))) for data in held]))
    np.save("profiles_in.npy", picture)
    np.save("profiles_to.npy", np.stack(to_screen))
    np.save("profiles_from.npy", np.stack(from_screen))


if __name__ == "__main__":
    main()

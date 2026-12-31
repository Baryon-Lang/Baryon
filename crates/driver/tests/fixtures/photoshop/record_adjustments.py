"""Writes `adjustments.psd` and `brightness.psd` from files that Photoshop saved, those of the tests of psd-tools. Needs
psd-tools 1.29 and NumPy, and is run with the compiler and the folder of those files:

    python3 record_adjustments.py target/release/baryon psd-tools/tests/psd_files/adjustments

Each row of a picture is for one adjustment layer. The layer below has colours that the layers of
the file make before it, which `before.byn` works out. The adjustment has the block of settings that
Photoshop wrote, byte for byte, with a mask for this row, and the flat picture has the colours that
Photoshop made of them.
"""

import re
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from psd_tools import PSDImage

WIDTH = 48  # how many colours of each file are kept
KINDS = ["nvrt", "thrs", "post", "levl", "curv", "expA", "brit", "hue2", "mixr", "blwh", "selc"]
FILES = [  # the name of a file, and which of its adjustment layers
    ("invert_rgb", 0), ("threshold_rgb", 1), ("posterize_rgb", 0), ("levels_rgb", 0),
    ("levels_rgb", 2), ("curves_rgb", 1), ("exposure_rgb", 0), ("brightnesscontrast_legacy_rgb", 0),
    ("huesaturation_rgb", 3), ("huesaturation_saturation_rgb", 2),
    ("huesaturation_lightness_rgb", 1), ("huesaturation_colorize_rgb", 0),
    ("blackandwhite_rgb", 0), ("blackandwhite_out_of_range_rgb", 0), ("blackandwhite_tint_rgb", 0),
]
BRIGHTNESS = [("brightnesscontrast_rgb", place) for place in range(4)]  # without "Use Legacy"


def mask_of(layer, width, height):
    """The mask of an adjustment layer, 0 to 255, as large as the picture."""
    record = layer.low_level
    data = record.mask_data
    if data is None:
        return np.full((height, width), 255)
    shares = np.full((height, width), data.background_color)
    for info, channel in zip(record.channel_info, layer._channels):
        if int(info.id) == -2 and data.width * data.height > 0:
            samples = channel.get_data(data.width, data.height, 8, 1)
            samples = np.frombuffer(samples, np.uint8).reshape(data.height, data.width)
            top, left = max(data.top, 0), max(data.left, 0)
            low, right = min(data.bottom, height), min(data.right, width)
            shares[top:low, left:right] = samples[
                top - data.top : low - data.top, left - data.left : right - data.left
            ]
    return shares


def row_of(folder, colors, name, place):
    """The blocks of the adjustment at `place` of a file, and colours before and after it."""
    path = folder / f"{name}.psd"
    picture = PSDImage.open(path)
    width, height = picture.size
    below = np.fromfile(colors / f"{name}.raw", np.uint8).reshape(height, width, 4)
    masks = []
    for layer in picture.descendants():
        if layer.kind not in ("pixel", "group"):
            masks.append(mask_of(layer, width, height))
    blocks = []
    data = path.read_bytes()
    for found in re.finditer(b"8BIM(....)", data, re.S):
        kind = found[1].decode("latin1")
        size = struct.unpack(">I", data[found.end() : found.end() + 4])[0]
        settings = (kind, data[found.end() + 4 : found.end() + 4 + size])
        if kind in KINDS:
            blocks.append([settings])
        elif kind == "CgEd":  # more about the block before it
            blocks[-1].append(settings)
    alone = (masks[place] == 255) & (below[..., 3] == 255)
    for k, mask in enumerate(masks):
        if k != place:
            alone &= mask == 0
    after = np.round(picture.numpy()[..., :3] * 255).astype(np.uint8)
    pairs = np.unique(np.concatenate([below[alone][:, :3], after[alone]], 1), axis=0)
    pairs = pairs[np.linspace(0, len(pairs) - 1, WIDTH).astype(int)]
    return blocks[place], pairs[:, :3], pairs[:, 3:]


def block(name, data):
    """A block of settings, a multiple of four bytes long."""
    data += bytes(-len(data) % 4)
    return b"8BIM" + name.encode() + struct.pack(">I", len(data)) + data


def layer_of(name, box, channels, mask, blocks):
    """The settings of a layer, and its samples, which are not packed."""
    head = struct.pack(">4iH", box[1], box[0], box[3], box[2], len(channels))
    samples = b""
    for kind, data in channels:
        head += struct.pack(">hI", kind, 2 + len(data))
        samples += b"\0\0" + data
    head += b"8BIMnorm" + bytes([255, 0, 8, 0])
    extra = struct.pack(">I", 0)
    if mask is not None:
        extra = struct.pack(">I4iBBH", 20, mask[1], mask[0], mask[3], mask[2], 0, 0, 0)
    extra += struct.pack(">I", 0)
    letters = bytes([len(name)]) + name.encode()
    extra += letters + bytes(-len(letters) % 4)
    for kind, data in blocks:
        extra += block(kind, data)
    return head + struct.pack(">I", len(extra)) + extra, samples


def record(files, target):
    """Writes the file `target` into the folder of this script, with a row for each of `files`."""
    baryon, folder = sys.argv[1], Path(sys.argv[2])
    with tempfile.TemporaryDirectory() as place:
        program = Path(place) / "program"
        program.mkdir()
        here = Path(__file__).parent
        (program / "main.byn").write_bytes((here / "before.byn").read_bytes())
        names = sorted({name for name, _ in files})
        subprocess.run([baryon, "run", program, "--", folder, place, *names], check=True)
        rows = [row_of(folder, Path(place), *one) for one in files]
    height = len(rows)
    before = np.stack([row[1] for row in rows])
    after = np.stack([row[2] for row in rows])
    whole = (0, 0, WIDTH, height)
    planes = [(k, before[..., k].tobytes()) for k in range(3)]
    layers = [layer_of("Colours", whole, planes, None, [])]
    for i, (settings, _, _) in enumerate(rows):
        channels = [(-1, b""), (0, b""), (1, b""), (2, b""), (-2, bytes([255]) * WIDTH)]
        name = f"{files[i][0]} {files[i][1]}"
        layers.append(layer_of(name, (0, 0, 0, 0), channels, (0, i, WIDTH, i + 1), settings))
    info = struct.pack(">h", len(layers)) + b"".join(one[0] for one in layers)
    info += b"".join(one[1] for one in layers)
    info += bytes(-len(info) % 4)
    info = struct.pack(">I", len(info)) + info + struct.pack(">I", 0)
    file = b"8BPS" + struct.pack(">H6xHIIHH", 1, 3, height, WIDTH, 8, 3) + bytes(8)
    file += struct.pack(">I", len(info)) + info + b"\0\0"
    file += b"".join(after[..., k].tobytes() for k in range(3))
    Path(__file__).with_name(target).write_bytes(file)


record(FILES, "adjustments.psd")
record(BRIGHTNESS, "brightness.psd")

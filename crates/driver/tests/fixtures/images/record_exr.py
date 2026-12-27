"""Writes `exr.npy`, the bytes of OpenEXR files one after another, `exr_sizes.npy`, how many each
has, `exr_channels.npy`, the numbers of their channels, and `exr_black.npy`, the bytes of a file of
wide black lines, which packs as small as any can, for `exr.byn`. Run it here:
`python3 record_exr.py`, with NumPy and OpenEXR 3.5.5, the official library.

That library writes every file, and reads the numbers back. It does not read a file with smaller
copies whose copies were left out, as its Python module writes one: there the numbers are those that
were given to it, which these ways of packing keep.
"""

import tempfile
from pathlib import Path

import numpy as np
import OpenEXR

PACKINGS = ["NO", "RLE", "ZIPS", "ZIP", "PIZ", "PXR24", "B44", "B44A"]
REFUSED = ["DWAA", "DWAB", "HTJ2K256", "ZSTD"]
LINES, TILES = OpenEXR.scanlineimage, OpenEXR.tiledimage


def packing(name):
    """The number of a way of packing."""
    return getattr(OpenEXR, name + "_COMPRESSION")


def numbers(rng, height, width, kind="float16"):
    """Light that changes slowly, with a little noise and one even part."""
    y, x = np.mgrid[0:height, 0:width]
    light = np.exp(np.sin(x / 9) + np.cos(y / 7)) * (1 + 0.05 * rng.random((height, width)))
    light[height // 3 : height // 2, width // 4 : width // 2] = 0.5
    return (light * (90000 if kind == "uint32" else 1)).astype(kind)


def tiles(across, down, mode):
    """How a file is cut into tiles."""
    made = OpenEXR.TileDescription()
    made.xSize, made.ySize, made.mode = across, down, mode
    return made


def parts():
    """The parts of every file."""
    rng = np.random.default_rng(2)
    part = OpenEXR.Part
    for name in PACKINGS:
        head = {"compression": packing(name), "type": LINES}
        yield [part(dict(head), {k: numbers(rng, 35, 37) for k in "RGB"})]
        mixed = {k: numbers(rng, 34, 19) for k in ("A", "Y", "lamp.R")}
        mixed["Z"] = numbers(rng, 34, 19, "float32")
        mixed["object"] = numbers(rng, 34, 19, "uint32")
        yield [part(dict(head), mixed)]
        yield [part({"compression": packing(name), "type": TILES,
                     "tiles": tiles(16, 9, OpenEXR.ONE_LEVEL), "lineOrder": OpenEXR.DECREASING_Y},
                    {k: numbers(rng, 20, 37) for k in "RGBA"})]
    # Channels whose equal steps look equal, with every float of 16 bits, each in a square of its
    # own, or a few of them.
    every = np.arange(0, 65536, 47, "uint16")[:1369].view("float16").reshape(37, 37)
    every = np.repeat(np.repeat(every, 4, 0), 4, 1)
    channel = OpenEXR.Channel("Y", every, 1, 1, True)
    yield [part({"compression": packing("B44A"), "type": LINES}, {"Y": channel})]
    # More kinds of numbers than 14 bits count, for the other wavelet of PIZ.
    noise = rng.integers(0, 31744, (140, 140)).astype("uint16").view("float16")
    yield [part({"compression": packing("PIZ"), "type": LINES}, {"Y": noise})]
    for name in ("ZIP", "PIZ"):
        yield [part({"compression": packing(name), "type": TILES,
                     "tiles": tiles(16, 16, OpenEXR.MIPMAP_LEVELS)},
                    {k: numbers(rng, 20, 37) for k in "RGB"})]
    # What has pixels lies partly outside the picture shown.
    yield [part({"compression": packing("ZIP"), "type": LINES,
                 "dataWindow": ((-5, -7), (31, 12)), "displayWindow": ((2, -3), (41, 20))},
                {k: numbers(rng, 20, 37) for k in "RGB"})]
    shown = {"displayWindow": ((0, 0), (10, 8))}
    yield [part({"compression": packing("ZIP"), "type": LINES} | shown,
                {"R": numbers(rng, 4, 5)}, "red"),
           part({"compression": packing("PIZ"), "type": TILES} | shown | {
                 "tiles": tiles(8, 8, OpenEXR.ONE_LEVEL)},
                {f"left.{k}": numbers(rng, 9, 11, "float32") for k in "RGBA"}, "left"),
           part({"compression": packing("NO"), "type": LINES} | shown, {"Y": numbers(rng, 6, 3)}, "grey")]
    for name in REFUSED:
        yield [part({"compression": packing(name), "type": LINES},
                    {k: numbers(rng, 4, 5) for k in "RGB"})]


def record():
    """Writes the four files."""
    files, samples = [], []
    path = str(Path(tempfile.mkdtemp()) / "one.exr")
    made = list(parts())
    for number, held in enumerate(made):
        given = [{name: np.array(getattr(each, "pixels", each), "float32")
                  for name, each in sorted(part.channels.items())} for part in held]
        OpenEXR.File(held).write(path)
        files.append(np.frombuffer(Path(path).read_bytes(), "uint8"))
        if number >= len(made) - len(REFUSED):
            continue
        has_copies = "tiles" in held[0].header and (
            held[0].header["tiles"].mode == OpenEXR.MIPMAP_LEVELS)
        if not has_copies:
            read = OpenEXR.File(path, separate_channels=True).parts
            given = [{name: each.pixels.astype("float32")
                      for name, each in sorted(part.channels.items())} for part in read]
        samples += [each.ravel() for part in given for each in part.values()]
    black = np.zeros((40, 6000), "float32")
    head = {"compression": packing("PXR24"), "type": LINES}
    OpenEXR.File(head, {"Y": black}).write(path)
    np.save("exr_black.npy", np.frombuffer(Path(path).read_bytes(), "uint8"))
    np.save("exr.npy", np.concatenate(files))
    np.save("exr_sizes.npy", np.array([len(file) for file in files]))
    np.save("exr_channels.npy", np.concatenate(samples))


record()

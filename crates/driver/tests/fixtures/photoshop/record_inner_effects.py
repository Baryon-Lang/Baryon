"""Writes `inner-effects.psd` and `contours.psd` from files that Photoshop saved, those of the tests of
psd-tools. Needs nothing but Python, and is run with the folder of those files:

    python3 record_inner_effects.py psd-tools/tests/psd_files

The layers with the effects that are measured are kept, and of the flat picture what shows them. A
layer keeps its pixels and its effects as Photoshop saved them, without the settings of its text. The
satin is moved beside the inner glow, where the flat picture is empty.
"""

import struct
import sys
from pathlib import Path

KEPT = [b"lfx2", b"luni", b"infx", b"clbl", b"iOpa", b"knko", b"fxrp"]


class Reader:
    """Bytes that are read one number after another."""

    def __init__(self, data, at=0):
        self.data, self.at = data, at

    def number(self, size=4):
        """The next number of so many bytes."""
        return int.from_bytes(self.bytes(size), "big")

    def bytes(self, count):
        """The next bytes."""
        self.at += count
        return self.data[self.at - count : self.at]


def unpacked(row):
    """A row of samples that was packed by PackBits."""
    made, at = bytearray(), 0
    while at < len(row):
        count = row[at]
        if count < 128:
            made += row[at + 1 : at + 2 + count]
            at += 2 + count
        else:
            made += bytes([row[at + 1]]) * (257 - count)
            at += 2
    return bytes(made)


def packed(row):
    """The same by PackBits, with every run of three or more as one."""
    made, plain, at = bytearray(), bytearray(), 0
    while at < len(row):
        end = at
        while end < len(row) and row[end] == row[at] and end - at < 128:
            end += 1
        is_run = end - at > 2
        if not is_run:
            plain += row[at : at + 1]
            end = at + 1
        if plain and (is_run or len(plain) == 128 or end == len(row)):
            made += bytes([len(plain) - 1]) + plain
            plain = bytearray()
        if is_run:
            made += bytes([257 - (end - at), row[at]])
        at = end
    return bytes(made)


def layers_of(data):
    """The layers of a file with 8 bits, each with its box, its planes and its blocks, the resources
    with the light, and where the flat picture starts."""
    read = Reader(data, 26)
    read.bytes(read.number())
    end = read.number() + read.at
    light = b""
    while read.at < end:
        start = read.at
        read.bytes(4)
        kind = read.number(2)
        name = read.number(1)
        read.bytes(name + (name + 1) % 2)
        size = read.number()
        read.bytes(size + size % 2)
        light += data[start : read.at] if kind in (1037, 1049) else b""
    after = read.number() + read.at
    read.number()
    layers = []
    for _ in range(abs(int.from_bytes(read.bytes(2), "big", signed=True))):
        box = list(struct.unpack(">4i", read.bytes(16)))  # top, left, bottom, right
        planes = [(read.bytes(2), read.number()) for _ in range(read.number(2))]
        look = read.bytes(12)
        rest = read.number() + read.at
        read.bytes(read.number())
        read.bytes(read.number())
        read.bytes(read.number(1) // 4 * 4 + 3)
        blocks = {}
        while read.at < rest:
            read.bytes(4)
            key = read.bytes(4)
            blocks[key] = read.bytes(read.number())
        layers.append([box, planes, look, blocks])
    for layer in layers:
        layer[1] = [(name, read.bytes(size)) for name, size in layer[1]]
    return layers, light, after


def flat_of(data, at):
    """The rows of the flat picture that starts at `at`, one plane after another."""
    count, rows = struct.unpack(">HI", data[12:18])
    read = Reader(data, at)
    assert read.number(2) == 1, "the flat picture is not packed"
    sizes = [read.number(2) for _ in range(count * rows)]
    lines = [bytearray(unpacked(read.bytes(size))) for size in sizes]
    return [lines[i * rows : (i + 1) * rows] for i in range(count)]


def written(layers, light, flat, box):
    """A file of those `layers` whose picture is the part of `flat` in `box`."""
    top, left, bottom, right = box
    records, planes = struct.pack(">h", len(layers)), b""
    for (up, along, down, across), own, look, blocks in layers:
        records += struct.pack(">4iH", up - top, along - left, down - top, across - left, len(own))
        for name, samples in own:
            records += name + struct.pack(">I", len(samples))
            planes += samples
        rest = bytes(12)  # no mask, no ranges and no name in Latin letters
        for key in KEPT:
            if key in blocks:
                rest += b"8BIM" + key + struct.pack(">I", len(blocks[key])) + blocks[key]
        records += look + struct.pack(">I", len(rest)) + rest
    body = records + planes
    body += bytes(-len(body) % 4)
    whole = struct.pack(">I", len(body)) + body + bytes(4)
    rows = [packed(line[left:right]) for plane in flat for line in plane[top:bottom]]
    head = b"8BPS" + struct.pack(">H6xHIIHH", 1, len(flat), bottom - top, right - left, 8, 3)
    made = head + bytes(4) + struct.pack(">I", len(light)) + light + struct.pack(">I", len(whole))
    made += whole + struct.pack(">H", 1) + b"".join(struct.pack(">H", len(row)) for row in rows)
    return made + b"".join(rows)


def name_of(layer):
    """What a layer is called."""
    text = layer[3][b"luni"]
    return text[4 : 4 + 2 * int.from_bytes(text[:4], "big")].decode("utf-16-be").rstrip("\0")


def main():
    """Writes the files beside this script."""
    here = Path(__file__).parent
    data = (Path(sys.argv[1]) / "layer_effects.psd").read_bytes()
    layers, light, after = layers_of(data)
    flat = flat_of(data, after)
    names = ["Background", "Bevel", "Emboss", "Outer Glow", "Inner Glow", "Inner Shadow"]
    names += ["Drop Shadow", "Satin"]
    layers = [layer for layer in layers if name_of(layer) in names]
    box = layers[-1][0]
    down, along = 164 - box[0], 590 - box[1]
    for plane in flat:
        for row in range(box[0], box[2]):
            plane[row + down][box[1] + along : box[3] + along] = plane[row][box[1] : box[3]]
    layers[-1][0] = [box[0] + down, box[1] + along, box[2] + down, box[3] + along]
    made = written(layers, light, flat, (0, 0, 350, 800))
    (here / "inner-effects.psd").write_bytes(made)
    data = (Path(sys.argv[1]) / "layer_params.psd").read_bytes()
    layers, light, after = layers_of(data)
    made = written(layers, light, flat_of(data, after), (50, 100, 570, 500))
    (here / "contours.psd").write_bytes(made)


main()

"""Writes `outline-*.psd` from files that Photoshop saved, those of the tests of psd-tools, without
the pixels of their one shape. Needs nothing but Python, and is run with the folder of those files:

    python3 record_outlines.py psd-tools/tests/psd_files/path-operations

Photoshop saves a shape like that in some pictures. What is left says how it looks: its colour, its
outline, and the flat picture, byte for byte.
"""

import struct
import sys
from pathlib import Path

NAMES = ["exclude-group", "subtract-group", "intersect-group"]


def number(data, at, size=4):
    """The number in `size` bytes at `at`."""
    return int.from_bytes(data[at : at + size], "big")


def without_pixels(data):
    """The file `data` with one layer, whose box and planes are made empty."""
    at = 26
    for _ in range(2):  # the colours and the resources
        at += 4 + number(data, at)
    start = at  # of the layers and what goes with them
    end = start + 4 + number(data, start)
    first = start + 8
    assert number(data, first, 2) in (1, 65535), "there are more layers"
    record = first + 2
    count = number(data, record + 16, 2)
    made = bytearray(data[record + 18 : record + 18 + 6 * count])
    size = 0
    for i in range(count):
        size += number(made, 6 * i + 2)
        made[6 * i + 2 : 6 * i + 6] = struct.pack(">I", 2)  # how it is packed, and nothing
    rest = record + 18 + 6 * count
    planes = rest + 16 + number(data, rest + 12)
    layers = data[first : first + 2] + bytes(16) + data[record + 16 : record + 18] + bytes(made)
    layers += data[rest:planes] + bytes(2 * count)
    layers += bytes(-len(layers) % 4)
    after = data[first + number(data, start + 4) : end]
    assert planes + size <= first + number(data, start + 4), "the planes are too long"
    whole = struct.pack(">I", len(layers)) + layers + after
    return data[:start] + struct.pack(">I", len(whole)) + whole + data[end:]


def main():
    """Writes the files beside this script."""
    for name in NAMES:
        data = (Path(sys.argv[1]) / f"{name}.psd").read_bytes()
        made = without_pixels(data)
        (Path(__file__).parent / f"outline-{name}.psd").write_bytes(made)


main()

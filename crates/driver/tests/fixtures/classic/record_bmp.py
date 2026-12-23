"""Writes `bmp.txt` and `bmp_damaged.txt`, the files that `bmp.byn` reads (roadmap 4.8.19.1).

Every file is built here from Microsoft's description, and the picture noted beside it is the one
it was built from, not what some reader makes of it. The script also prints where Pillow sees
another picture or cannot read the file. Needs NumPy and Pillow: `python3 record_bmp.py`.
"""

import io
import struct
import zlib

import numpy as np
from PIL import Image

RANDOM = np.random.default_rng(19)
GREYS = {
    bits: [(i * (255 // ((1 << bits) - 1)),) * 3 for i in range(1 << bits)] for bits in (1, 2, 4, 8)
}
MASKS_565 = (0xF800, 0x7E0, 0x1F)
MASKS_32 = (0xFF0000, 0xFF00, 0xFF, 0xFF000000)


def file(
    width,
    height,
    bits,
    body,
    *,
    size=40,
    compression=0,
    palette=(),
    masks=(),
    gap=0,
    colours=None,
    start=None,
    top_down=False,
):
    """A whole file with the rows `body` after a header of `size` bytes."""
    if size == 12:
        header = struct.pack("<IHHHH", 12, width, height, 1, bits)
    else:
        header = struct.pack(
            "<IiiHHIIiiII",
            size,
            width,
            -height if top_down else height,
            1,
            bits,
            compression,
            len(body),
            0,
            0,
            len(palette) if colours is None else colours,
            0,
        )[:size]
        header = header.ljust(size, b"\0")
        packed = struct.pack(f"<{len(masks)}I", *masks)
        header = header[:40] + packed + header[40 + len(packed) :]
    each = b"" if size == 12 else b"\0"
    table = b"".join(bytes((b, g, r)) + each for r, g, b in palette) + b"\0" * gap
    begin = 14 + len(header) + len(table) if start is None else start
    whole = 14 + len(header) + len(table) + len(body)
    return struct.pack("<2sIHHI", b"BM", whole, 0, 0, begin) + header + table + body


def rows(pixels, bits, top_down=False):
    """The numbers `pixels`, rows by columns, packed in `bits` each, a row to a multiple of 4 bytes."""
    out = b""
    for line in pixels if top_down else pixels[::-1]:
        if bits < 8:
            text = "".join(f"{value:0{bits}b}" for value in line)
            text += "0" * (-len(text) % 8)
            row = bytes(int(text[i : i + 8], 2) for i in range(0, len(text), 8))
        else:
            row = b"".join(int(value).to_bytes(bits // 8, "little") for value in line)
        out += row + b"\0" * (-len(row) % 4)
    return out


def packed(channels, masks):
    """`channels`, each already in its own range, put where `masks` say, and spread over 0 to 255."""
    pixels = np.zeros(channels.shape[:2], dtype=np.int64)
    shown = np.zeros(channels.shape, dtype=np.uint8)
    for at, mask in enumerate(masks):
        low = (mask & -mask).bit_length() - 1
        pixels |= channels[..., at].astype(np.int64) << low
        shown[..., at] = np.floor(channels[..., at] * 255 / (mask >> low) + 0.5)
    return pixels, shown


def random_channels(height, width, masks):
    """Random numbers in the range that each of `masks` has room for."""
    return np.stack(
        [RANDOM.integers(0, (mask // (mask & -mask)) + 1, (height, width)) for mask in masks],
        axis=2,
    )


def encoded(pixels, bits):
    """`pixels` run-length encoded, with runs, pixels as they are and moves over zeros."""
    out = b""
    for line in pixels[::-1]:
        at, line = 0, list(line)
        while at < len(line):
            run = 1
            while at + run < len(line) and line[at + run] == line[at] and run < 255:
                run += 1
            if line[at] == 0 and run > 4 and at + run < len(line):
                out += bytes((0, 2, run, 0))
            elif run > 2 or at + 3 > len(line):
                out += bytes((run, line[at] * 17 if bits == 4 else line[at]))
            else:
                run = min(len(line) - at, 3 + at % 5)
                piece = line[at : at + run]
                if bits == 4:
                    piece += [0] * (len(piece) % 2)
                    piece = [piece[i] * 16 + piece[i + 1] for i in range(0, len(piece), 2)]
                out += bytes((0, run)) + bytes(piece) + b"\0" * (len(piece) % 2)
            at += run
        out += b"\0\0"
    return out + b"\0\1"


def good():
    """Each file that must be read, by name, with its picture."""
    for bits in (1, 2, 4, 8):
        count = 1 << bits
        colours = [tuple(int(v) for v in RANDOM.integers(0, 256, 3)) for _ in range(count)]
        for width in (1, 7, 8, 13):
            pixels = RANDOM.integers(0, count, (5, width))
            picture = np.array(colours, np.uint8)[pixels]
            body = rows(pixels, bits)
            yield f"palette-{bits}-{width}", file(width, 5, bits, body, palette=colours), picture
        yield f"palette-{bits}-old", file(width, 5, bits, body, size=12, palette=colours), picture
        yield (
            f"palette-{bits}-none-said",
            file(width, 5, bits, body, palette=colours, colours=0),
            picture,
        )
        grey = np.array(GREYS[bits], np.uint8)[pixels][..., :1]
        yield f"greys-{bits}", file(width, 5, bits, body, palette=GREYS[bits]), grey
        turned = rows(pixels, bits, True)
        yield (
            f"palette-{bits}-down",
            file(width, 5, bits, turned, palette=colours, top_down=True),
            picture,
        )
    few = RANDOM.integers(0, 5, (4, 6))
    five = [(9, 8, 7), (1, 2, 3), (200, 100, 0), (0, 0, 255), (255, 255, 255)]
    yield "five-colours", file(6, 4, 8, rows(few, 8), palette=five), np.array(five, np.uint8)[few]
    yield "gap", file(6, 4, 8, rows(few, 8), palette=five, gap=11), np.array(five, np.uint8)[few]
    many = five + [(0, 0, 0)] * 300
    yield (
        "too-many-colours",
        file(6, 4, 8, rows(few, 8), palette=many),
        np.array(five, np.uint8)[few],
    )

    for bits in (4, 8):
        colours = [tuple(int(v) for v in RANDOM.integers(0, 256, 3)) for _ in range(1 << bits)]
        pixels = RANDOM.integers(0, 1 << bits, (9, 21))
        pixels[2, 3:15] = 0
        pixels[3, 2:19] = 5
        pixels[4] = 0
        pixels[6, 5:] = 3
        body = encoded(pixels, bits)
        picture = np.array(colours, np.uint8)[pixels]
        kind = 1 if bits == 8 else 2
        yield f"runs-{bits}", file(21, 9, bits, body, palette=colours, compression=kind), picture
        body = bytes((3, 0x11, 0, 0, 0, 2, 2, 1, 2, 0x11, 0, 1))
        pixels = np.zeros((4, 5), int)
        pixels[3, :3] = pixels[1, 2:4] = 1 if bits == 4 else 0x11
        picture = np.array(colours, np.uint8)[pixels]
        yield (
            f"runs-{bits}-early",
            file(5, 4, bits, body, palette=colours, compression=kind),
            picture,
        )

    plain = RANDOM.integers(0, 256, (4, 7, 4)).astype(np.uint8)
    for width in (1, 2, 3, 7):
        body = b"".join(line[:width, 2::-1].tobytes() + b"\0" * (width % 4) for line in plain[::-1])
        yield f"write-rgb-{width}", file(width, 4, 24, body), plain[:, :width, :3]
    yield "rgb-old", file(7, 4, 24, body, size=12), plain[..., :3]
    yield "rgb-124", file(7, 4, 24, body, size=124), plain[..., :3]
    body = b"".join(line[..., (2, 1, 0, 3)].tobytes() for line in plain[::-1])
    yield "no-alpha-said", file(7, 4, 32, body), plain[..., :3]
    yield "masks-no-alpha", file(7, 4, 32, body, compression=3, masks=MASKS_32[:3]), plain[..., :3]
    yield (
        "masks-52",
        file(7, 4, 32, body, size=52, compression=3, masks=MASKS_32[:3]),
        plain[..., :3],
    )
    yield "alpha-56", file(7, 4, 32, body, size=56, compression=3, masks=MASKS_32), plain
    yield "alpha-124", file(7, 4, 32, body, size=124, compression=3, masks=MASKS_32), plain
    after = file(7, 4, 32, struct.pack("<4I", *MASKS_32) + body, compression=6, start=70)
    yield "alpha-after", after, plain
    whole = bytearray(file(7, 4, 32, body, size=108, compression=3, masks=MASKS_32))
    whole[70:74] = b"BGRs"
    yield "write-rgba", bytes(whole), plain
    ramp = RANDOM.integers(0, 256, (3, 6))
    yield (
        "write-greys",
        file(6, 3, 8, rows(ramp, 8), palette=GREYS[8]),
        ramp.astype(np.uint8)[..., None],
    )

    layouts = [
        ("555", 16, (0x7C00, 0x3E0, 0x1F)),
        ("565", 16, MASKS_565),
        ("4444", 16, (0xF00, 0xF0, 0xF, 0xF000)),
        ("1555", 16, (0x7C00, 0x3E0, 0x1F, 0x8000)),
        ("1010102", 32, (0x3FF00000, 0xFFC00, 0x3FF, 0xC0000000)),
        ("rgba", 32, (0xFF, 0xFF00, 0xFF0000, 0xFF000000)),
    ]
    for name, bits, masks in layouts:
        pixels, shown = packed(random_channels(4, 5, masks), masks)
        size = 40 if len(masks) == 3 else 124
        gap = {}
        body = rows(pixels, bits)
        if size == 40:
            gap = {"start": 66}
            whole = file(5, 4, bits, struct.pack("<3I", *masks) + body, compression=3, **gap)
        else:
            whole = file(5, 4, bits, body, size=size, compression=3, masks=masks)
        yield f"masks-{name}", whole, shown
        if name == "555":
            yield "plain-16", file(5, 4, 16, body), shown


def damaged():
    """Files with one thing wrong, or that use what is not supported, by name."""
    body = bytes(range(48))
    palette = [(1, 2, 3), (4, 5, 6)]
    fine = file(4, 4, 24, body)
    yield "empty", b""
    yield "not-bmp", b"GIF89a" + bytes(60)
    yield "strange-header", fine[:14] + b"\x29" + fine[15:]
    yield "cut-header", fine[:40]
    yield "cut-masks", file(4, 4, 16, b"\0" * 5, compression=3, start=54)
    yield "zero-width", file(0, 4, 24, body)
    yield "negative-width", file(-4, 4, 24, body)
    yield "zero-height", file(4, 0, 24, body)
    yield "lowest-height", file(4, 1 << 31, 24, body, top_down=True)
    yield "past-limit", file(2000, 2000, 24, body)
    yield "bits-3", file(4, 4, 3, body)
    yield "bits-64", file(4, 4, 64, body)
    yield "jpeg", file(4, 4, 0, body, compression=4)
    yield "png", file(4, 4, 24, body, compression=5)
    yield "compression-9", file(4, 4, 8, body, compression=9)
    yield "os2-compression", file(4, 4, 24, body, size=64, compression=4)
    yield "runs-of-4-bits", file(4, 4, 4, body, compression=1, palette=palette)
    yield "runs-down", file(4, 4, 8, body, compression=1, palette=palette, top_down=True)
    yield "masks-24", file(4, 4, 24, body, compression=3)
    yield (
        "split-mask",
        file(4, 4, 32, body * 2, size=108, compression=3, masks=(0x505, 0xF000, 0xF0000, 0)),
    )
    yield (
        "shared-mask",
        file(4, 4, 32, body * 2, size=108, compression=3, masks=(0xFF, 0xFF0, 0xF0000, 0)),
    )
    yield (
        "wide-mask",
        file(4, 4, 16, body, size=108, compression=3, masks=(0x1F0000, 0x3E0, 0x1F, 0)),
    )
    yield "no-mask", file(4, 4, 32, body * 2, size=108, compression=3, masks=(0, 0, 0, 0xFF))
    yield "start-in-header", file(4, 4, 24, body, start=20)
    yield "start-past-end", file(4, 4, 24, body, start=5000)
    yield "no-palette", file(4, 4, 8, body, start=54)
    yield "cut-rows", fine[:-1]
    yield "cut-greys", file(4, 4, 8, body[:15], palette=GREYS[8])
    yield "lost-colour", file(4, 4, 8, body, palette=palette)
    for name, runs in [
        ("runs-wide", (5, 1)),
        ("runs-high", (0, 0) * 4 + (1, 1)),
        ("runs-move-far", (0, 2, 5, 0)),
        ("runs-move-high", (0, 2, 0, 5)),
        ("runs-cut", (3, 1)),
        ("runs-cut-move", (0, 2, 1)),
        ("runs-cut-piece", (0, 4, 1, 1)),
        ("runs-wide-piece", (0, 5, 1, 1, 1, 1, 1, 0)),
    ]:
        yield name, file(4, 4, 8, bytes(runs), palette=palette, compression=1)


def main():
    """Writes both lists, checking the first against Pillow."""
    seen = 0
    with open("bmp.txt", "w") as out:
        for name, data, picture in good():
            crc = zlib.crc32(picture.tobytes())
            print(name, data.hex(), *picture.shape, 8, crc, file=out)
            try:
                found = np.asarray(
                    Image.open(io.BytesIO(data)).convert(
                        {1: "L", 3: "RGB", 4: "RGBA"}[picture.shape[2]]
                    )
                )
            except (OSError, ValueError, NotImplementedError) as error:
                print(f"{name}: Pillow says {error}")
                continue
            most = abs(found.reshape(picture.shape).astype(int) - picture).max()
            seen += most == 0
            if most:
                print(f"{name}: Pillow differs by up to {most}")
    print(f"{seen} pictures are the same in Pillow")
    with open("bmp_damaged.txt", "w") as out:
        for name, data in damaged():
            print(name, data.hex() or "-", file=out)


if __name__ == "__main__":
    main()

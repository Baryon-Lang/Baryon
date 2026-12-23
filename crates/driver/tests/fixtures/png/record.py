"""Writes the fixtures of `crates/driver/tests/build/png.rs`, from PngSuite's files in `suite/`
and random pixels: `images.txt`, the PNG files and what a second decoder reads from each, and
`damaged.txt`, broken files. Run it here with pypng 0.20220715.0 installed.

The PNG files are encoded below from the specification, so that every colour type meets every
filter, interlacing and awkward size; pypng then decodes them, and Baryon must agree with it.
"""

import io
import random
import struct
import zlib
from pathlib import Path

import png

PASSES = [(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2),
          (0, 1, 1, 2)]
CHANNELS = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}
DEPTHS = {0: (1, 2, 4, 8, 16), 2: (8, 16), 3: (1, 2, 4, 8), 4: (8, 16), 6: (8, 16)}
SIZES = [(1, 1), (3, 5), (9, 8), (16, 3)]
SIGNATURE = b"\x89PNG\r\n\x1a\n"


def chunk(kind, data):
    """One chunk of `kind` holding `data`."""
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


def packed(samples, depth):
    """One row's samples as bytes, the first sample in the highest bits."""
    bits = "".join(format(sample, f"0{depth}b") for sample in samples)
    bits += "0" * (-len(bits) % 8)
    return bytes(int(bits[i:i + 8], 2) for i in range(0, len(bits), 8))


def paeth(a, b, c):
    """The specification's Paeth predictor."""
    pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
    return a if pa <= pb and pa <= pc else b if pb <= pc else c


def filtered(rows, step, choose):
    """The rows' bytes, each after its filter, which `choose` picks."""
    out = bytearray()
    above = bytes(len(rows[0]))
    for row in rows:
        kind = choose()
        out.append(kind)
        for i, value in enumerate(row):
            a = row[i - step] if i >= step else 0
            c = above[i - step] if i >= step else 0
            guess = [0, a, above[i], (a + above[i]) // 2, paeth(a, above[i], c)][kind]
            out.append((value - guess) & 255)
        above = row
    return bytes(out)


def encoded(width, height, depth, layout, interlaced, extra, source):
    """A PNG file of random samples with random filters; `extra` holds the chunks between the
    header and the data."""
    channels = CHANNELS[layout]
    top = len(extra[0]) // 3 if layout == 3 else 1 << depth
    pixels = [[[source.randrange(top) for _ in range(channels)] for _ in range(width)]
              for _ in range(height)]
    data = b""
    for left, down, across, step in PASSES if interlaced else [(0, 0, 1, 1)]:
        rows = [packed([s for pixel in row[left::across] for s in pixel], depth)
                for row in pixels[down::step]]
        if rows and rows[0]:
            data += filtered(rows, max(1, depth * channels // 8), lambda: source.randrange(5))
    data = zlib.compress(data)
    header = struct.pack(">IIBBBBB", width, height, depth, layout, 0, 0, interlaced)
    chunks = [chunk(b"IHDR", header)]
    for kind, part in zip((b"PLTE", b"tRNS"), extra):
        if part:
            chunks.append(chunk(kind, part))
    cut = len(data) // 2
    chunks += [chunk(b"IDAT", data[:cut]), chunk(b"IDAT", data[cut:]), chunk(b"IEND", b"")]
    return SIGNATURE + b"".join(chunks)


def pictured(data):
    """What pypng says `data` looks like: its shape, and its samples as bytes, 16-bit samples
    lowest byte first. Grey of few bits is stretched to 0 to 255."""
    reader = png.Reader(bytes=data)
    width, height, rows, info = reader.asDirect()
    rows = [list(row) for row in rows]
    depth, channels = info["bitdepth"], info["planes"]
    flat = [sample for row in rows for sample in row]
    if depth < 8:
        flat = [sample * 255 // ((1 << depth) - 1) for sample in flat]
    form = f"<{len(flat)}{'H' if depth == 16 else 'B'}"
    return (height, width, channels), struct.pack(form, *flat)


def main():
    """Writes both files."""
    source = random.Random(4631)
    files = [(path.stem, path.read_bytes()) for path in sorted(Path("suite").glob("*.png"))]
    for layout, depths in DEPTHS.items():
        for depth in depths:
            for width, height in SIZES:
                for interlaced in (0, 1):
                    palette = source.randbytes(3 * min(1 << depth, 200)) if layout == 3 else b""
                    files.append((f"t{layout}d{depth}w{width}h{height}i{interlaced}",
                                  encoded(width, height, depth, layout, interlaced,
                                          (palette, b""), source)))
            if layout in (0, 2):
                key = struct.pack(f">{CHANNELS[layout]}H", *[1] * CHANNELS[layout])
            elif layout == 3:
                key = source.randbytes((1 << depth) // 2)
            else:
                continue
            files.append((f"t{layout}d{depth}key", encoded(
                40, 11, depth, layout, 1,
                (source.randbytes(3 << depth) if layout == 3 else b"", key), source)))
    with open("images.txt", "w") as out:
        for name, data in files:
            shape, samples = pictured(data)
            print(name, data.hex(), *shape, zlib.crc32(samples), file=out)

    good = encoded(5, 4, 8, 2, 0, (b"", b""), source)
    header = good[8:33]
    rest = good[33:]
    end = chunk(b"IEND", b"")
    grey = lambda *v: chunk(b"IHDR", struct.pack(">IIBBBBB", *v))
    rows = lambda raw: chunk(b"IDAT", zlib.compress(raw))
    flipped = bytearray(good)
    flipped[60] ^= 1
    broken = [
        ("empty", b""),
        ("signature", b"GIF89a" + good[6:]),
        ("no-header", SIGNATURE + rest),
        ("header-crc", good[:20] + b"\x01" + good[21:]),
        ("zero-width", SIGNATURE + grey(0, 1, 8, 0, 0, 0, 0) + rows(b"\0") + end),
        ("huge-side", SIGNATURE + grey(1 << 31, 1, 8, 0, 0, 0, 0) + rows(b"\0") + end),
        ("huge", SIGNATURE + grey(0x7FFFFFFF, 0x7FFFFFFF, 16, 6, 0, 0, 0) + rows(b"\0") + end),
        ("past-limit", SIGNATURE + grey(13378, 13378, 8, 0, 0, 0, 0) + rows(b"\0") + end),
        ("at-limit", SIGNATURE + grey(13377, 13377, 8, 0, 0, 0, 0) + rows(b"\0") + end),
        ("at-limit-interlaced",
         SIGNATURE + grey(13377, 13377, 8, 0, 0, 0, 1) + rows(b"\0") + end),
        ("large-claim", SIGNATURE + grey(60000, 60000, 8, 0, 0, 0, 1) + rows(b"\0") + end),
        ("bad-depth", SIGNATURE + grey(1, 1, 4, 2, 0, 0, 0) + rows(b"\0\0\0\0") + end),
        ("bad-colour", SIGNATURE + grey(1, 1, 8, 5, 0, 0, 0) + rows(b"\0\0") + end),
        ("bad-method", SIGNATURE + grey(1, 1, 8, 0, 1, 0, 0) + rows(b"\0\0") + end),
        ("bad-interlace", SIGNATURE + grey(1, 1, 8, 0, 0, 0, 2) + rows(b"\0\0") + end),
        ("cut-in-chunk", good[:70]),
        ("no-end", good[:-12]),
        ("data-crc", bytes(flipped)),
        ("no-data", SIGNATURE + header + end),
        ("split-data",
         SIGNATURE + header + rows(b"\0") + chunk(b"tEXt", b"a\0b") + rows(b"") + end),
        ("few-rows", SIGNATURE + header + rows(b"\0" * 16) + end),
        ("bad-filter", SIGNATURE + header + rows(b"\5" + b"\0" * 63) + end),
        ("bad-deflate", SIGNATURE + header + chunk(b"IDAT", b"\x78\x9c\xff\xff\xff") + end),
        ("unknown-critical", SIGNATURE + header + chunk(b"ABCD", b"") + rest),
        ("no-palette", SIGNATURE + grey(1, 1, 8, 3, 0, 0, 0) + rows(b"\0\0") + end),
        ("grey-palette",
         SIGNATURE + grey(1, 1, 8, 0, 0, 0, 0) + chunk(b"PLTE", b"abc") + rows(b"\0\0") + end),
        ("odd-palette",
         SIGNATURE + grey(1, 1, 8, 3, 0, 0, 0) + chunk(b"PLTE", b"abcd") + rows(b"\0\0") + end),
        ("long-palette",
         SIGNATURE + grey(1, 1, 1, 3, 0, 0, 0) + chunk(b"PLTE", b"abcdefghi") + rows(b"\0\0")
         + end),
        ("late-palette",
         SIGNATURE + grey(1, 1, 8, 3, 0, 0, 0) + rows(b"\0\0") + chunk(b"PLTE", b"abc") + end),
        ("past-palette",
         SIGNATURE + grey(1, 1, 8, 3, 0, 0, 0) + chunk(b"PLTE", b"abc") + rows(b"\0\1") + end),
        ("fine-damaged-text",
         SIGNATURE + header + chunk(b"tEXt", b"a\0b")[:-1] + b"!" + rest),
        ("fine-trailing-bytes", good + b"more"),
        ("fine-long-data",
         SIGNATURE + grey(1, 1, 8, 0, 0, 0, 0) + rows(bytes(100000)) + end),
    ]
    with open("damaged.txt", "w") as out:
        for name, data in broken:
            print(name, data.hex() or "-", file=out)


main()

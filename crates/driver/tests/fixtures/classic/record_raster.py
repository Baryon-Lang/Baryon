"""Writes `raster.txt` and `raster_damaged.txt`, the PCX, SGI and Sun raster files that `raster.byn`
reads (roadmap 4.8.19.5).

Every file is built here from its format's description, and the picture noted beside it is the one
it was built from. The script also prints where Pillow sees another picture or cannot read the file.
Needs NumPy and Pillow: `python3 record_raster.py`.
"""

import io
import struct
import zlib

import numpy as np
from PIL import Image

RANDOM = np.random.default_rng(23)
RAMP = np.repeat(np.arange(256, dtype=np.uint8)[:, None], 3, axis=1)


def picture_of(height, width, channels):
    """A random picture with some rows of runs."""
    made = RANDOM.integers(0, 256, (height, width, channels)).astype(np.uint8)
    made[1, 1:] = made[1, 0]
    made[2] = 200
    return made


def bits_of(rows, bits):
    """Each of the `rows` of numbers packed in `bits` each, the first in the highest bits."""
    unpacked = np.unpackbits(rows.astype(np.uint8)[..., None], axis=2)[..., 8 - bits :]
    return np.packbits(unpacked.reshape(len(rows), -1), axis=1)


def pcx_runs(line):
    """A line of bytes run-length encoded as in PCX."""
    out, at = b"", 0
    while at < len(line):
        count = 1
        while count < 63 and at + count < len(line) and line[at + count] == line[at]:
            count += 1
        if count > 1 or line[at] >= 192:
            out += bytes([192 + count])
        out += line[at : at + 1]
        at += count
    return out


def pcx(
    planes, width, bits, *, corner=(5, 9), version=5, colours=b"", packed=True, whole=False, end=b""
):
    """A PCX file whose `planes` are rows by planes by bytes."""
    height, count, size = planes.shape
    head = struct.pack(
        "<BBBBHHHHHH",
        10,
        version,
        int(packed),
        bits,
        *corner,
        corner[0] + width - 1,
        corner[1] + height - 1,
        72,
        72,
    )
    head += colours.ljust(48, b"\0") + struct.pack("<BBHH", 0, count, size, 1)
    head = head.ljust(128, b"\0")
    if not packed:
        return head + planes.tobytes() + end
    if whole:
        return head + pcx_runs(planes.tobytes()) + end
    return head + b"".join(pcx_runs(plane.tobytes()) for row in planes for plane in row) + end


def even(rows):
    """`rows` of bytes, each filled up to an even number."""
    return np.pad(rows, ((0, 0), (0, rows.shape[1] % 2)))


def sun_runs(data):
    """`data` run-length encoded as in Sun raster files."""
    out, at = b"", 0
    while at < len(data):
        count = 1
        while count < 256 and at + count < len(data) and data[at + count] == data[at]:
            count += 1
        if count > 2 or (count > 1 and data[at] == 128):
            out += bytes([128, count - 1, data[at]])
        elif data[at] == 128:
            out += b"\x80\0"
        else:
            out, count = out + data[at : at + 1], 1
        at += count
    return out


def sun(rows, width, bits, kind=1, colours=b"", palette=None):
    """A Sun raster file with these `rows` of bytes."""
    body = even(rows).tobytes()
    if kind == 2:
        body = sun_runs(body)
    has = int(bool(colours)) if palette is None else palette
    numbers = (0x59A66A95, width, len(rows), bits, len(body), kind, has, len(colours))
    return struct.pack(">8I", *numbers) + colours + body


def sgi(picture, packed=False, sides=None):
    """An SGI file of the samples of `picture`, of 8 or 16 bits."""
    height, width, channels = picture.shape
    step = picture.itemsize
    sides = sides or (2 if channels == 1 else 3)
    head = struct.pack(
        ">HBBHHHHII", 474, int(packed), step, sides, width, height, channels, 0, 256**step - 1
    )
    lines = [picture[row, :, channel] for channel in range(channels) for row in range(height)[::-1]]
    if not packed:
        body = b"".join(line.astype(f">u{step}").tobytes() for line in lines)
        return head.ljust(512, b"\0") + body
    starts, sizes, body, at = [], [], b"", 512 + 8 * len(lines)
    for line in lines:
        numbers, place = [], 0
        while place < width:
            count = 1
            while count < 127 and place + count < width and line[place + count] == line[place]:
                count += 1
            if count > 2:
                numbers += [count, line[place]]
            else:
                count = min(1 + place % 5, width - place)
                numbers += [128 + count, *line[place : place + count]]
            place += count
        piece = np.array([*numbers, 0], dtype=f">u{step}").tobytes()
        starts.append(at)
        sizes.append(len(piece))
        at += len(piece)
        body += piece
    return head.ljust(512, b"\0") + struct.pack(f">{2 * len(lines)}I", *starts, *sizes) + body


def good_pcx():
    """Each PCX file that must be read, by name, with its picture."""
    for width in (1, 6, 7, 130):
        for channels in (1, 3):
            made = picture_of(4, width, channels)
            planes = np.stack([even(made[..., i]) for i in range(channels)], axis=1)
            end = b"\x0c" + RAMP.tobytes() if channels == 1 else b""
            whole = pcx(planes, width, 8, corner=(0, 0), end=end)
            yield f"write-pcx-{channels}-{width}", whole, made
            yield (
                f"pcx-{channels}-{width}-over-rows",
                pcx(planes, width, 8, end=end, whole=True),
                made,
            )
            yield f"pcx-{channels}-{width}-plain", pcx(planes, width, 8, packed=False), made
    colours = RANDOM.integers(0, 256, (256, 3)).astype(np.uint8)
    numbers = RANDOM.integers(0, 256, (4, 9))
    planes = even(numbers.astype(np.uint8))[:, None]
    end = b"\x0c" + colours.tobytes()
    yield "pcx-256-colours", pcx(planes, 9, 8, end=end), colours[numbers]
    bits = RANDOM.integers(0, 2, (4, 13))
    shown = (255 * bits).astype(np.uint8)[..., None]
    yield "pcx-bits", pcx(even(bits_of(bits, 1))[:, None], 13, 1, version=0), shown
    for count in (2, 3, 4):
        numbers = RANDOM.integers(0, 1 << count, (4, 13))
        planes = np.stack([even(bits_of(numbers >> i & 1, 1)) for i in range(count)], axis=1)
        whole = pcx(planes, 13, 1, colours=colours[:16].tobytes())
        yield f"pcx-{count}-planes", whole, colours[numbers]
    whole = pcx(
        even(bits_of(numbers, 4))[:, None], 13, 4, version=2, colours=colours[:16].tobytes()
    )
    yield "pcx-4-bits", whole, colours[numbers]


def good():
    """Each file that must be read, by name, with its picture."""
    yield from good_pcx()
    for width in (1, 6, 7, 300):
        for channels in (1, 3):
            made = picture_of(4, width, channels)
            blue_first = made[..., ::-1].reshape(4, -1)
            bits = 8 * channels
            yield f"write-sun-{channels}-{width}", sun(blue_first, width, bits), made
            yield f"sun-{channels}-{width}-packed", sun(blue_first, width, bits, 2), made
            yield f"sun-{channels}-{width}-old", sun(blue_first, width, bits, 0), made
            yield (
                f"sun-{channels}-{width}-red-first",
                sun(made.reshape(4, -1), width, bits, 3),
                made,
            )
    made = picture_of(4, 5, 4)
    yield "sun-32", sun(made.reshape(4, -1), 5, 32), made[..., :0:-1]
    yield "sun-32-red-first", sun(made.reshape(4, -1), 5, 32, 3), made[..., 1:]
    colours = RANDOM.integers(0, 256, (30, 3)).astype(np.uint8)
    numbers = RANDOM.integers(0, 30, (4, 9))
    yield (
        "sun-colours",
        sun(numbers.astype(np.uint8), 9, 8, colours=colours.T.tobytes()),
        colours[numbers],
    )
    bits = RANDOM.integers(0, 2, (4, 13))
    yield "sun-bits", sun(bits_of(bits, 1), 13, 1), (255 - 255 * bits).astype(np.uint8)[..., None]
    two = colours[:2].T.tobytes()
    yield "sun-two-colours", sun(bits_of(bits, 1), 13, 1, colours=two), colours[bits]

    for kind in (np.uint8, np.uint16):
        for channels in (1, 2, 3, 4):
            made = RANDOM.integers(0, np.iinfo(kind).max + 1, (4, 11, channels)).astype(kind)
            made[1:3, 2:9] = made[1, 2]
            bits = 8 * made.itemsize
            yield f"write-sgi-{channels}-{bits}", sgi(made), made
            yield f"sgi-{channels}-{bits}-packed", sgi(made, True), made
    long = np.zeros((1, 400, 1), np.uint8)
    long[0, 200:] = np.arange(200)[:, None]
    yield "sgi-long", sgi(long, True), long
    yield "sgi-one-row", sgi(long, sides=1), long


def damaged():
    """Files with one thing wrong, or that use what is not supported, by name."""
    made = np.arange(12, dtype=np.uint8).reshape(2, 2, 3)
    planes = made.transpose(0, 2, 1)
    fine = pcx(planes, 2, 8)
    yield "empty", b""
    yield "pcx-cut-header", fine[:100]
    yield "pcx-no-width", pcx(planes, 0, 8)
    yield "pcx-narrow", pcx(planes, 3, 8)
    yield "pcx-past-limit", pcx(np.zeros((1001, 1, 1000), np.uint8), 1000, 8)[:200]
    yield "pcx-2-bits", pcx(planes[:, :1], 2, 2)
    yield "pcx-4-bytes", pcx(np.zeros((2, 4, 2), np.uint8), 2, 8)
    yield "pcx-no-palette", pcx(planes, 2, 1, version=3)
    yield "pcx-cut-plain", pcx(planes, 2, 8, packed=False)[:-1]
    yield "pcx-cut-runs", fine[:-1]
    yield "pcx-cut-count", fine[:-1] + b"\xc3"
    yield "pcx-few-bytes", pcx(np.zeros((900, 1, 1000), np.uint8), 1000, 8)[:400]
    fine = sun(made.reshape(2, -1), 2, 24)
    runs = sun(np.full((2, 600), 9, np.uint8), 200, 24, 2)
    yield "sun-start", fine[:4]
    yield "sun-cut-header", fine[:30]
    yield "sun-no-width", sun(made.reshape(2, -1), 0, 24)
    yield "sun-4-bits", sun(made.reshape(2, -1), 2, 4)
    yield "sun-kind-4", sun(made.reshape(2, -1), 2, 24, 4)
    yield "sun-raw-palette", sun(made.reshape(2, -1), 2, 24, colours=bytes(6), palette=2)
    yield "sun-lost-palette", sun(made.reshape(2, -1), 2, 24, colours=bytes(6), palette=0)
    yield "sun-odd-palette", sun(made.reshape(2, -1), 2, 24, colours=bytes(7))
    yield "sun-past-limit", sun(np.zeros((1001, 1), np.uint8), 1000, 8)[:64]
    yield "sun-lost-colour", sun(made[..., 0], 2, 8, colours=bytes(9))
    yield "sun-cut", fine[:-1]
    yield "sun-few-bytes", runs[:33]
    yield "sun-cut-run", runs[:-1]
    yield "sun-cut-count", runs[:-2]
    yield "sun-long-run", runs[:-2] + b"\xff\0"
    fine = sgi(made)
    runs = sgi(np.zeros((1, 200, 1), np.uint8), True)
    yield "sgi-cut-header", fine[:500]
    yield "sgi-storage-2", fine[:2] + b"\2" + fine[3:]
    yield "sgi-4-bytes", fine[:3] + b"\4" + fine[4:]
    yield "sgi-4-sides", fine[:5] + b"\4" + fine[6:]
    yield "sgi-palette", fine[:107] + b"\3" + fine[108:]
    yield "sgi-no-width", fine[:6] + b"\0\0" + fine[8:]
    yield "sgi-5-channels", fine[:11] + b"\5" + fine[12:]
    yield "sgi-past-limit", fine[:6] + b"\7\xd0\7\xd0" + fine[10:]
    yield "sgi-cut", fine[:-1]
    yield "sgi-cut-tables", runs[:519]
    yield "sgi-far-row", runs[:512] + b"\0\1\0\0" + runs[516:]
    yield "sgi-long-run", runs[:520] + b"\x7f\0\x7f\0\0"
    yield "sgi-short-row", runs[:520] + b"\x7f\0\0\0\0"
    yield "sgi-cut-copy", runs[:520] + b"\x7f\0\xc9\0\0"


def main():
    """Writes both lists, checking the first against Pillow."""
    seen = 0
    with open("raster.txt", "w") as out:
        for name, data, picture in good():
            crc = zlib.crc32(np.ascontiguousarray(picture).tobytes())
            print(name, data.hex(), *picture.shape, 8 * picture.itemsize, crc, file=out)
            mode = {1: "L", 2: "LA", 3: "RGB", 4: "RGBA"}[picture.shape[2]]
            try:
                found = np.asarray(Image.open(io.BytesIO(data)).convert(mode))
            except (OSError, ValueError, SyntaxError) as error:
                print(f"{name}: Pillow says {str(error)[:60]}")
                continue
            same = np.array_equal(found.reshape(picture.shape), picture)
            seen += same
            if not same:
                print(f"{name}: Pillow differs")
    print(f"{seen} pictures are the same in Pillow")
    with open("raster_damaged.txt", "w") as out:
        for name, data in damaged():
            print(name, data.hex() or "-", file=out)


if __name__ == "__main__":
    main()

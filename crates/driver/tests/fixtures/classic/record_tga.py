"""Writes `tga.txt` and `tga_damaged.txt`, the files that `tga.byn` reads (roadmap 4.8.19.3).

Every file is built here from Truevision's specification, and the picture noted beside it is the one
it was built from. The script also prints where Pillow sees another picture or cannot read the file.
Needs NumPy and Pillow: `python3 record_tga.py`.
"""

import io
import struct
import zlib

import numpy as np
from PIL import Image

RANDOM = np.random.default_rng(21)


def file(
    kind,
    width,
    height,
    bits,
    body,
    *,
    about=0,
    note=b"",
    palette=b"",
    first=0,
    colours=0,
    colour_bits=0,
    tail=b"",
):
    """A whole file with the pixels `body`; `about` is the byte that holds the alpha bits and the
    order of the rows."""
    head = struct.pack(
        "<BBBHHBHHHHBB",
        len(note),
        int(colours > 0),
        kind,
        first,
        colours,
        colour_bits,
        0,
        0,
        width,
        height,
        bits,
        about,
    )
    return head + note + palette + body + tail


def notes(before, alpha):
    """The end of a file of version 2 whose first `before` bytes are done: notes of 495 bytes with
    the meaning of `alpha`, and the footer."""
    area = struct.pack("<H", 495).ljust(494, b"\0") + bytes([alpha])
    return area + struct.pack("<II", before, 0) + b"TRUEVISION-XFILE.\0"


def stored(picture):
    """The bytes of `picture`, the lowest row first and blue before red."""
    order = {1: [0], 2: [0, 1], 3: [2, 1, 0], 4: [2, 1, 0, 3]}[picture.shape[2]]
    return picture[::-1][..., order].tobytes()


def packed(body, step, width=None):
    """`body`, pixels of `step` bytes, run-length encoded: in rows of `width`, or all as one."""
    out = b""
    size = len(body) if width is None else width * step
    for start in range(0, len(body), size):
        line = body[start : start + size]
        pixels = [line[i : i + step] for i in range(0, len(line), step)]
        at = 0
        least = 3 if step == 1 else 2

        def run(place):
            count = 1
            while (
                count < 128
                and place + count < len(pixels)
                and pixels[place + count] == pixels[place]
            ):
                count += 1
            return count

        while at < len(pixels):
            count = run(at)
            if count >= least:
                out += bytes([127 + count]) + pixels[at]
            else:
                count = 1
                while count < 128 and at + count < len(pixels) and run(at + count) < least:
                    count += 1
                out += bytes([count - 1]) + b"".join(pixels[at : at + count])
            at += count
    return out


def good():
    """Each file that must be read, by name, with its picture."""
    for channels in (1, 2, 3, 4):
        kind, bits = (3 if channels < 3 else 2), 8 * channels
        about = 0 if channels % 2 else 8
        picture = RANDOM.integers(0, 256, (5, 7, channels)).astype(np.uint8)
        picture[1, 2:6] = picture[1, 2]
        picture[2:4] = 9
        body = stored(picture)
        yield f"write-{channels}", file(kind, 7, 5, bits, body, about=about), picture
        runs = packed(body, channels, 7)
        yield f"write-packed-{channels}", file(kind + 8, 7, 5, bits, runs, about=about), picture
        yield (
            f"runs-over-rows-{channels}",
            file(kind + 8, 7, 5, bits, packed(body, channels), about=about),
            picture,
        )
        yield f"down-{channels}", file(kind, 7, 5, bits, body, about=about + 32), picture[::-1]
        yield (
            f"mirrored-{channels}",
            file(kind, 7, 5, bits, body, about=about + 16),
            picture[:, ::-1],
        )
        yield f"note-{channels}", file(kind, 7, 5, bits, body, about=about, note=b"a note"), picture
        spare = file(
            kind, 7, 5, bits, body, about=about, palette=bytes(6), colours=2, colour_bits=24
        )
        yield f"spare-palette-{channels}", spare, picture
        if channels % 2:
            continue
        yield f"no-alpha-said-{channels}", file(kind, 7, 5, bits, body), picture[..., :-1]
        whole = file(kind, 7, 5, bits, body, about=8)
        for alpha in range(5):
            shown = picture[..., :-1] if alpha < 2 else picture
            if alpha == 4:
                part = picture[..., -1:].astype(int)
                colour = (picture[..., :-1].astype(int) * 255 + part // 2) // np.maximum(part, 1)
                colour = np.where(part == 0, picture[..., :-1], np.minimum(colour, 255))
                shown = np.concatenate([colour, part], axis=2).astype(np.uint8)
            yield f"alpha-{alpha}-{channels}", whole + notes(len(whole), alpha), shown
        yield f"no-notes-{channels}", whole + bytes(8) + b"TRUEVISION-XFILE.\0", picture

    fives = RANDOM.integers(0, 32, (4, 6, 3))
    spare = RANDOM.integers(0, 2, (4, 6))
    numbers = fives[..., 0] << 10 | fives[..., 1] << 5 | fives[..., 2] | spare << 15
    shown = np.floor(fives * 255 / 31 + 0.5).astype(np.uint8)
    body = numbers[::-1].astype("<u2").tobytes()
    yield "fives-15", file(2, 6, 4, 15, body), shown
    yield "fives-16", file(2, 6, 4, 16, body, about=1), shown
    yield "fives-packed", file(10, 6, 4, 16, packed(body, 2, 6)), shown
    whole = file(2, 6, 4, 16, body, about=1)
    both = np.dstack([shown, 255 * spare]).astype(np.uint8)
    yield "fives-alpha", whole + notes(len(whole), 3), both

    for bits in (15, 16, 24, 32):
        colours = RANDOM.integers(0, 256, (40, 4)).astype(np.uint8)
        table = colours[:, [2, 1, 0, 3][: max(bits // 8, 3)]].tobytes()
        look = colours[:, :3] if bits == 24 else colours
        if bits < 24:
            fives = RANDOM.integers(0, 32, (40, 3))
            table = (fives[:, 0] << 10 | fives[:, 1] << 5 | fives[:, 2]).astype("<u2").tobytes()
            look = np.floor(fives * 255 / 31 + 0.5).astype(np.uint8)
        pixels = RANDOM.integers(0, 40, (3, 5))
        about = 8 if bits == 32 else 0
        size = {"palette": table, "colours": 40, "colour_bits": bits, "about": about}
        body = pixels[::-1].astype(np.uint8).tobytes()
        yield f"palette-{bits}", file(1, 5, 3, 8, body, **size), look[pixels]
        yield f"palette-packed-{bits}", file(9, 5, 3, 8, packed(body, 1, 5), **size), look[pixels]
        body = (pixels[::-1] + 300).astype("<u2").tobytes()
        yield f"palette-far-{bits}", file(1, 5, 3, 16, body, first=300, **size), look[pixels]


def damaged():
    """Files with one thing wrong, or that use what is not supported, by name."""
    fine = file(2, 2, 2, 24, bytes(12))
    yield "empty", b""
    yield "cut-header", fine[:17]
    yield "kind-0", file(0, 2, 2, 24, bytes(12))
    yield "kind-32", file(32, 2, 2, 24, bytes(12))
    yield "png", b"\x89PNG\r\n\x1a\n" + bytes(40)
    yield "strange-palette", fine[:1] + b"\2" + fine[2:]
    yield "zero-width", file(2, 0, 2, 24, bytes(12))
    yield "zero-height", file(2, 2, 0, 24, bytes(12))
    yield "past-limit", file(2, 2000, 2000, 24, bytes(12))
    yield "bits-12", file(2, 2, 2, 12, bytes(12))
    yield "greys-24", file(3, 2, 2, 24, bytes(12))
    yield "palette-8", file(1, 2, 2, 8, bytes(12), palette=bytes(4), colours=4, colour_bits=8)
    yield "no-palette", file(1, 2, 2, 8, bytes(12))
    yield "interleaved", file(2, 2, 2, 24, bytes(12), about=64)
    yield "cut-note", fine[:0] + b"\xff" + fine[1:]
    yield "cut-palette", file(1, 2, 2, 8, b"", palette=bytes(8), colours=4, colour_bits=24)
    yield "cut-pixels", fine[:-1]
    yield "few-packets", file(10, 1000, 1000, 24, bytes(1000))
    yield "cut-packet", file(10, 2, 2, 24, b"\x03" + bytes(11))
    yield "cut-between", file(10, 2, 2, 24, b"\x00" + bytes(3))
    yield "long-packet", file(10, 2, 2, 24, b"\x84" + bytes(3))
    yield "lost-colour", file(1, 2, 2, 8, b"\0\1\2\3", palette=bytes(9), colours=3, colour_bits=24)
    yield (
        "before-first",
        file(1, 2, 2, 8, b"\5\5\5\4", palette=bytes(9), colours=3, colour_bits=24, first=5),
    )


def main():
    """Writes both lists, checking the first against Pillow."""
    seen = 0
    with open("tga.txt", "w") as out:
        for name, data, picture in good():
            crc = zlib.crc32(np.ascontiguousarray(picture).tobytes())
            print(name, data.hex(), *picture.shape, 8, crc, file=out)
            mode = {1: "L", 2: "LA", 3: "RGB", 4: "RGBA"}[picture.shape[2]]
            try:
                opened = Image.open(io.BytesIO(data))
                found = np.asarray(opened.convert(mode)).reshape(picture.shape)
            except (OSError, ValueError, SyntaxError) as error:
                print(f"{name}: Pillow says {error}")
                continue
            most = abs(found.astype(int) - picture).max()
            seen += most == 0
            if most:
                print(f"{name}: Pillow, as {opened.mode}, differs by up to {most}")
    print(f"{seen} pictures are the same in Pillow")
    with open("tga_damaged.txt", "w") as out:
        for name, data in damaged():
            print(name, data.hex() or "-", file=out)


if __name__ == "__main__":
    main()

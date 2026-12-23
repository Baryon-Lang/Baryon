"""Writes `icons.txt` and `icons_damaged.txt`, the ICO, CUR, XPM and XBM files that `icons.byn`
reads (roadmap 4.8.19.5).

Every file is built here from its format's description, and the picture noted beside it is the one
it was built from. The script also prints where Pillow sees another picture or cannot read the file.
Needs NumPy and Pillow: `python3 record_icons.py`.
"""

import io
import struct
import zlib

import numpy as np
from PIL import Image

RANDOM = np.random.default_rng(24)
LETTERS = "".join(chr(code) for code in range(32, 127) if chr(code) not in '"\\?')
GREYS = np.repeat(np.arange(256, dtype=np.uint8)[:, None], 3, axis=1)


def packed(numbers, bits):
    """Rows of `numbers` of `bits` each, the lowest row first, each filled up to 4 bytes."""
    out = b""
    for line in numbers[::-1]:
        if bits < 8:
            text = "".join(f"{value:0{bits}b}" for value in line)
            text += "0" * (-len(text) % 8)
            row = bytes(int(text[i : i + 8], 2) for i in range(0, len(text), 8))
        else:
            row = b"".join(int(value).to_bytes(bits // 8, "little") for value in line)
        out += row + b"\0" * (-len(row) % 4)
    return out


def bitmap(numbers, bits, clear, colours=None, said=0, kind=0, masks=b"", tall=None):
    """One picture as a BMP file without its start, and the rows that say what is `clear`."""
    height, width = numbers.shape
    body = packed(numbers, bits) + (b"" if clear is None else packed(clear, 1))
    table = b"" if colours is None else b"".join(bytes((b, g, r, 0)) for r, g, b in colours)
    tall = 2 * height if tall is None else tall
    size = 0 if masks else len(body)
    head = struct.pack("<IiiHHIIiiII", 40, width, tall, 1, bits, kind, size, 0, 0, said, 0)
    return head + masks + table + body


def icon(pieces, sizes, kind=1, notes=None):
    """A file with these `pieces`."""
    out = struct.pack("<HHH", 0, kind, len(pieces))
    start = 6 + 16 * len(pieces)
    for i, (piece, (width, height)) in enumerate(zip(pieces, sizes)):
        first, second = notes[i] if notes else (1, struct.unpack("<H", piece[14:16])[0])
        out += struct.pack(
            "<BBBBHHII", width % 256, height % 256, 0, 0, first, second, len(piece), start
        )
        start += len(piece)
    return out + b"".join(pieces)


def numbers_of(picture):
    """The pixels of `picture` as numbers of 32 bits."""
    red, green, blue, alpha = (picture[..., i].astype(np.int64) for i in range(4))
    return alpha << 24 | red << 16 | green << 8 | blue


def png(picture, mode=None):
    """`picture` as a PNG file that Pillow writes."""
    out = io.BytesIO()
    Image.fromarray(picture, mode).save(out, "PNG")
    return out.getvalue()


def good_icons():
    """Each ICO and CUR file that must be read, by name, with its largest picture."""
    solid = np.full((9, 11, 1), 255, np.uint8)
    for bits in (1, 4, 8, 24):
        clear = RANDOM.integers(0, 2, (9, 11))
        alpha = (255 - 255 * clear).astype(np.uint8)[..., None]
        if bits == 24:
            colours = RANDOM.integers(0, 256, (9, 11, 3)).astype(np.uint8)
            whole = numbers_of(np.dstack([colours, 0 * solid]))
            piece = bitmap(whole, 24, clear)
        else:
            table = RANDOM.integers(0, 256, (1 << bits, 3)).astype(np.uint8)
            numbers = RANDOM.integers(0, 1 << bits, (9, 11))
            colours = table[numbers]
            piece = bitmap(numbers, bits, clear, table)
            if bits == 8:
                grey = bitmap(numbers, 8, clear, GREYS, 256)
                yield "ico-greys", icon([grey], [(11, 9)]), np.dstack([GREYS[numbers], alpha])
                few = bitmap(numbers % 5, 8, clear, table[:5], 5)
                yield (
                    "ico-5-colours",
                    icon([few], [(11, 9)]),
                    np.dstack([table[numbers % 5], alpha]),
                )
        yield f"ico-{bits}", icon([piece], [(11, 9)]), np.dstack([colours, alpha])
    picture = RANDOM.integers(0, 256, (9, 11, 4)).astype(np.uint8)
    picture[2:4, 3:7, 3] = 0
    clear = (picture[..., 3] == 0).astype(int)
    whole = bitmap(numbers_of(picture), 32, clear)
    yield "write-ico", icon([whole], [(11, 9)]), picture
    yield "write-cur", icon([whole], [(11, 9)], 2, [(10, 8)]), picture
    yield "ico-no-mask", icon([bitmap(numbers_of(picture), 32, None)], [(11, 9)]), picture
    none = picture.copy()
    none[..., 3] = 0
    shown = np.dstack([picture[..., :3], 255 - 255 * clear]).astype(np.uint8)
    yield "ico-alpha-0", icon([bitmap(numbers_of(none), 32, clear)], [(11, 9)]), shown
    fives = RANDOM.integers(0, 32, (9, 11, 3))
    numbers = fives[..., 0] << 10 | fives[..., 1] << 5 | fives[..., 2]
    shown = np.dstack([np.floor(fives * 255 / 31 + 0.5), 255 - 255 * clear]).astype(np.uint8)
    masks = struct.pack("<3I", 0x7C00, 0x3E0, 0x1F)
    yield "ico-16", icon([bitmap(numbers, 16, clear)], [(11, 9)]), shown
    yield "ico-masks", icon([bitmap(numbers, 16, clear, kind=3, masks=masks)], [(11, 9)]), shown

    small = np.full((3, 3, 4), 7, np.uint8)
    pieces = [bitmap(numbers_of(small), 32, np.zeros((3, 3), int)), whole]
    yield "write-ico-two", icon(pieces, [(3, 3), (11, 9)]), picture
    yield "write-cur-two", icon(pieces, [(3, 3), (11, 9)], 2, [(1, 2), (3, 4)]), picture
    yield "ico-most-bits", icon([bitmap(numbers, 16, clear), whole], [(11, 9)] * 2), picture
    yield "ico-png", icon([png(picture)], [(11, 9)]), picture
    yield (
        "ico-png-rgb",
        icon([png(picture[..., :3])], [(11, 9)]),
        np.dstack([picture[..., :3], solid]),
    )
    deep = RANDOM.integers(0, 65536, (9, 11)).astype(np.uint16)
    grey = np.floor(deep / 257 + 0.5).astype(np.uint8)
    yield "ico-png-16", icon([png(deep)], [(11, 9)]), np.dstack([grey, grey, grey, solid])


def xpm(numbers, lines, letters=1, name="image"):
    """An XPM file with the lines of its colours, which are named by their number."""
    height, width = numbers.shape

    def spelled(number):
        return "".join(LETTERS[number // 92**i % 92] for i in range(letters))

    strings = [f"{width} {height} {len(lines)} {letters}"]
    strings += [f"{spelled(i)} {line}" for i, line in enumerate(lines)]
    strings += ["".join(spelled(int(value)) for value in row) for row in numbers]
    body = ",\n".join(f'"{string}"' for string in strings)
    return f"/* XPM */\nstatic char *{name}[] = {{\n{body}\n}};\n".encode()


def in_order(numbers):
    """`numbers` with new ones given in the order they come."""
    known = {}
    return np.array(
        [[known.setdefault(value, len(known)) for value in row] for row in numbers.tolist()]
    )


def good_xpm():
    """Each XPM file that must be read, by name, with its picture."""
    colours = RANDOM.integers(0, 256, (120, 3)).astype(np.uint8)
    lines = [f"c #{r:02x}{g:02x}{b:02x}" for r, g, b in colours]
    numbers = in_order(RANDOM.integers(0, 6, (7, 8)))
    count = numbers.max() + 1
    yield "write-xpm", xpm(numbers, lines[:count]), colours[numbers]
    clear = [*lines[: count - 1], "c None"]
    table = np.vstack([np.column_stack([colours[: count - 1], np.full(count - 1, 255)]), [[0] * 4]])
    yield "write-xpm-clear", xpm(numbers, clear), table.astype(np.uint8)[numbers]
    many = in_order(RANDOM.permutation(120).reshape(10, 12))
    yield "write-xpm-letters", xpm(many, lines, 2), colours[many]
    names = [
        ("c red", 255, 0, 0),
        ("c Navy Blue", 0, 0, 128),
        ("c green", 0, 255, 0),
        ("c gray", 190, 190, 190),
        ("c maroon", 176, 48, 96),
        ("c purple", 160, 32, 240),
        ("c gray50", 128, 128, 128),
        ("c Grey100", 255, 255, 255),
        ("c #f80", 255, 136, 0),
        ("c #123456789abc", 0x12, 0x56, 0x9A),
        ("c #fedcba987", 0xFE, 0xCB, 0x98),
        ("s border m white c blue", 0, 0, 255),
        ("m black g gray0 g4 white", 0, 0, 0),
        ("m\twhite", 255, 255, 255),
        ("c blue s edge", 0, 0, 255),
        ("g4 #111 m white", 17, 17, 17),
    ]
    table = np.array([name[1:] for name in names], np.uint8)
    order = np.arange(16).reshape(4, 4)
    yield "xpm-names", xpm(order, [name[0] for name in names]), table[order]
    text = b'/* XPM */ /* "no" */ static char*a[]={/*/ 9 */"2 1 2 1 0 0 XPMEXT"/* "x" */,"/ c red",'
    text += b'"* c blue","/*","XPMEXT note","XPMENDEXT"};'
    yield "xpm-comments", text, np.array([[[255, 0, 0], [0, 0, 255]]], np.uint8)


def xbm(bits, *, wide=False, head="", static="static unsigned char", number="0x{:02x}"):
    """An XBM file with these `bits`, 1 for black."""
    height, width = bits.shape
    each = 16 if wide else 8
    values = []
    for row in bits:
        for start in range(0, width, each):
            values.append(
                number.format(sum(int(bit) << i for i, bit in enumerate(row[start : start + each])))
            )
    lines = [", ".join(values[i : i + 12]) for i in range(0, len(values), 12)]
    text = f"{head}#define image_width {width}\n#define image_height {height}\n"
    return (text + f"{static} image_bits[] = {{\n    " + ",\n    ".join(lines) + "\n};\n").encode()


def good_xbm():
    """Each XBM file that must be read, by name, with its picture."""
    for width in (1, 8, 13, 100):
        bits = RANDOM.integers(0, 2, (5, width))
        shown = (255 - 255 * bits).astype(np.uint8)[..., None]
        yield f"write-xbm-{width}", xbm(bits), shown
        yield f"xbm-{width}-words", xbm(bits, wide=True, static="static short"), shown
    yield "xbm-decimal", xbm(bits, number="{}"), shown
    yield "xbm-capitals", xbm(bits, number="0X{:X}"), shown
    head = "/* made by hand */\n"
    yield "xbm-comment", xbm(bits, head=head), shown
    hot = xbm(bits).replace(b"static", b"#define image_x_hot 3\n#define image_y_hot 2\nstatic")
    yield "xbm-hot", hot, shown


def damaged():
    """Files with one thing wrong, or that use what is not supported, by name."""
    zero = np.zeros((2, 2), int)
    piece = bitmap(zero, 32, zero)
    fine = icon([piece], [(2, 2)])
    yield "empty", b""
    yield "ico-none", b"\0\0\1\0\0\0"
    yield "ico-cut-list", fine[:20]
    yield "ico-far", fine[:18] + b"\xff\0\0\0" + fine[22:]
    yield "ico-in-list", fine[:18] + b"\7\0\0\0" + fine[22:]
    yield "ico-cut", fine[:-1]
    yield "ico-old-header", icon([b"\x0c" + piece[1:]], [(2, 2)])
    yield "ico-flat", icon([bitmap(zero, 32, zero, tall=1)], [(2, 2)])
    yield "ico-down", icon([bitmap(zero, 32, zero, tall=-4)], [(2, 2)])
    yield "ico-runs", icon([bitmap(zero, 8, zero, GREYS, kind=1)], [(2, 2)])
    yield "ico-short-mask", icon([bitmap(zero, 24, zero)[:-1]], [(2, 2)])
    yield "ico-short-rows", icon([bitmap(zero, 24, None)[:-1]], [(2, 2)])
    yield "ico-bits-3", icon([bitmap(zero, 32, zero)[:14] + b"\3" + piece[15:]], [(2, 2)])
    yield (
        "ico-past-limit",
        icon([piece[:4] + struct.pack("<ii", 2000, 4000) + piece[12:]], [(2, 2)]),
    )
    whole = png(np.zeros((2, 2, 3), np.uint8))
    yield "ico-cut-png", icon([whole[:40]], [(2, 2)])
    fine = xpm(zero, ["c red"]).decode()
    changes = [
        ("no-strings", '"', "'"),
        ("few-sizes", "2 2 1 1", "2 2 1"),
        ("word-size", "2 2 1 1", "2 x 1 1"),
        ("no-width", "2 2 1 1", "0 2 1 1"),
        ("8-letters", "2 2 1 1", "2 2 1 8"),
        ("past-limit", "2 2 1 1", "2000 2000 1 1"),
        ("cut", "2 2 1 1", "2 3 1 1"),
        ("wide", "2 2 1 1", "3 2 1 1"),
        ("empty-colour", "  c red", ""),
        ("no-key", "c red", "red"),
        ("strange-colour", "c red", "c reddish"),
        ("odd-digits", "c red", "c #12345"),
        ("not-digits", "c red", "c #12345x"),
        ("grey-101", "c red", "c gray101"),
        ("grey-word", "c red", "c grayish"),
        ("lost-colour", '"  "', '" x"'),
        ("escape", "c red", "c \\\\n"),
        ("open", '"\n}', "\n}"),
        ("no-value", "c red", "c"),
    ]
    for name, old, new in changes:
        assert old in fine, name
        yield f"xpm-{name}", fine.replace(old, new).encode()
    fine = xbm(zero).decode()
    changes = [
        ("no-pixels", "{", "("),
        ("no-height", "_height", "_tall"),
        ("no-width", "width 2", "width 0"),
        ("word-width", "width 2", "width two"),
        ("past-limit", "width 2", "width 2000000"),
        ("few", "height 2", "height 9"),
        ("cut", "0x00, 0x00", "0x00,        "),
        ("large", "0x00", "0x100"),
        ("words", "0x00", "zero"),
    ]
    for name, old, new in changes:
        assert old in fine, name
        yield f"xbm-{name}", fine.replace(old, new).encode()


def main():
    """Writes both lists, checking the first against Pillow."""
    seen = 0
    with open("icons.txt", "w") as out:
        for source in (good_icons, good_xpm, good_xbm):
            for name, data, picture in source():
                crc = zlib.crc32(np.ascontiguousarray(picture).tobytes())
                print(name, data.hex(), *picture.shape, 8, crc, file=out)
                mode = {1: "L", 3: "RGB", 4: "RGBA"}[picture.shape[2]]
                try:
                    found = np.asarray(Image.open(io.BytesIO(data)).convert(mode))
                except (OSError, ValueError, SyntaxError) as error:
                    print(f"{name}: Pillow says {str(error)[:60]}")
                    continue
                same = (
                    found.size == picture.size and (found.reshape(picture.shape) == picture).all()
                )
                seen += same
                if not same:
                    print(f"{name}: Pillow differs")
    print(f"{seen} pictures are the same in Pillow")
    with open("icons_damaged.txt", "w") as out:
        for name, data in damaged():
            print(name, data.hex() or "-", file=out)


if __name__ == "__main__":
    main()

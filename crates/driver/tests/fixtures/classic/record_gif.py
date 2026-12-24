"""Writes `gif.txt` and `gif_damaged.txt`, the GIF files that `gif.byn` reads (roadmap 4.8.19.8).

Every file is built here from CompuServe's description of GIF89a. The picture noted beside it is
what is seen when the last picture of the file has its turn, worked out by NumPy from what went in.
Needs NumPy: `python3 record_gif.py`.
"""

import struct
import zlib

import numpy as np

RANDOM = np.random.default_rng(41)

KEPT, WIPED, TAKEN_BACK = 1, 2, 3


def packed(indexes, smallest, starts_over=True):
    """`indexes` as LZW codes in blocks. A full table starts over, or goes on as it is."""
    bits, count, out = 0, 0, bytearray()

    def put(code, width):
        nonlocal bits, count
        bits |= code << count
        count += width
        while count >= 8:
            out.append(bits & 255)
            bits >>= 8
            count -= 8

    first = 1 << smallest
    table = {(i,): i for i in range(first)}
    width, run = smallest + 1, ()
    put(first, width)
    for index in indexes.ravel().tolist():
        if (*run, index) in table:
            run = (*run, index)
            continue
        put(table[run], width)
        if len(table) + 2 < 4096:
            table[(*run, index)] = len(table) + 2
            if len(table) + 1 == 1 << width and width < 12:
                width += 1
        elif starts_over:
            put(first, width)
            table = {(i,): i for i in range(first)}
            width = smallest + 1
        run = (index,)
    put(table[run], width)
    if len(table) + 2 == 1 << width and width < 12:
        width += 1
    put(first + 1, width)
    put(0, 7)
    blocks = [bytes(out[i : i + 255]) for i in range(0, len(out), 255)]
    return bytes([smallest]) + b"".join(bytes([len(b)]) + b for b in blocks) + b"\0"


def colours(count):
    """A table of random colours."""
    return RANDOM.integers(0, 256, (count, 3), np.uint8)


def flags_of(table):
    """The bits that tell of a `table`, whose length is a power of two; 0 for none."""
    return 0 if table is None else 128 | len(table).bit_length() - 2


def head(width, height, table=None, start=b"GIF89a"):
    """What comes before the first picture, with a `table` for all of them."""
    size = struct.pack("<2H3B", width, height, flags_of(table) | 0x70, 0, 0)
    return start + size + (b"" if table is None else table.tobytes())


def part(indexes, place=(0, 0), table=None, clear=None, after=0, laced=False, **options):
    """One picture, whose upper left corner is at `place`, a column and a row."""
    height, width = indexes.shape
    out = b""
    if clear is not None or after:
        kind = after << 2 | (clear is not None)
        out = b"\x21\xf9\x04" + struct.pack("<BHBB", kind, 7, clear or 0, 0)
    if laced:
        indexes = np.concatenate([indexes[0::8], indexes[4::8], indexes[2::4], indexes[1::2]])
    out += b"\x2c" + struct.pack("<4HB", *place, width, height, flags_of(table) | laced << 6)
    bits = max(2, int(indexes.max()).bit_length())
    return out + (b"" if table is None else table.tobytes()) + packed(indexes, bits, **options)


def with_alpha(indexes, table, clear=None):
    """The colours of `indexes`, with alpha when an index is `clear`."""
    seen = table[indexes]
    if clear is None:
        return seen
    return np.dstack([seen, np.where(indexes == clear, 0, 255)]).astype(np.uint8)


def single():
    """Files with one picture, by name, with what is seen."""
    for count in (2, 4, 8, 16, 32, 64, 128, 256):
        table = colours(count)
        indexes = RANDOM.integers(0, count, (9, 13))
        yield f"colours-{count}", head(13, 9, table) + part(indexes) + b";", table[indexes]
    table = colours(16)
    for height in (1, 2, 3, 4, 5, 8, 9, 17):
        indexes = RANDOM.integers(0, 16, (height, 6))
        body = part(indexes, laced=True)
        yield f"interlaced-{height}", head(6, height, table) + body + b";", table[indexes]
    indexes = RANDOM.integers(0, 16, (9, 13))
    seen = table[indexes]
    yield "own-table", head(13, 9, colours(4)) + part(indexes, table=table) + b";", seen
    yield "87a", head(13, 9, table, b"GIF87a") + part(indexes) + b";", seen
    yield "no-end", head(13, 9, table) + part(indexes), seen
    yield "strange-end", head(13, 9, table) + part(indexes) + b"\0" * 9, seen
    note = b"\x21\xfe\x03abc\x02de\0" + b"\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0"
    yield "notes", head(13, 9, table) + note + part(indexes) + note + b";", seen
    body = part(indexes, clear=3)
    yield "clear", head(13, 9, table) + body + b";", with_alpha(indexes, table, 3)
    yield "clear-past-table", head(13, 9, table) + part(indexes, clear=99) + b";", seen
    longer = np.concatenate([table[:4], np.zeros((12, 3), np.uint8)])
    yield "past-table", head(13, 9, table[:4]) + part(indexes) + b";", longer[indexes]
    flat = np.zeros((90, 130), int)
    yield "one-colour", head(130, 90, table) + part(flat) + b";", table[flat]
    # So many different strings that the table fills up.
    table, indexes = colours(256), RANDOM.integers(0, 256, (70, 90))
    for over in (True, False):
        body = part(indexes, starts_over=over)
        yield f"full-table-{over}", head(90, 70, table) + body + b";", table[indexes]
    for place in ((2, 1), (0, 5), (12, 8), (200, 3)):
        small = RANDOM.integers(0, 256, (4, 5))
        seen = np.zeros((9, 13, 4), np.uint8)
        lay(seen, small, place, table)
        name = f"at-{place[0]}-{place[1]}"
        yield name, head(13, 9, table) + part(small, place) + b";", seen


def lay(seen, indexes, place, table, clear=None):
    """Draws a picture over what is `seen`."""
    part_seen = seen[place[1] : place[1] + indexes.shape[0], place[0] : place[0] + indexes.shape[1]]
    indexes = indexes[: part_seen.shape[0], : part_seen.shape[1]]
    shown = np.ones(indexes.shape, bool) if clear is None else indexes != clear
    part_seen[shown] = with_alpha(indexes, table, 256)[shown]


def animated():
    """Files with several pictures, by name, with what is seen in the turn of the last."""
    for case in range(24):
        table, width, height = colours(8), 11, 7
        body, seen = head(width, height, table), np.zeros((height, width, 4), np.uint8)
        for i in range(4):
            is_whole = i == 0 and case % 2 == 0 or RANDOM.integers(0, 4) == 0
            left, top = (0, 0) if is_whole else RANDOM.integers(0, (5, 4)).tolist()
            right, bottom = (width, height) if is_whole else RANDOM.integers((6, 4), (14, 9))
            indexes = RANDOM.integers(0, 8, (bottom - top, right - left))
            clear = 2 if RANDOM.integers(0, 3) else None
            after = int(RANDOM.integers(0, 4))
            body += part(indexes, (left, top), None, clear, after)
            before = seen.copy()
            lay(seen, indexes, (left, top), table, clear)
            picture = seen.copy()
            # Only what fills the frame by itself has a palette, and then alpha if it is used.
            if is_whole and (clear is None or i == 0 or was_wiped):
                picture = with_alpha(indexes, table, clear)
            yield f"animated-{case}-{i}", body + b";", picture
            was_wiped = is_whole and after == WIPED
            if after == TAKEN_BACK:
                seen = before
            elif after == WIPED:
                seen[top:bottom, left:right] = 0


def damaged():
    """Files with one thing wrong, by name."""
    table, indexes = colours(4), RANDOM.integers(0, 4, (9, 13))
    fine = head(13, 9, table) + part(indexes) + b";"
    yield "empty", b""
    yield "not-gif", b"GIF80a" + fine[6:]
    yield "cut-header", fine[:12]
    yield "cut-table", fine[:20]
    yield "no-picture", head(13, 9, table) + b";"
    yield "cut-place", fine[:30]
    yield "no-size", head(0, 9, table) + part(indexes) + b";"
    yield "past-limit", head(2000, 2000, table) + part(indexes) + b";"
    large = bytearray(fine)
    large[30:34] = struct.pack("<2H", 2000, 2000)
    yield "large-picture", bytes(large)
    large[30:34] = bytes(4)
    yield "flat-picture", bytes(large)
    yield "no-table", head(13, 9) + part(indexes) + b";"
    for size in (0, 9):
        yield f"codes-{size}", fine[:35] + bytes([size]) + fine[36:]
    yield "cut-data", fine[:-9]
    yield "short-data", head(13, 9, table) + part(indexes)[:10] + part(indexes[:8])[10:] + b";"
    yield "strange-code", fine[:35] + b"\2\2\xfc\xff\0;"


def main():
    """Writes both lists."""
    with open("gif.txt", "w") as out:
        for files in (single(), animated()):
            for name, data, picture in files:
                crc = zlib.crc32(np.ascontiguousarray(picture).tobytes())
                print(name, data.hex(), *picture.shape, 8, crc, file=out)
    with open("gif_damaged.txt", "w") as out:
        for name, data in damaged():
            print(name, data.hex() or "-", file=out)


if __name__ == "__main__":
    main()

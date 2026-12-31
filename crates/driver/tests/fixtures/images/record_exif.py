"""Writes `exif_low.jpg` and `exif_high.jpg` for `exif.byn`: a small picture with a camera's notes,
the lowest byte of a number first in one file and the highest in the other, with a place and with a
small copy of the picture that has other colours. Run it here: `python3 record_exif.py`, with Pillow.
"""

import io
import struct

from PIL import Image


def notes(order):
    """The bytes of the notes, whose numbers `struct` packs in `order`, `<` or `>`."""
    small = io.BytesIO()
    Image.new("RGB", (16, 8), "#00ff00").save(small, "JPEG")
    copy = small.getvalue()

    def text(words):
        return 2, len(words) + 1, words.encode() + b"\0"

    def short(value):
        return 3, 1, struct.pack(order + "H", value)

    def long(value):
        return 4, 1, struct.pack(order + "I", value)

    def fractions(*pairs, kind=5):
        numbers = [number for pair in pairs for number in pair]
        form = order + ("i" if kind == 10 else "I") * len(numbers)
        return kind, len(pairs), struct.pack(form, *numbers)

    def listed(start, tags, after):
        """A list of notes at byte `start`, which the one at `after` follows, and its values."""
        end = start + 6 + 12 * len(tags)
        made, values = struct.pack(order + "H", len(tags)), b""
        for tag, (kind, count, data) in tags:
            made += struct.pack(order + "HHI", tag, kind, count)
            if len(data) <= 4:
                made += data.ljust(4, b"\0")
            else:
                made += struct.pack(order + "I", end + len(values))
                values += data + bytes(len(data) % 2)
        return made + struct.pack(order + "I", after) + values

    def first(more, place, second):
        return listed(8, [
            (0x010F, text("Baryon Optics")), (0x0110, text("B1")), (0x0112, short(6)),
            (0x0132, text("2026:12:25 18:30:00")), (0x8769, long(more)), (0x8825, long(place)),
        ], second)

    how = [
        (0x829A, fractions((10, 2500))), (0x829D, fractions((28, 10))), (0x8827, short(400)),
        (0x9000, (7, 4, b"0232")), (0x9003, text("2026:12:25 18:29:59")),
        (0x9204, fractions((-1, 3), kind=10)), (0x920A, fractions((50, 1))),
        (0x927C, (7, 6, b"secret")), (0xA002, long(24)), (0xA003, long(16)),
        (0xA434, text("50mm f/2")),
    ]
    where = [
        (1, text("N")), (2, fractions((48, 1), (51, 1), (2952, 100))), (3, text("E")),
        (4, fractions((2, 1), (17, 1), (4021, 100))), (6, fractions((35, 1))),
    ]
    more = 8 + len(first(0, 0, 0))
    place = more + len(listed(more, how, 0))
    second = place + len(listed(place, where, 0))
    thumbnail = [(0x0103, short(6)), (0x0201, long(0)), (0x0202, long(len(copy)))]
    at = second + len(listed(second, thumbnail, 0))
    thumbnail[1] = (0x0201, long(at))
    head = (b"II" if order == "<" else b"MM") + struct.pack(order + "HI", 42, 8)
    made = head + first(more, place, second) + listed(more, how, 0) + listed(place, where, 0)
    return made + listed(second, thumbnail, 0) + copy


picture = Image.new("RGB", (24, 16), "#ff8000")
picture.paste("#0000ff", (0, 0, 8, 8))
for name, order in [("low", "<"), ("high", ">")]:
    picture.save(f"exif_{name}.jpg", exif=b"Exif\0\0" + notes(order))

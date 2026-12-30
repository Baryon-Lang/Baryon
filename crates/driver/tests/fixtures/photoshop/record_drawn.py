"""Writes the files in `drawn/`: small Photoshop files that say how something is drawn, and do not
hold its pixels. `drawn.byn` opens them. No program saved any of them: each is put together here
from the parts that Adobe's "Photoshop File Formats Specification" lists, with one wrong or
unusual thing in it.

    python3 record_drawn.py

It needs nothing but Python 3.
"""

import struct
from pathlib import Path

FOLDER = Path(__file__).parent / "drawn"
CODE = "a" * 36  # the letters by which a layer names a pattern


def number(size: int, *values: int) -> bytes:
    """Whole numbers of `size` bytes, the highest byte first."""
    return b"".join((value % 256**size).to_bytes(size, "big") for value in values)


def wide(text: str) -> bytes:
    """A text in UTF-16 with its length first."""
    data = text.encode("utf-16-be")
    return number(4, len(data) // 2) + data


def key(name: str) -> bytes:
    """A key of a descriptor. One of four letters has no length."""
    return number(4, 0 if len(name) == 4 else len(name)) + name.encode()


def tree(kind: str, items: list[tuple[str, bytes]]) -> bytes:
    """A descriptor of a `kind`."""
    held = b"".join(key(name) + value for name, value in items)
    return wide("") + key(kind) + number(4, len(items)) + held


def child(kind: str, items: list[tuple[str, bytes]]) -> bytes:
    """A descriptor inside another."""
    return b"Objc" + tree(kind, items)


def listed(items: list[bytes]) -> bytes:
    """A list of values."""
    return b"VlLs" + number(4, len(items)) + b"".join(items)


def double(value: float) -> bytes:
    """A float of 64 bits."""
    return b"doub" + struct.pack(">d", value)


def choice(kind: str, name: str) -> bytes:
    """One of the names of a `kind`."""
    return b"enum" + key(kind) + key(name)


def block(name: str, data: bytes) -> bytes:
    """A block of settings."""
    return b"8BIM" + name.encode() + number(4, len(data)) + data + b"\0" * (len(data) % 2)


def layer(blocks: bytes, side: int = 0, mask: bytes = b"", at: int = 0) -> tuple[bytes, bytes]:
    """The record and the pixels of a layer of `side` by `side` pixels, `at` so many to the right
    and down, with one byte of a mask for each side of the box in `mask`."""
    ids = ([-1, 0, 1, 2] if side else []) + ([-2] if mask else [])
    planes = [number(2, 0) + bytes([90]) * side * side for _ in range(4 if side else 0)]
    if mask:
        planes.append(number(2, 0) + bytes([90]) * 16)
    look = b"8BIMnorm" + bytes([255, 0, 0, 0])
    more = number(4, len(mask)) + mask + number(4, 0) + b"\1L\0\0" + blocks
    record = number(4, at, at, at + side, at + side) + number(2, len(ids))
    for name, plane in zip(ids, planes):
        record += number(2, name) + number(4, len(plane))
    return record + look + number(4, len(more)) + more, b"".join(planes)


def write(name: str, layers: list[tuple[bytes, bytes]], side: int, behind: bytes = b"") -> None:
    """The file `name` with `layers`, a picture of `side` by `side` pixels, and the blocks `behind`
    the layers. The flat picture has no pixels, for nothing reads it."""
    held = number(2, len(layers)) + b"".join(first for first, _ in layers)
    held += b"".join(second for _, second in layers)
    held += b"\0" * (len(held) % 2)
    held = number(4, len(held)) + held + number(4, 0) + behind
    head = b"8BPS" + number(2, 1, 0, 0, 0, 3) + number(4, side, side) + number(2, 8, 3)
    data = head + number(4, 0, 0, len(held)) + held + number(2, 0)
    (FOLDER / f"{name}.psd").write_bytes(data)


COLOR = child("RGBC", [("Rd  ", double(10.0)), ("Grn ", double(20.0)), ("Bl  ", double(250.0))])

BLACK = child("RGBC", [("Rd  ", double(0.0)), ("Grn ", double(0.0)), ("Bl  ", double(0.0))])


def gradient(stops: int, more: list[tuple[str, bytes]]) -> bytes:
    """The settings of a gradient with so many `stops`, from `COLOR` to black."""
    places = [b"long" + number(4, 4096 * i // max(stops - 1, 1)) for i in range(stops)]
    inks = [COLOR] * (stops - 1) + [BLACK] * (stops > 0)
    colors = [child("Clrt", [("Clr ", ink), ("Lctn", at)]) for ink, at in zip(inks, places)]
    clear = [child("TrnS", [("Opct", double(100.0)), ("Lctn", b"long" + number(4, 0))])]
    parts = [("GrdF", choice("GrdF", "CstS")), ("Clrs", listed(colors)), ("Trns", listed(clear))]
    kind = ("Type", choice("GrdT", "Lnr "))
    return tree("null", [("Grad", child("Grdn", parts)), kind] + more)


def pair(across: float, down: float) -> bytes:
    """How far something is moved."""
    return child("Pnt ", [("Hrzn", double(across)), ("Vrtc", double(down))])


def pattern(more: list[tuple[str, bytes]]) -> list[tuple[str, bytes]]:
    """The settings of a layer or an effect with the pattern of `tile`."""
    return [("Ptrn", child("Ptrn", [("Idnt", b"TEXT" + wide(CODE))]))] + more


def tile(high: int, across: int) -> bytes:
    """The block with one grey pattern, each row packed as runs."""
    row = bytes([129, 80]) * (across // 128)
    rows = number(2, *[len(row)] * high) + row * high
    channel = number(4, 1, len(rows) + 23, 8, 0, 0, high, across) + number(2, 8) + b"\1" + rows
    held = number(4, 0, 0, high, across, 24) + channel + number(4, *[0] * 25)
    data = number(4, 1, 1) + number(2, high, across) + wide("p") + b"\44" + CODE.encode()
    data += number(4, 3, len(held)) + held
    return block("Patt", number(4, len(data)) + data + b"\0" * (-len(data) % 4))


def fill(name: str, settings: bytes) -> tuple[bytes, bytes]:
    """A layer without pixels whose settings say what it shows."""
    return layer(block(name, number(4, 16) + settings))


def outline(count: int) -> bytes:
    """An outline of `count` shapes that each cover the picture."""
    unit = 1 << 24
    knots = [number(2, 1) + number(4, *[y, x] * 3) for x, y in [
        (0, 0), (unit, 0), (unit, unit), (0, unit)]]
    shape = number(2, 0, 4, 1, 1, 0) + bytes(16) + b"".join(knots)
    return block("vmsk", number(4, 3, 0) + shape * count)


def main() -> None:
    """Writes every file."""
    FOLDER.mkdir(exist_ok=True)
    plain = tree("null", [("Clr ", COLOR)])
    # Settings that no gradient and no pattern can have.
    write("gradient-without-stops", [fill("GdFl", gradient(0, []))], 4)
    write("gradient-far-away", [fill("GdFl", gradient(2, [("Ofst", pair(1e308, 0.0))]))], 4)
    write("gradient-too-long", [fill("GdFl", gradient(2, [("Scl ", double(1e300))]))], 4)
    for name, more in [
        ("of-no-size", [("Scl ", double(0.0))]), ("turned-by-a-switch", [("Scl ", b"bool\1")]),
        ("far-away", [("phase", pair(1e19, 0.0))]),
    ]:
        write(f"pattern-{name}", [fill("PtFl", tree("null", pattern(more)))], 4, tile(2, 128))
    write("too-far", [layer(b"", 4, at=-(1 << 31))], 4)
    # Kinds of values that are sound and rare.
    rare = [
        ("wide", b"comp" + number(8, -5)), ("kind", b"type" + wide("a") + key("null")),
        ("all", b"GlbC" + wide("") + key("everything")), ("Clr ", COLOR),
    ]
    write("sound-rare-kinds", [fill("SoCo", tree("null", rare))], 4)
    # A picture that is drawn in several strips.
    write("sound-large", [fill("GdFl", gradient(2, [("Angl", double(90.0))]))], 2200)
    # More to draw than so small a file can hold: each is a picture of a million pixels or more.
    side = 1000
    write("one-fill", [fill("SoCo", plain)], side)
    write("many-fills", [fill("SoCo", plain)] * 9, side)
    write("many-shapes", [layer(outline(60), 4)], side)
    soft = number(4, 0, 0, 4, 4) + bytes([255, 16, 2]) + struct.pack(">d", 1000.0) + bytes(9)
    write("many-soft-masks", [layer(b"", 4, soft)] * 3, side)
    hard = number(4, 0, 0, 4, 4) + bytes([255, 0, 0, 0])
    write("many-masks", [layer(block("nvrt", b""), 0, hard)] * 9, side)
    edges = [("Top ", 0.0), ("Left", 0.0), ("Btom", 900.0), ("Rght", 900.0)]
    board = [("artboardRect", child("Rctn", [(name, double(at)) for name, at in edges])),
             ("artboardBackgroundType", b"long" + number(4, 1))]
    end = layer(block("lsct", number(4, 3)))
    start = layer(block("lsct", number(4, 1)) + block("artb", number(4, 16) + tree("a", board)))
    write("many-artboards", [end, layer(b"", 4, at=950), start] * 9, side)
    used = child("patternFill", [
        ("enab", b"bool\1"), ("Md  ", choice("BlnM", "Nrml")), ("Opct", double(100.0)),
    ] + pattern([]))
    shown = tree("null", [("patternFill", used)])
    write("many-patterns", [layer(block("lfx2", number(4, 0, 16) + shown), 4)] * 9, 4,
          tile(1000, 1024))
    twice = tree("null", [("patternFillMulti", listed([used] * 101))])
    write("many-effects", [layer(block("lfx2", number(4, 0, 16) + twice), 4)], 4, tile(2, 128))


if __name__ == "__main__":
    main()

"""Writes `dds.txt` and `dds_damaged.txt`, the DDS files that `dds.byn` reads (roadmap 4.8.19.6).

Every file is built here from Microsoft's description. The picture noted beside a file with plain
pixels or with blocks of BC1 to BC5 is worked out by the description's formulas, with fractions that
are rounded once. BC6H and BC7 are exact to the last bit in every reader, so there the picture is
what imagecodecs gives. Needs NumPy and imagecodecs: `python3 record_dds.py`.
"""

import struct
import zlib

import imagecodecs
import numpy as np

RANDOM = np.random.default_rng(33)

LETTERS, RGB, LUMINANCE, ALPHA, WITH_ALPHA = 4, 0x40, 0x20000, 2, 1


def file(body, width, height, flags, code=b"\0\0\0\0", bits=0, masks=(0, 0, 0, 0), second=b""):
    """A whole file with one picture."""
    head = struct.pack("<7I44x", 124, 0x1007, height, width, 0, 0, 0)
    kind = struct.pack("<2I4s5I", 32, flags, code, bits, *masks)
    return b"DDS " + head + kind + struct.pack("<5I", 0x1000, 0, 0, 0, 0) + second + body


def numbered(body, width, height, number, alpha=0):
    """A whole file whose layout is a `number` of Direct3D 10."""
    second = struct.pack("<5I", number, 3, 0, 1, alpha)
    return file(body, width, height, LETTERS, b"DX10", second=second)


def nearest(top, bottom):
    """`top` / `bottom` for whole numbers from 0, to the nearest, a half up."""
    return (2 * top + bottom) // (2 * bottom)


def colours(blocks, has_alpha):
    """The pixels of blocks of two colours, by block, pixel and channel."""
    ends = blocks[:, :4].copy().view("<u2").astype(int)
    index = blocks[:, 4:8].copy().view("<u4").astype(int)
    index = index >> (2 * np.arange(16)) & 3
    clear = has_alpha & (ends[:, :1] <= ends[:, 1:])
    out = np.zeros((len(blocks), 16, 4), int)
    for channel, (low, most) in enumerate(((11, 31), (5, 63), (0, 31))):
        one, two = (ends[:, i : i + 1] >> low & most for i in (0, 1))
        third = np.choose(index, [3 * one, 3 * two, 2 * one + two, one + 2 * two])
        half = np.choose(index, [2 * one, 2 * two, one + two, 0 * one])
        out[..., channel] = np.where(
            clear, nearest(half * 255, 2 * most), nearest(third * 255, 3 * most)
        )
    out[..., 3] = np.where(clear & (index == 3), 0, 255)
    return out


def line(blocks, is_signed=False):
    """The pixels of blocks of two numbers: 0 to 255, or -1 to 1 as float when `is_signed`."""
    ends = (blocks[:, :2].view("i1") if is_signed else blocks[:, :2]).astype(int)
    six = ends[:, :1] > ends[:, 1:]
    one, two = np.maximum(ends[:, :1], -127), np.maximum(ends[:, 1:], -127)
    text = np.zeros((len(blocks), 8), np.uint8)
    text[:, :6] = blocks[:, 2:]
    index = (text.view("<u8") >> (3 * np.arange(16, dtype=np.uint64)) & np.uint64(7)).astype(int)
    parts = np.where(six, 7, 5)
    far = np.where(index < 2, index * parts, index - 1)
    if is_signed:
        mixed = ((parts - far) * one + far * two) / (127 * parts)
        ends = (index - 6) * 2.0 - 1
    else:
        mixed = nearest((parts - far) * one + far * two, parts)
        ends = (index - 6) * 255
    return np.where(~six & (index > 5), ends, mixed)


def laid(pixels, width, height):
    """The picture of `width` by `height` in the `pixels` of its blocks."""
    down, across = (height + 3) // 4, (width + 3) // 4
    out = pixels.reshape(down, across, 4, 4, -1).swapaxes(1, 2)
    return out.reshape(4 * down, 4 * across, -1)[:height, :width]


def named(code):
    """A layout's four letters, or its number, as text."""
    return code.decode() if isinstance(code, bytes) else str(code)


def block_files():
    """Files with blocks of random bytes, by name."""
    width, height = 14, 11
    small = RANDOM.integers(0, 256, (12, 8), np.uint8)
    small[1, 2:4] = small[1, :2]
    large = RANDOM.integers(0, 256, (12, 16), np.uint8)
    straight, tall = colours(small, True), colours(large[:, 8:], False)
    four = large[:, :8].copy().view("<u8") >> (4 * np.arange(16, dtype=np.uint64)) & np.uint64(15)

    def made(code, blocks, pixels, dtype=np.uint8):
        picture = laid(pixels, width, height).astype(dtype)
        if isinstance(code, int):
            return numbered(blocks.tobytes(), width, height, code), picture
        return file(blocks.tobytes(), width, height, LETTERS, code), picture

    for code in (b"DXT1", b"BC1U", 70, 71, 72):
        yield f"bc1-{named(code)}", *made(code, small, straight)
    tall[..., 3] = four * 17
    for code in (b"DXT3", 74):
        yield f"bc2-{named(code)}", *made(code, large, tall)
    divided = tall.copy()
    part = np.maximum(tall[..., 3:], 1)
    light = np.minimum(nearest(tall[..., :3] * 255, part), 255)
    divided[..., :3] = np.where(tall[..., 3:] > 0, light, tall[..., :3])
    yield "bc2-DXT2", *made(b"DXT2", large, divided)
    body = large.tobytes()
    seen = laid(divided, width, height).astype(np.uint8)
    yield "bc2-multiplied", numbered(body, width, height, 74, 2), seen
    seen = laid(tall[..., :3], width, height).astype(np.uint8)
    yield "bc2-opaque", numbered(body, width, height, 75, 3), seen
    tall[..., 3] = line(large[:, :8])
    for code in (b"DXT5", 77):
        yield f"bc3-{named(code)}", *made(code, large, tall)
    for code in (b"ATI1", b"BC4U", 80):
        yield f"bc4-{named(code)}", *made(code, small, line(small))
    both = np.stack([line(large[:, :8]), line(large[:, 8:]), np.zeros_like(tall[..., 0])], -1)
    for code in (b"ATI2", b"BC5U", 83):
        yield f"bc5-{named(code)}", *made(code, large, both)
    small[2, :2], small[3, :2], small[4, :2] = (128, 129), (129, 128), (127, 128)
    signed = line(small, True)
    for code in (b"BC4S", 81):
        yield f"bc4-signed-{named(code)}", *made(code, small, signed, np.float32)
    red, green = line(large[:, :8], True), line(large[:, 8:], True)
    signed = np.stack([red, green, np.zeros_like(red)], -1)
    for code in (b"BC5S", 84):
        yield f"bc5-signed-{named(code)}", *made(code, large, signed, np.float32)
    for size in ((1, 1), (4, 4), (5, 3), (8, 9)):
        count = (size[0] + 3) // 4 * ((size[1] + 3) // 4)
        picture = laid(colours(small[:count], True), *size).astype(np.uint8)
        name = f"size-{size[0]}x{size[1]}"
        yield name, file(small[:count].tobytes(), *size, LETTERS, b"DXT1"), picture


def coded(count, modes):
    """Random blocks of BC6H or BC7 whose lowest bits are the `modes`, each with its number of
    bits, `count` of each."""
    blocks = RANDOM.integers(0, 256, (count * len(modes), 16), np.uint8)
    for i, (mode, bits) in enumerate(np.repeat(modes, count, 0)):
        blocks[i, 0] = blocks[i, 0] >> bits << bits | mode
    return blocks


def coded_files():
    """Files with blocks of BC6H and BC7, by name: every mode, and those that do not exist."""
    width = 96
    light = coded(24, [(0, 2), (1, 2)] + [(mode, 5) for mode in range(32) if mode % 4 > 1])
    for name, number, kind in (("unsigned", 95, 6), ("signed", 96, -6)):
        height = len(light) * 16 // width
        picture = imagecodecs.bcn_decode(light.tobytes(), kind, shape=(height, width, 3))
        yield f"bc6-{name}", numbered(light.tobytes(), width, height, number), picture
    plain = coded(48, [(1 << mode, mode + 1) for mode in range(8)] + [(0, 8)])
    height = len(plain) * 16 // width
    picture = imagecodecs.bcn_decode(plain.tobytes(), 7, shape=(height, width, 4))
    yield "bc7", numbered(plain.tobytes(), width, height, 98), picture
    # Every pattern, in the modes that have the most of them: 64 of two sets, 64 of three and
    # the 16 of the mode with three sets and colours of their own.
    sets = np.concatenate([coded(128, [(2, 2)]), coded(128, [(4, 3)]), coded(32, [(1, 1)])])
    sets[:128, 0] = 2 | (np.arange(128) % 64) << 2
    pattern = np.arange(128) % 64
    sets[128:256, 0] = 4 | (pattern & 31) << 3
    sets[128:256, 1] = sets[128:256, 1] & 254 | pattern >> 5
    sets[256:, 0] = 1 | np.arange(32) % 16 << 1 | sets[256:, 0] & 224
    height = len(sets) * 16 // width
    picture = imagecodecs.bcn_decode(sets.tobytes(), 7, shape=(height, width, 4))
    yield "bc7-patterns", numbered(sets.tobytes(), width, height, 97), picture


# Layouts with bits for each channel: a name, the number of Direct3D 10 or 0 for none, the bits of
# a pixel, and the masks of red, green, blue and alpha.
MASKED = [
    ("rgba8", 28, 32, (0xFF, 0xFF00, 0xFF0000, 0xFF000000)),
    ("bgra8", 87, 32, (0xFF0000, 0xFF00, 0xFF, 0xFF000000)),
    ("bgrx8", 88, 32, (0xFF0000, 0xFF00, 0xFF, 0)),
    ("bgr8", 0, 24, (0xFF0000, 0xFF00, 0xFF, 0)),
    ("rgb10", 24, 32, (0x3FF, 0xFFC00, 0x3FF00000, 0xC0000000)),
    ("rg8", 49, 16, (0xFF, 0xFF00, 0, 0)),
    ("rg16", 0, 32, (0xFFFF, 0xFFFF0000, 0, 0)),
    ("r8", 61, 8, (0xFF, 0, 0, 0)),
    ("a8", 65, 8, (0, 0, 0, 0xFF)),
    ("565", 85, 16, (0xF800, 0x7E0, 0x1F, 0)),
    ("5551", 86, 16, (0x7C00, 0x3E0, 0x1F, 0x8000)),
    ("4444", 115, 16, (0xF00, 0xF0, 0xF, 0xF000)),
    ("332", 0, 8, (0xE0, 0x1C, 0x3, 0)),
]


def spread(pixels, masks):
    """The channels that `masks` take from whole numbers, spread over 8 bits, or over 16 when one
    of them has more than 8: greys when red alone has a mask."""
    kept = masks[:1] if masks[1] | masks[2] == 0 else masks[:3]
    kept = [*kept, *([masks[3]] if masks[3] else [])]
    sizes = [mask // (mask & -mask) if mask else 1 for mask in kept]
    full = 255 if max(sizes) < 256 else 65535
    out = []
    for mask, most in zip(kept, sizes):
        value = (pixels & mask) // (mask & -mask) if mask else 0 * pixels
        out.append(nearest(value * full, most))
    return np.stack(out, -1).astype(np.uint8 if full == 255 else np.uint16)


def plain_files():
    """Files whose pixels are not in blocks, by name."""
    width, height = 7, 5
    for name, number, bits, masks in MASKED:
        stored = RANDOM.integers(0, 256, (height, width, bits // 8), np.uint8)
        pixels = sum(stored[..., i].astype(int) << (8 * i) for i in range(bits // 8))
        picture, body = spread(pixels, masks), stored.tobytes()
        flags = ALPHA if not any(masks[:3]) else RGB | (WITH_ALPHA if masks[3] else 0)
        yield f"{name}-masks", file(body, width, height, flags, bits=bits, masks=masks), picture
        if number:
            yield f"{name}-{number}", numbered(body, width, height, number), picture
    grey = RANDOM.integers(0, 256, (height, width, 2), np.uint8)
    body, masks = grey.tobytes(), (0xFF, 0, 0, 0xFF00)
    flags = LUMINANCE | WITH_ALPHA
    yield "grey-alpha", file(body, width, height, flags, bits=16, masks=masks), grey
    body, masks = grey[..., 0].tobytes(), (0xFF, 0, 0, 0)
    yield "grey", file(body, width, height, LUMINANCE, bits=8, masks=masks), grey[..., :1]
    # Letters that are a number of Direct3D 9, and numbers of Direct3D 10.
    for kind, layouts in (
        ("<u2", ((1, 0, 56), (2, 0, 35), (4, 36, 11))),
        ("<f2", ((1, 111, 54), (2, 112, 34), (4, 113, 10))),
        ("<f4", ((1, 114, 41), (2, 115, 16), (3, 0, 6), (4, 116, 2))),
    ):
        for samples, code, number in layouts:
            shape = (height, width, samples)
            if kind == "<u2":
                held = RANDOM.integers(0, 65536, shape).astype(kind)
            else:
                held = RANDOM.normal(0, 3, shape).astype(kind)
                held[0, :4, 0] = 0, np.inf, 6e-8, -2e-5
            picture = held.astype(np.uint16 if kind == "<u2" else np.float32)
            if samples == 2:
                picture = np.concatenate([picture, np.zeros_like(picture[..., :1])], -1)
            body = held.tobytes()
            if code:
                letters = struct.pack("<I", code)
                yield f"code-{code}", file(body, width, height, LETTERS, letters), picture
            yield f"whole-{number}", numbered(body, width, height, number), picture
    # Smaller copies after the picture are left alone.
    body = grey[..., 0].tobytes()
    yield "with-copies", numbered(body + bytes(9), width, height, 61), grey[..., :1]


def damaged():
    """Files with one thing wrong, or that use what is not supported, by name."""
    body = RANDOM.integers(0, 256, 64, np.uint8).tobytes()
    fine = file(body, 4, 4, RGB, bits=32, masks=MASKED[0][3])
    yield "empty", b""
    yield "not-dds", b"DDX " + fine[4:]
    yield "cut-header", fine[:127]
    yield "header-size", fine[:4] + b"\x7b" + fine[5:]
    yield "layout-size", fine[:76] + b"\x1f" + fine[77:]
    yield "cut-second", numbered(b"", 4, 4, 28)[:147]
    yield "no-width", file(body, 0, 4, RGB, bits=32, masks=MASKED[0][3])
    yield "no-height", file(body, 4, 0, RGB, bits=32, masks=MASKED[0][3])
    yield "past-limit", file(body, 2000, 2000, RGB, bits=32, masks=MASKED[0][3])
    yield "huge", file(body, 2**32 - 1, 2**32 - 1, LETTERS, b"DXT1")
    yield "cut-pixels", fine[:-1]
    yield "cut-blocks", file(body[:15], 5, 4, LETTERS, b"DXT1")
    yield "cut-floats", numbered(body, 2, 3, 2)
    yield "no-layout", file(body, 4, 4, 0)
    yield "odd-bits", file(body, 4, 4, RGB, bits=12, masks=MASKED[0][3])
    yield "no-bits", file(body, 4, 4, RGB, bits=0, masks=MASKED[0][3])
    yield "wide-mask", file(body, 4, 4, RGB, bits=16, masks=(0xFF0000, 0xFF00, 0xFF, 0))
    yield "shared-mask", file(body, 4, 4, RGB, bits=16, masks=(0xFF, 0x1FF, 0, 0))
    yield "gap-mask", file(body, 4, 4, RGB, bits=16, masks=(0xF0F, 0, 0, 0))
    yield "no-mask", file(body, 4, 4, RGB, bits=16)
    yield "long-mask", file(body, 4, 4, RGB, bits=32, masks=(0x1FFFF, 0, 0, 0))
    yield "strange-letters", file(body, 4, 4, LETTERS, b"UYVY")
    yield "strange-code", file(body, 4, 4, LETTERS, struct.pack("<I", 63))
    yield "strange-number", numbered(body, 4, 4, 67)


def main():
    """Writes both lists."""
    with open("dds.txt", "w") as out:
        for files in (block_files(), coded_files(), plain_files()):
            for name, data, picture in files:
                if picture.dtype == np.float16:
                    picture = picture.astype(np.float32)
                picture = np.ascontiguousarray(picture)
                crc = zlib.crc32(picture.tobytes())
                print(name, data.hex(), *picture.shape, 8 * picture.itemsize, crc, file=out)
    with open("dds_damaged.txt", "w") as out:
        for name, data in damaged():
            print(name, data.hex() or "-", file=out)


if __name__ == "__main__":
    main()

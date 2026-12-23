"""Writes `hdr.txt` and `hdr_damaged.txt`, the Radiance HDR files that `hdr.byn` reads (roadmap
4.8.19.6).

Every file is built here from the format's description, and the picture noted beside it is worked
out from the bytes of its pixels by NumPy. Needs NumPy: `python3 record_hdr.py`.
"""

import zlib

import numpy as np

RANDOM = np.random.default_rng(25)


def shown(pixels):
    """The light that `pixels` of four bytes stand for."""
    power = np.ldexp(1.0, pixels[..., 3].astype(int) - 136)[..., None]
    light = (pixels[..., :3] + 0.5) * power
    return np.where(pixels[..., 3:] == 0, 0, light).astype(np.float32)


def runs(line):
    """One channel of a line, run-length encoded with runs of four and more."""
    out, at = b"", 0

    def run(place):
        count = 1
        while count < 127 and place + count < len(line) and line[place + count] == line[place]:
            count += 1
        return count

    while at < len(line):
        count = run(at)
        if count >= 4:
            out += bytes([128 + count, line[at]])
        else:
            count = 0
            while count < 128 and at + count < len(line) and run(at + count) < 4:
                count += 1
            out += bytes([count]) + line[at : at + count].tobytes()
        at += count
    return out


def packed(pixels):
    """The lines of `pixels`, each of the four bytes run-length encoded on its own."""
    start = b"\2\2" + pixels.shape[1].to_bytes(2, "big")
    return b"".join(start + b"".join(runs(line[:, i]) for i in range(4)) for line in pixels)


def repeated(pixels):
    """The lines of `pixels` with repeats of the pixel before."""
    out = b""
    for line in pixels:
        at = 0
        while at < len(line):
            out += line[at].tobytes()
            count = 1
            while at + count < len(line) and (line[at + count] == line[at]).all():
                count += 1
            more = count - 1
            while more:
                out += b"\1\1\1" + bytes([more % 256])
                more //= 256
            at += count
    return out


def file(body, size, lines="FORMAT=32-bit_rle_rgbe\n", start="#?RADIANCE\n"):
    """A whole file whose size line is `size`."""
    return f"{start}{lines}\n{size}\n".encode() + body


def pixels_of(height, width):
    """Random pixels, the strongest channel 128 or more, with runs and black in them."""
    made = RANDOM.integers(0, 256, (height, width, 4)).astype(np.uint8)
    strong = RANDOM.integers(0, 3, (height, width))
    rows, columns = np.indices((height, width))
    made[rows, columns, strong] |= 128
    made[..., 3] = RANDOM.integers(100, 160, (height, width))
    made[0, width // 3 :] = made[0, width // 3]
    made[-1, : width // 2] = 0
    return made


def good():
    """Each file that must be read, by name, with its picture."""
    for width in (1, 7, 8, 9, 300):
        pixels = pixels_of(3, width)
        size = f"-Y 3 +X {width}"
        body = packed(pixels) if width >= 8 else pixels.tobytes()
        yield f"write-{width}", file(body, size), shown(pixels)
        yield f"flat-{width}", file(pixels.tobytes(), size), shown(pixels)
        yield f"repeats-{width}", file(repeated(pixels), size), shown(pixels)
    pixels = pixels_of(1, 700)
    pixels[0, 1:] = pixels[0, 1]
    yield "repeats-long", file(repeated(pixels), "-Y 1 +X 700"), shown(pixels)
    pixels = pixels_of(4, 9)
    light = shown(pixels)
    for down in "+-":
        for right in "+-":
            seen = light[:: 1 if down == "-" else -1, :: 1 if right == "+" else -1]
            yield f"rows{down}{right}", file(packed(pixels), f"{down}Y 4 {right}X 9"), seen
            seen = light.transpose(1, 0, 2)[
                :: 1 if down == "-" else -1, :: 1 if right == "+" else -1
            ]
            yield f"columns{down}{right}", file(packed(pixels), f"{right}X 4 {down}Y 9"), seen
    yield "other-start", file(packed(pixels), "-Y 4 +X 9", start="#?RGBE\n"), light
    notes = "# a note\nVIEW= -vtv\n"
    yield "notes", file(packed(pixels), "-Y 4 +X 9", notes), light
    yield "line-ends", file(b"", "-Y 4 +X 9").replace(b"\n", b"\r\n") + packed(pixels), light


def damaged():
    """Files with one thing wrong, or that use what is not supported, by name."""
    pixels = pixels_of(2, 9)
    size = "-Y 2 +X 9"
    fine = file(packed(pixels), size)
    yield "empty", b""
    yield "not-hdr", b"#?RADIOS\n\n" + bytes(20)
    yield "cut-header", fine[:20]
    yield "strange-text", b"#?RADIANCE\nNOTE=\xff\n\n"
    yield "xyz", file(packed(pixels), size, "FORMAT=32-bit_rle_xyze\n")
    yield "word-exposure", file(packed(pixels), size, "EXPOSURE=much\n")
    yield "zero-exposure", file(packed(pixels), size, "EXPOSURE=0\n")
    yield "no-size", file(packed(pixels), "9 2")
    yield "two-rows", file(packed(pixels), "-Y 2 +Y 9")
    yield "strange-axis", file(packed(pixels), "-Y 2 *X 9")
    yield "word-size", file(packed(pixels), "-Y 2 +X nine")
    yield "no-width", file(packed(pixels), "-Y 2 +X 0")
    yield "past-limit", file(packed(pixels), "-Y 2000 +X 2000")
    yield "few-bytes", file(b"\1\2\3\4", "-Y 9 +X 9")
    yield "cut-line", fine[:-1]
    yield "cut-before-line", file(b"\1\2\3\4", "-Y 2 +X 1")
    yield "cut-flat", file(pixels.tobytes()[:-1], size)
    yield "other-length", file(b"\2\2\0\x08" + bytes(40), size)
    yield "zero-count", file(b"\2\2\0\x09" + bytes(40), size)
    yield "long-run", file(b"\2\2\0\x09\x8a\0" + bytes(40), size)
    yield "first-repeat", file(b"\1\1\1\x09" + bytes(80), size)
    yield "long-repeat", file(b"\5\5\5\x80\1\1\1\x09" + bytes(80), size)
    yield "many-repeats", file(b"\5\5\5\x80" + b"\1\1\1\0" * 20, size)


def main():
    """Writes both lists."""
    with open("hdr.txt", "w") as out:
        for name, data, picture in good():
            crc = zlib.crc32(np.ascontiguousarray(picture).tobytes())
            print(name, data.hex(), *picture.shape, 32, crc, file=out)
    with open("hdr_damaged.txt", "w") as out:
        for name, data in damaged():
            print(name, data.hex() or "-", file=out)


if __name__ == "__main__":
    main()

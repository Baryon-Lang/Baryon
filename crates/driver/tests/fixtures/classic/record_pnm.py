"""Writes `pnm.txt` and `pnm_damaged.txt`, the files that `pnm.byn` reads (roadmap 4.8.19.2).

Every file is built here from Netpbm's description of its format, and the picture noted beside it is
the one it was built from. The script also prints where Pillow sees another picture or cannot read
the file. Needs NumPy and Pillow: `python3 record_pnm.py`.
"""

import io
import zlib

import numpy as np
from PIL import Image

RANDOM = np.random.default_rng(20)
NAMES = {1: "GRAYSCALE", 2: "GRAYSCALE_ALPHA", 3: "RGB", 4: "RGB_ALPHA"}


def spread(numbers, most):
    """`numbers` from 0 to `most` spread over all of 8 or 16 bits, to the nearest."""
    top, kind = (255, np.uint8) if most < 256 else (65535, np.uint16)
    return ((numbers.astype(np.int64) * top + most // 2) // most).astype(kind)


def pam(shape, most, name=None):
    """The header of a PAM file."""
    height, width, depth = shape
    head = f"P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH {depth}\nMAXVAL {most}\n"
    return f"{head}TUPLTYPE {name or NAMES[depth]}\nENDHDR\n".encode()


def good():
    """Each file that must be read, by name, with its picture."""
    for width in (1, 8, 13):
        bits = RANDOM.integers(0, 2, (4, width, 1))
        picture = (255 - 255 * bits).astype(np.uint8)
        body = np.packbits(bits[..., 0].astype(np.uint8), axis=1).tobytes()
        yield f"bits-{width}", f"P4\n{width} 4\n".encode() + body, picture
        text = "\n".join("".join(map(str, line)) for line in bits[..., 0])
        yield f"text-bits-{width}", f"P1\n{width} 4\n{text}\n".encode(), picture
    spaced = " ".join(map(str, bits.ravel()))
    yield "text-bits-spaced", f"P1 13 # wide\n#high\n4\n{spaced}".encode(), picture

    for most in (1, 7, 100, 255, 256, 1000, 4095, 65535):
        for channels in (1, 2, 3, 4):
            shape = (3, 5, channels)
            numbers = RANDOM.integers(0, most + 1, shape)
            numbers[0, 0] = most
            picture = spread(numbers, most)
            body = numbers.astype(np.uint8 if most < 256 else ">u2").tobytes()
            start = "write" if most in (255, 65535) and channels % 2 == 0 else "pam"
            yield f"{start}-{most}-{channels}", pam(shape, most) + body, picture
            if channels % 2 == 0:
                continue
            start = "write" if most in (255, 65535) else "bytes"
            kind = 5 if channels == 1 else 6
            yield f"{start}-p{kind}-{most}", f"P{kind}\n5 3\n{most}\n".encode() + body, picture
            lines = "\n".join(" ".join(map(str, line.ravel())) for line in numbers)
            yield (
                f"text-{most}-{channels}",
                f"P{kind - 3}\n5 3\n{most}\n{lines}\n".encode(),
                picture,
            )
    yield (
        "two-tone-pam",
        pam((1, 2, 1), 1, "BLACKANDWHITE") + b"\0\1",
        np.array([[[0], [255]]], np.uint8),
    )
    turned = b"P7\n# a note\nMAXVAL 255\nDEPTH 1\n\nHEIGHT 1\nWIDTH 2\nENDHDR\n\7\x08"
    yield "pam-other-order", turned, np.array([[[7], [8]]], np.uint8)
    yield "space-as-samples", b"P5 2 1 255\n\n#", np.array([[[10], [35]]], np.uint8)
    yield (
        "comments",
        b"P2 # one\r\n# two\n2#three\n 1 9 0 # four\n9",
        np.array([[[0], [255]]], np.uint8),
    )
    inside = b"P2 1#the width goes on\n2 1 9 " + b"9 " * 2 + b"0 " * 10
    yield "comment-inside", inside, np.array([[[255]] * 2 + [[0]] * 10], np.uint8).reshape(1, 12, 1)
    yield "more-after", b"P5 1 1 255\n\x05P5 1 1 255\n\x06", np.array([[[5]]], np.uint8)

    for channels in (1, 3):
        floats = RANDOM.normal(0, 100, (4, 3, channels)).astype(np.float32)
        floats[0, 0] = np.inf
        letter = "f" if channels == 1 else "F"
        for name, scale, order in [
            ("write", "-1.0", "<f4"),
            ("floats-high", "1.0", ">f4"),
            ("floats-3", "-3e2", "<f4"),
        ]:
            body = floats[::-1].astype(order).tobytes()
            yield f"{name}-pfm-{channels}", f"P{letter}\n3 4\n{scale}\n".encode() + body, floats


def damaged():
    """Files with one thing wrong, by name."""
    yield "empty", b""
    yield "not-pnm", b"P8 1 1 255\n\0"
    yield "no-space", b"P51 1 255\n\0"
    yield "only-start", b"P5\n"
    yield "cut-header", b"P5\n3 3"
    yield "cut-comment", b"P5\n3 # and so on"
    yield "zero-width", b"P5\n0 3 255\n"
    yield "zero-height", b"P5\n3 0 255\n"
    yield "negative", b"P5\n-3 3 255\n"
    yield "words", b"P5\nthree 3 255\n"
    yield "ten-digits", b"P5\n1000000000 1 255\n"
    yield "long-word", b"P5\n" + b"1" * 50 + b" 1 255\n"
    yield "strange-byte", b"P5\n3\xff 3 255\n"
    yield "past-limit", b"P5\n2000 2000 255\n"
    yield "zero-most", b"P5\n1 1 0\n\0"
    yield "large-most", b"P5\n1 1 65536\n\0\0"
    yield "no-end", b"P5\n1 1 255#\0\n\0"
    yield "cut-bytes", b"P6\n2 2 255\n" + bytes(11)
    yield "cut-words", b"P5\n2 2 256\n" + bytes(7)
    yield "cut-bits", b"P4\n9 2\n" + bytes(3)
    yield "cut-floats", b"Pf\n2 2\n-1\n" + bytes(15)
    yield "cut-text", b"P2\n3 2 9\n1 2 3 4 5      "
    yield "large-byte", b"P5\n2 1 7\n\1\x08"
    yield "large-word", b"P5\n2 1 256\n\1\0\1\1"
    yield "large-text", b"P2\n2 1 7\n1 8"
    yield "large-bit", b"P1\n2 1\n12"
    yield "text-words", b"P2\n2 1 7\n1 x"
    yield "text-negative", b"P2\n2 1 7\n1 -1"
    yield "scale-0", b"Pf\n1 1\n0\n" + bytes(4)
    yield "scale-word", b"Pf\n1 1\nbig\n" + bytes(4)
    yield "pam-no-width", b"P7\nHEIGHT 1\nDEPTH 1\nMAXVAL 255\nENDHDR\n\0"
    yield "pam-no-depth", b"P7\nWIDTH 1\nHEIGHT 1\nMAXVAL 255\nENDHDR\n\0"
    yield "pam-no-most", b"P7\nWIDTH 1\nHEIGHT 1\nDEPTH 1\nENDHDR\n\0"
    yield "pam-deep", pam((1, 1, 5), 255, "FIVE") + bytes(5)
    yield "pam-strange-name", b"P7\nWIDTH 1\nCOLOUR 3\nENDHDR\n\0"
    yield "pam-no-end", b"P7\nWIDTH 1\nHEIGHT 1\nDEPTH 1\nMAXVAL 255\nTUPLTYPE RGB"


def main():
    """Writes both lists, checking the first against Pillow."""
    seen = 0
    with open("pnm.txt", "w") as out:
        for name, data, picture in good():
            bits = 8 * picture.itemsize
            print(name, data.hex(), *picture.shape, bits, zlib.crc32(picture.tobytes()), file=out)
            try:
                found = np.asarray(Image.open(io.BytesIO(data)))
            except (OSError, ValueError) as error:
                print(f"{name}: Pillow says {error}")
                continue
            if found.dtype == bool:
                found = found * 255
            if found.size != picture.size:
                print(f"{name}: Pillow gives {found.shape}")
                continue
            same = np.array_equal(found.reshape(picture.shape), picture)
            seen += same
            if not same:
                print(f"{name}: Pillow differs, as {found.dtype}")
    print(f"{seen} pictures are the same in Pillow")
    with open("pnm_damaged.txt", "w") as out:
        for name, data in damaged():
            print(name, data.hex() or "-", file=out)


if __name__ == "__main__":
    main()

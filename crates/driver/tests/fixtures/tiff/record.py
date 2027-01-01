"""Writes `images.txt`, `jpeg.txt` and `damaged.txt`: TIFF files in hexadecimal, and what a reader
should find.

Needs NumPy, tifffile, imagecodecs and Pillow; `README.md` says which versions. Each picture of the
first list starts as an array. tifffile, or `made` below for the layouts tifffile does not write,
stores it, and the array says what a reader should give. tifffile must read each file back to that
array too.
"""

import io
import struct
import zlib

import imagecodecs
import numpy as np
import tifffile
from PIL import Image

SHORT, LONG = 3, 4  # the kinds of number that `made` writes


def made(tags, strips, order="<"):
    """A TIFF file of one page with `tags`, numbers or lists of them, and the bytes of `strips`."""
    tags = dict(tags)
    at = 8
    places = []
    body = b""
    for strip in strips:
        places.append(at + len(body))
        body += strip + b"\0" * (len(strip) % 2)
    tags.setdefault(273, places)
    tags.setdefault(279, [len(strip) for strip in strips])
    tags = {tag: value for tag, value in sorted(tags.items()) if value is not None}
    directory = at + len(body)
    extra = directory + 2 + 12 * len(tags) + 4
    entries, more = b"", b""
    for tag, value in tags.items():
        values = value if isinstance(value, list) else [value]
        kind = LONG if tag in (273, 279) or max(values) > 65535 else SHORT
        packed = struct.pack(f"{order}{len(values)}{'I' if kind == LONG else 'H'}", *values)
        entries += struct.pack(f"{order}HHI", tag, kind, len(values))
        if len(packed) > 4:
            entries += struct.pack(f"{order}I", extra + len(more))
            more += packed
        else:
            entries += packed.ljust(4, b"\0")
    head = (b"II*\0" if order == "<" else b"MM\0*") + struct.pack(f"{order}I", directory)
    return head + body + struct.pack(f"{order}H", len(tags)) + entries + b"\0" * 4 + more


def written(array, **options):
    """The TIFF file that tifffile makes of `array`, read back as a check."""
    out = io.BytesIO()
    big = options.pop("bigtiff", False)
    order = options.pop("byteorder", "<")
    with tifffile.TiffWriter(out, bigtiff=big, byteorder=order) as writer:
        writer.write(array, metadata=None, software=False, **options)
    data = out.getvalue()
    assert np.array_equal(tifffile.imread(io.BytesIO(data)), array, equal_nan=True), options
    return data


def packed(samples, bits):
    """Rows of `samples`, `bits` bits each, the first in the highest bits, each row whole bytes."""
    height, width = samples.shape
    spread = (samples[:, :, None] >> np.arange(bits - 1, -1, -1)) & 1
    return np.packbits(spread.reshape(height, width * bits).astype(np.uint8), axis=1)


def picture(source, height, width, channels, kind):
    """A picture with flat parts, slopes and noise, of `kind`, a NumPy type. Floats go past 0 and
    1."""
    rows, columns = np.mgrid[:height, :width]
    base = (rows * 3 + columns * 5) % 97 / 97.0
    out = np.stack([np.where(rows > height // 2, base, (i + 1) / 7) for i in range(channels)], 2)
    out = np.where(source.random(out.shape) < 0.2, source.random(out.shape), out)
    if np.dtype(kind).kind == "f":
        return (out * 3 - 1).astype(kind)
    return (out * np.iinfo(kind).max).astype(kind)


def pictures():
    """Yields each file's name, its bytes, its page and the array that a reader should give."""
    source = np.random.default_rng(4613)
    kinds = {"u8": np.uint8, "u16": np.uint16, "f16": np.float16, "f32": np.float32}
    layouts = {
        "strips": {"rowsperstrip": 5},
        "one": {"rowsperstrip": 19},
        "tiles": {"tile": (16, 16)},
        "wide": {"tile": (16, 32), "bigtiff": True},
        "big": {"rowsperstrip": 4, "byteorder": ">"},
        "bigtiles": {"tile": (32, 16), "byteorder": ">", "bigtiff": True},
    }
    packings = {
        "raw": [{}],
        "lzw": [{"compression": "lzw"}],
        "deflate": [{"compression": "adobe_deflate"}],
        "packbits": [{"compression": "packbits"}],
    }
    for kind, number in kinds.items():
        for layout, options in layouts.items():
            for packing, (compression,) in packings.items():
                for channels, apart in ((1, False), (3, False), (3, True)):
                    predictors = [False]
                    if packing in ("lzw", "deflate"):
                        predictors.append(3 if number in (np.float16, np.float32) else 2)
                    for predictor in predictors:
                        pixels = picture(source, 19, 21, channels, number)
                        held = np.moveaxis(pixels, 2, 0) if apart else pixels
                        more = dict(options, **compression)
                        if predictor:
                            more["predictor"] = predictor
                        if channels == 1:
                            held = held[:, :, 0]
                            more["photometric"] = "minisblack"
                        else:
                            more["photometric"] = "rgb"
                            more["planarconfig"] = "separate" if apart else "contig"
                        name = f"{kind}-{layout}-{packing}-{channels}{'a' if apart else ''}"
                        name += f"-p{predictor}" if predictor else ""
                        # The whole set is large, so three in four of the plain cases are left out.
                        if source.random() < 0.72:
                            continue
                        yield name, written(held, **more), 0, pixels

    # The last string of the table and the clear code after it need a longer strip.
    long = picture(source, 61, 211, 1, np.uint8)
    yield "lzw-long", written(
        long[:, :, 0], compression="lzw", photometric="minisblack", rowsperstrip=61), 0, long
    flat = np.zeros((90, 130, 1), np.uint8)
    yield "lzw-flat", written(
        flat[:, :, 0], compression="lzw", photometric="minisblack", rowsperstrip=90), 0, flat

    for name, kind in (("a8", np.uint8), ("a16", np.uint16), ("af", np.float32)):
        pixels = picture(source, 9, 11, 4, kind)
        yield f"{name}-plain", written(
            pixels, photometric="rgb", extrasamples=["unassalpha"]), 0, pixels
        yield f"{name}-apart", written(
            np.moveaxis(pixels, 2, 0), photometric="rgb", extrasamples=["unassalpha"],
            planarconfig="separate"), 0, pixels
        five = np.concatenate([pixels[:, :, :3], pixels[:, :, :1], pixels[:, :, 3:]], 2)
        yield f"{name}-extra", written(
            five, photometric="rgb", extrasamples=["unspecified", "unassalpha"]), 0, pixels
        grey = pixels[:, :, 2:]
        yield f"{name}-grey", written(
            grey, photometric="minisblack", planarconfig="contig",
            extrasamples=["unassalpha"]), 0, grey
        pixels = pixels.copy()
        pixels[0, 0, 3] = 0
        if kind == np.float32:
            alpha = pixels[:, :, 3:]
            divided = np.where(alpha != 0, pixels / np.where(alpha == 0, 1, alpha), pixels)
        else:
            most = np.iinfo(kind).max
            alpha = pixels[:, :, 3:].astype(np.int64)
            divided = (pixels.astype(np.int64) * most + alpha // 2) // np.maximum(alpha, 1)
            divided = np.where(alpha == 0, pixels, np.minimum(divided, most))
        divided = np.concatenate([divided[:, :, :3], pixels[:, :, 3:]], 2).astype(kind)
        yield f"{name}-multiplied", written(
            pixels, photometric="rgb", extrasamples=["assocalpha"]), 0, divided
    pixels = picture(source, 5, 6, 4, np.uint8)
    yield "unexplained-fourth", made(
        {256: 6, 257: 5, 258: [8] * 4, 259: 1, 262: 2, 277: 4, 278: 5}, [pixels.tobytes()]
    ), 0, pixels

    for kind in (np.uint8, np.uint16):
        pixels = picture(source, 7, 10, 1, kind)
        name = f"white-{kind.__name__}"
        yield name, written(
            pixels[:, :, 0], photometric="miniswhite"), 0, np.iinfo(kind).max - pixels
    for bits in (1, 2, 4, 8):
        for width in (8, 13):
            indices = source.integers(0, 1 << bits, (6, width, 1), np.uint8)
            rows = packed(indices[:, :, 0], bits)
            tags = {256: width, 257: 6, 258: bits, 262: 1, 278: 4}
            strips = [rows[:4].tobytes(), rows[4:].tobytes()]
            spread = indices * (255 // ((1 << bits) - 1))
            yield f"bits{bits}w{width}", made(tags, strips), 0, spread
            yield f"bits{bits}w{width}-big-white", made(
                dict(tags) | {262: 0}, strips, ">"), 0, 255 - spread
            turned = [bytes(int(f"{byte:08b}"[::-1], 2) for byte in strip) for strip in strips]
            yield f"bits{bits}w{width}-turned", made(dict(tags) | {266: 2}, turned), 0, spread
            squeezed = [imagecodecs.packbits_encode(strip) for strip in strips]
            yield f"bits{bits}w{width}-packbits", made(
                dict(tags) | {259: 32773}, squeezed), 0, spread
            colours = source.integers(0, 65536, (3, 1 << bits))
            yield f"bits{bits}w{width}-palette", made(
                dict(tags) | {262: 3, 320: colours.flatten().tolist()}, strips
            ), 0, (colours[:, indices[:, :, 0]] >> 8).transpose(1, 2, 0).astype(np.uint8)

    pixels = picture(source, 6, 5, 1, np.uint16)
    tags = {256: 5, 257: 6, 258: 16, 262: 1}
    yield "no-counts", made(tags | {279: None}, [pixels.tobytes()]), 0, pixels
    yield "no-rows-a-strip", made(tags, [pixels.tobytes() + b"more"]), 0, pixels
    yield "old-deflate", made(tags | {259: 32946}, [zlib.compress(pixels.tobytes())]), 0, pixels

    out = io.BytesIO()
    several = [picture(source, 4 + i, 5, 1, kind) for i, kind in enumerate(kinds.values())]
    with tifffile.TiffWriter(out) as writer:
        for pixels in several:
            writer.write(pixels[:, :, 0], metadata=None, photometric="minisblack")
    for i, pixels in enumerate(several):
        yield f"page{i}", out.getvalue(), i, pixels

    for name, options in {
        "strips": {"rowsperstrip": 5}, "tiles": {"tile": (16, 16)},
        "big": {"rowsperstrip": 7, "byteorder": ">"},
    }.items():
        for kind, number in kinds.items():
            pixels = picture(source, 19, 21, 3, number)
            floats = number in (np.float16, np.float32)
            yield f"{kind}-{name}-zstd", written(
                pixels, photometric="rgb", compression="zstd", predictor=3 if floats else 2,
                **options), 0, pixels
    pixels = picture(source, 6, 5, 1, np.uint8)
    frame = imagecodecs.zstd_encode(pixels.tobytes())
    yield "old-zstd", made({256: 5, 257: 6, 258: 8, 259: 34926, 262: 1}, [frame]), 0, pixels

    numbers = {
        "i8": np.int8, "i16": np.int16, "i32": np.int32, "u32": np.uint32, "f64": np.float64}
    for name, kind in numbers.items():
        for layout, options in {
            "strips": {"rowsperstrip": 5}, "big": {"rowsperstrip": 4, "byteorder": ">"},
            "tiles": {"tile": (16, 16)},
            "apart": {"rowsperstrip": 5, "planarconfig": "separate"},
            "differences": {"rowsperstrip": 5, "compression": "lzw",
                            "predictor": 3 if kind == np.float64 else 2},
        }.items():
            pixels = source.integers(-(1 << 24), 1 << 24, (19, 21, 3))
            if name in ("i8", "i16"):
                pixels = pixels % (1 << (4 * kind().itemsize + 3)) * (-1) ** (pixels % 2)
            elif name == "u32":
                pixels = abs(pixels)
            held = (pixels / 1024 if name == "f64" else pixels).astype(kind)
            file = np.moveaxis(held, 2, 0) if layout == "apart" else held
            yield f"{name}-{layout}", written(file, photometric="rgb", **options), 0, held
    for width in (4, 7):
        pixels = source.integers(0, 4096, (5, width, 1))
        rows = packed(pixels[:, :, 0], 12)
        tags = {256: width, 257: 5, 258: 12, 262: 1}
        spread = (pixels * 16 + pixels // 256).astype(np.uint16)
        yield f"12-bits-w{width}", made(tags, [rows.tobytes()]), 0, spread
        yield f"12-bits-w{width}-white", made(tags | {262: 0}, [rows.tobytes()], ">"), 0, (
            65535 - spread)

    yield from fax_pages(source)


def fax_pages(source):
    """The same for pages in fax compression: libtiff's, by way of Pillow, in each of its layouts,
    and a few made here from the codes of ITU-T Recommendation T.6."""
    for width, height in ((9, 21), (200, 33), (5400, 3)):
        runs = np.cumsum(source.random((height, width)) < 0.03, axis=1) % 2 == 1
        for row in range(1, height):
            if source.random() < 0.8:
                runs[row] = np.roll(runs[row - 1], source.integers(-4, 5))
        runs[height // 2] = False
        runs[height // 2 + 1] = True
        for name, compression, tags in (
            ("alone", "tiff_ccitt", {278: 8}),
            ("marks", "group3", {292: 0, 278: 8}),
            ("whole-marks", "group3", {292: 4, 266: 2}),
            ("leaning-marks", "group3", {292: 1, 278: 8}),
            ("leaning", "group4", {278: 8}),
            ("leaning-turned", "group4", {266: 2}),
        ):
            yield f"fax-{width}-{name}", faxed(runs, compression, tags), 0, (
                runs[:, :, None] * np.uint8(255))
    tiles = [runs_in[:, :, None] for runs_in in source.random((4, 16, 32)) < 0.1]
    strips = [strip_of(faxed(tile[:, :, 0], "group4", {})) for tile in tiles]
    tags = {256: 50, 257: 20, 258: 1, 259: 4, 262: 0, 322: 32, 323: 16, 324: None, 325: None}
    places = {273: None, 279: None}
    whole = np.block([[[tiles[0]], [tiles[1]]], [[tiles[2]], [tiles[3]]]])[:20, :50]
    at = np.cumsum([8] + [len(strip) + len(strip) % 2 for strip in strips])[:4].tolist()
    sizes = [len(strip) for strip in strips]
    yield "fax-tiles", made(tags | places | {324: at, 325: sizes}, strips), 0, (
        ~whole * np.uint8(255))
    tags = {256: 8, 257: 2, 258: 1, 262: 1}
    striped = np.array([[0, 0, 255, 255, 255, 0, 0, 0], [0] * 8], np.uint8)
    for name, compression, text in (
        ("no-marks", 3, "0111 10 1000 10011"),
        ("fill", 3, "0000 000000000001 0111 10 1000 000000 000000000001 10011"),
        ("no-end", 4, "001 0111 10 1 0001 1"),
        ("end", 4, "001 0111 10 1 0001 1 000000000001000000000001"),
        ("empty-runs", 4, "001 0111 10 001 1000 0000110111 001 00110101 0000110111 0001 1"),
    ):
        data = bits_of(text)
        yield f"fax-{name}", made(tags | {259: compression}, [data]), 0, striped[:, :, None]


def faxed(rows, compression, tags):
    """The TIFF file that libtiff makes of `rows`, black where they are false, read back as a
    check."""
    out = io.BytesIO()
    Image.fromarray(rows).save(out, "TIFF", compression=compression, tiffinfo=tags)
    assert np.array_equal(np.array(Image.open(out)), rows), compression
    return out.getvalue()


def strip_of(file):
    """The only strip of a TIFF `file`, as it is stored."""
    with tifffile.TiffFile(io.BytesIO(file)) as tiff:
        page = tiff.pages[0]
        start, size = page.dataoffsets[0], page.databytecounts[0]
        return file[start : start + size]


def bits_of(text):
    """The bytes that the zeros and ones of `text` spell, filled up with zeros."""
    bits = text.replace(" ", "")
    return bytes(int(bits[i : i + 8].ljust(8, "0"), 2) for i in range(0, len(bits), 8))


def smooth(height, width, channels):
    """A picture that JPEG keeps well."""
    rows, columns = np.mgrid[:height, :width]
    waves = [np.sin(columns / 9 + i) * np.cos(rows / 11) for i in range(channels)]
    return (127.5 + 120 * np.stack(waves, 2)).astype(np.uint8)


def photographs():
    """Yields the name and bytes of each file with JPEG data, and what libjpeg makes of it, which
    may differ by a few levels from what another decoder does."""
    wide = smooth(37, 50, 3)
    for name, options in {
        "strips": {"rowsperstrip": 16},
        "tiles": {"tile": (32, 32)},
        "halved": {"tile": (32, 32), "subsampling": (2, 2)},
        "halved-across": {"rowsperstrip": 24, "subsampling": (2, 1)},
    }.items():
        yield name, encoded(wide, photometric="ycbcr", compression="jpeg", **options)
    yield "rgb", encoded(
        wide, photometric="rgb", compression="jpeg", rowsperstrip=24,
        compressionargs={"outcolorspace": "rgb"})
    yield "apart", encoded(
        np.moveaxis(wide, 2, 0), photometric="rgb", planarconfig="separate", compression="jpeg",
        rowsperstrip=24)
    yield "grey", encoded(wide[:, :, 0], photometric="minisblack", compression="jpeg")
    # libtiff, by way of Pillow: the tables that the strips share stand in a tag.
    for name, picture, options in (
        ("libtiff", Image.fromarray(wide), {278: 16}),
        ("libtiff-grey", Image.fromarray(wide[:, :, 1]), {278: 24}),
    ):
        out = io.BytesIO()
        picture.save(out, "TIFF", compression="jpeg", quality=90, tiffinfo=options)
        yield name, out.getvalue()


def encoded(array, **options):
    """The TIFF file that tifffile makes of `array` with a compression that loses something."""
    out = io.BytesIO()
    tifffile.imwrite(out, array, metadata=None, software=False, **options)
    return out.getvalue()


def changed(data, tag, value, field=8):
    """`data`, a file of `made`, with 4 bytes at `field` of the entry of `tag` set to `value`."""
    at = struct.unpack_from("<I", data, 4)[0]
    for i in range(struct.unpack_from("<H", data, at)[0]):
        entry = at + 2 + 12 * i
        if struct.unpack_from("<H", data, entry)[0] == tag:
            return data[:entry + field] + struct.pack("<I", value) + data[entry + field + 4:]
    raise KeyError(tag)


def damaged():
    """Yields the name and the bytes of each file that is broken, or not supported."""
    rows = bytes(range(60))
    tags = {256: 5, 257: 4, 258: [8] * 3, 259: 1, 262: 2, 277: 3, 278: 4}
    good = made(tags, [rows])
    grey = {256: 5, 257: 4, 258: 8, 262: 1}
    directory = struct.unpack_from("<I", good, 4)[0]
    yield "empty", b""
    yield "not-tiff", b"II*\1" + good[4:]
    yield "header-only", good[:8]
    yield "no-pages", good[:4] + b"\0" * 4 + good[8:]
    yield "cut-in-tags", good[:directory + 30]
    yield "circle", good[:directory + 2 + 12 * 9] + good[4:8] + good[directory + 6 + 12 * 9:]
    yield "big-header", b"II+\0\4\0\0\0" + good[8:]
    yield "big-far-page", b"II+\0\x08\0\0\0" + b"\xff" * 8 + good
    yield "no-width", made(tags | {256: None}, [rows])
    yield "zero-height", made(tags | {257: 0}, [rows])
    yield "past-limit", made(tags | {256: 13378, 257: 13378}, [rows])
    yield "huge", made(tags | {256: 2**32 - 1, 257: 2**32 - 1}, [rows])
    yield "many-channels", made(
        {256: 13377, 257: 13377, 258: 8, 262: 1, 277: 100, 278: 13377}, [rows])
    yield "large-tile", made({256: 1, 257: 1, 258: 8, 262: 1, 322: 1 << 20, 323: 1 << 20,
                              324: 8, 325: 60}, [rows])
    yield "zero-tile", made({256: 1, 257: 1, 258: 8, 262: 1, 322: 16, 324: 8, 325: 60}, [rows])
    yield "far-width", changed(made(tags | {256: 70000}, [rows]), 256, 1 << 30, 4)
    yield "outside-tag", changed(good, 258, 1 << 30)
    yield "text-width", changed(good, 256, 0x10002, 2)
    yield "mixed-sizes", made(tags | {258: [5, 6, 5]}, [rows])
    yield "24-bits", made(grey | {258: 24}, [rows])
    yield "12-bit-predictor", made(grey | {258: 12, 317: 2}, [rows])
    yield "large-32-bits", made(grey | {258: 32}, [rows * 2])
    yield "signed-64", made(grey | {258: 64, 339: 2}, [rows * 4])
    yield "signed-alpha", made(grey | {258: 16, 277: 2, 338: 2, 339: 2}, [rows * 2])
    yield "complex", made(grey | {258: 64, 339: 6}, [rows * 4])
    yield "fine-doubles", made(
        grey | {258: 64, 339: 3}, [np.array([0.5, np.nan, np.inf, 1e30 * 0, -3] * 4).tobytes()])
    yield "long-doubles", made(grey | {258: 64, 339: 3}, [np.full(20, 0.1).tobytes()])
    yield "large-doubles", made(grey | {258: 64, 339: 3}, [np.full(20, 1e300).tobytes()])
    yield "no-meaning", made(tags | {262: None}, [rows])
    for meaning in (4, 5, 6, 8, 32803, 32844):
        yield f"meaning-{meaning}", made(tags | {262: meaning}, [rows])
    yield "two-channel-rgb", made(tags | {258: 8, 277: 2}, [rows])
    yield "white-floats", made(grey | {258: 32, 339: 3, 262: 0}, [rows * 2])
    yield "deep-palette", made(grey | {258: 16, 262: 3}, [rows])
    yield "no-palette", made(grey | {262: 3}, [rows])
    yield "large-colour", made(grey | {258: 1, 262: 3, 320: [0, 1, 2, 3, 4, 65536]}, [rows])
    for compression in (2, 6, 7, 34712, 34925, 50000, 50001, 50002, 9):
        yield f"compression-{compression}", made(tags | {259: compression}, [rows])
    yield "predictor-4", made(tags | {317: 4}, [rows])
    yield "float-predictor", made(tags | {317: 3}, [rows])
    yield "bit-predictor", made(grey | {258: 4, 317: 2}, [rows])
    yield "arrangement", made(tags | {284: 3}, [rows])
    yield "no-strips", made(tags | {273: None}, [rows])
    yield "few-strips", made(tags | {278: 1}, [rows])
    yield "lost-counts", made(tags | {259: 5, 279: None}, [rows])
    yield "outside-strip", made(tags | {273: 1 << 20}, [rows])
    yield "long-strip", made(tags | {279: 1 << 20}, [rows])
    yield "short-strip", made(tags, [rows[:59]])
    yield "uneven-tile", made({256: 8, 257: 1, 258: 1, 262: 1, 322: 4, 323: 1,
                               324: [8, 9], 325: [1, 1]}, [rows])
    packed = zlib.compress(rows)
    yield "short-deflate", made(tags | {259: 8}, [zlib.compress(rows[:59])])
    yield "cut-deflate", made(tags | {259: 8}, [packed[:-9]])
    yield "bad-deflate", made(tags | {259: 8}, [b"\x78\x9c\xff\xff\xff"])
    yield "short-packbits", made(tags | {259: 32773}, [b"\x3a" + rows[:59]])
    yield "short-lzw", made(tags | {259: 5}, [imagecodecs.lzw_encode(rows[:59])])
    fax = {256: 8, 257: 2, 258: 1, 262: 1}
    for name, compression, text in (
        ("fax-cut", 4, "001 0111"),
        ("fax-early-end", 4, "1 000000000001000000000001"),
        ("fax-early-end-marks", 3, "000000000001 10011 000000000001 000000000001"),
        ("fax-no-code", 2, "0000 0000 1111 1111 1111"),
        ("fax-long-run", 2, "10100 0000 0000"),
        ("fax-far-change", 4, "1 0000011 1111"),
        ("fax-uncompressed", 4, "0000001111 1111 1111"),
        ("fax-extension", 4, "0000001000 1111 1111"),
    ):
        yield name, made(fax | {259: compression}, [bits_of(text)])
    yield "fax-no-mark", made(fax | {259: 3, 292: 1}, [bits_of("10011 10011")])
    yield "fax-in-bytes", made(grey | {259: 4}, [rows])
    yield "old-lzw", made(tags | {259: 5}, [b"\0\1" + rows])
    yield "bad-lzw", made(tags | {259: 5}, [b"\x80\x7f\xff\xff"])
    frame = imagecodecs.zstd_encode(rows + rows)
    yield "long-zstd", made(tags | {259: 50000}, [frame])
    yield "short-zstd", made(tags | {259: 50000}, [imagecodecs.zstd_encode(rows[:59])])
    yield "cut-zstd", made(tags | {259: 50000}, [frame[:-9]])
    small = imagecodecs.jpeg_encode(smooth(4, 4, 3), outcolorspace="ycbcr")
    yield "small-jpeg", made(tags | {259: 7, 262: 6}, [small])
    yield "cut-jpeg", made(tags | {259: 7, 262: 6}, [small[:-40]])
    yield "grey-in-jpeg", made(tags | {259: 7}, [imagecodecs.jpeg_encode(smooth(4, 5, 1)[:, :, 0])])
    yield "deep-jpeg", made(grey | {258: 16, 259: 7}, [small])
    yield "ycbcr-apart", made(
        tags | {259: 7, 262: 6, 284: 2, 273: [8] * 3, 279: [60] * 3}, [rows])
    yield "fine-orientation", made(tags | {274: 9}, [rows])
    yield "fine-trailing-bytes", good + b"more"


def main():
    """Writes the three files."""
    with open("images.txt", "w") as out:
        for name, data, page, pixels in pictures():
            if pixels.dtype not in (np.uint8, np.uint16, np.float32):
                assert np.array_equal(pixels.astype(np.float32), pixels)
                pixels = pixels.astype(np.float32)
            height, width, channels = pixels.shape
            crc = zlib.crc32(np.ascontiguousarray(pixels).tobytes())
            print(name, data.hex(), page, height, width, channels,
                  pixels.dtype.itemsize * 8, crc, file=out)
    with open("jpeg.txt", "w") as out:
        for name, data in photographs():
            pixels = tifffile.imread(io.BytesIO(data))
            if name == "apart":
                pixels = np.moveaxis(pixels, 0, 2)
            pixels = pixels.reshape(*pixels.shape[:2], -1)
            print(name, data.hex(), *pixels.shape, pixels.tobytes().hex(), file=out)
    with open("damaged.txt", "w") as out:
        for name, data in damaged():
            print(name, data.hex() or "-", file=out)


main()

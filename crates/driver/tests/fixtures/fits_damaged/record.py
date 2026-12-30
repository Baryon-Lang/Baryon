"""Writes the damaged FITS files beside this script, each one a header or tile crafted to
break a reader, as Neon's issues #1733 to #1745 and #1790 to #1793 reported them;
`fits_compressed.rs` and `fits_edges.rs` check that each raises `OSError` with the kind
`INVALID_DATA`, or reads as AstroPy 8.0.3 reads it.

Run it with any Python 3: `python3 record.py`. It needs only the standard library, and writes
the same bytes every time (a gzip stream from `zlib` carries no time)."""

import os
import struct
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))


def card(text):
    """One 80-byte card of `text`."""
    b = text.encode("utf-8")
    return b.ljust(80, b" ")[:80]


def make_header(cards):
    """A header of `cards` and END, padded with spaces to whole blocks of 2,880 bytes."""
    raw = b"".join(card(c) for c in cards) + card("END")
    return raw + b" " * ((-len(raw)) % 2880)


def pad2880(data):
    """`data` padded with zeros to whole blocks."""
    return data + b"\x00" * ((-len(data)) % 2880)


PRIMARY_EMPTY = make_header([
    "SIMPLE  =                    T",
    "BITPIX  =                    8",
    "NAXIS   =                    0",
    "EXTEND  =                    T",
])
FILES = {}

# Issue #1733.
FILES["slash_in_extname"] = make_header([
    "SIMPLE  =                    T",
    "BITPIX  =                    8",
    "NAXIS   =                    1",
    "NAXIS1  =                    4",
    "EXTNAME = 'A/B'",
    "CHECKSUM= '0000000000000000'",
    "DATASUM = '999'",
]) + pad2880(b"\x01\x02\x03\x04")

# Issue #1734.
FILES["too_many_pixels"] = PRIMARY_EMPTY + make_header([
    "XTENSION= 'BINTABLE'",
    "BITPIX  =                    8",
    "NAXIS   =                    2",
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    "PCOUNT  =                    0",
    "GCOUNT  =                    1",
    "TFIELDS =                    1",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB(0)'",
    "ZIMAGE  =                    T",
    "ZTENSION= 'IMAGE'",
    "ZBITPIX =                   16",
    "ZNAXIS  =                    2",
    "ZNAXIS1 =              1000000",
    "ZNAXIS2 =              1000000",
    "ZTILE1  =              1000000",
    "ZTILE2  =              1000000",
    "ZCMPTYPE= 'NOCOMPRESS'",
]) + pad2880(b"\x00" * 8)

# Issue #1735.
FILES["too_many_axes"] = PRIMARY_EMPTY + make_header([
    "XTENSION= 'BINTABLE'",
    "BITPIX  =                    8",
    "NAXIS   =            999999999",
    "PCOUNT  =                    0",
    "GCOUNT  =                    1",
])

# Issue #1736.
FILES["short_row"] = PRIMARY_EMPTY + make_header([
    "XTENSION= 'BINTABLE'",
    "BITPIX  =                    8",
    "NAXIS   =                    2",
    "NAXIS1  =                    4",
    "NAXIS2  =                    1",
    "PCOUNT  =                    0",
    "GCOUNT  =                    1",
    "TFIELDS =                    1",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB(0)'",
    "ZIMAGE  =                    T",
    "ZBITPIX =                   16",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    2",
    "ZTILE1  =                    2",
    "ZCMPTYPE= 'NOCOMPRESS'",
]) + pad2880(b"\x00" * 4)

# Issue #1737.
q_row = struct.pack(">qq", 1 << 62, 0)
FILES["huge_descriptor"] = PRIMARY_EMPTY + make_header([
    "XTENSION= 'BINTABLE'",
    "BITPIX  =                    8",
    "NAXIS   =                    2",
    "NAXIS1  =                   16",
    "NAXIS2  =                    1",
    "PCOUNT  =                   16",
    "GCOUNT  =                    1",
    "TFIELDS =                    1",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1QK(16)'",
    "ZIMAGE  =                    T",
    "ZBITPIX =                   16",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    2",
    "ZTILE1  =                    2",
    "ZCMPTYPE= 'NOCOMPRESS'",
]) + pad2880(q_row + b"\x00" * 16)

# Issue #1738.
FILES["overflowing_axes"] = make_header([
    "SIMPLE  =                    T",
    "BITPIX  =                    8",
    "NAXIS   =                    2",
    "NAXIS1  =          10000000000",
    "NAXIS2  =          10000000000",
]) + PRIMARY_EMPTY

# Issue #1739.
plio_bad = struct.pack(">7H", 0, 7, 0, 8, 0, 0, 0) + struct.pack(">H", 0x5000)
plio_row = struct.pack(">ii", len(plio_bad) // 2, 0)
FILES["plio_before_first"] = PRIMARY_EMPTY + make_header([
    "XTENSION= 'BINTABLE'",
    "BITPIX  =                    8",
    "NAXIS   =                    2",
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    f"PCOUNT  =                    {len(plio_bad)}",
    "GCOUNT  =                    1",
    "TFIELDS =                    1",
    "TTYPE1  = 'COMPRESSED_DATA'",
    f"TFORM1  = '1PI({len(plio_bad)//2})'",
    "ZIMAGE  =                    T",
    "ZBITPIX =                   16",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    4",
    "ZTILE1  =                    4",
    "ZCMPTYPE= 'PLIO_1'",
]) + pad2880(plio_row + plio_bad)

# Issue #1740.
FILES["non_ascii_header"] = make_header([
    "SIMPLE  =                    T",
    "BITPIX  =                    8",
    "NAXIS   =                    1",
    "NAXIS1  =                    4",
    "EXTNAME = 'café'",
    "COMMENT  ééééé",
]) + pad2880(b"\x01\x02\x03\x04")

# Issue #1741.
FILES["text_zscale"] = PRIMARY_EMPTY + make_header([
    "XTENSION= 'BINTABLE'",
    "BITPIX  =                    8",
    "NAXIS   =                    2",
    "NAXIS1  =                    9",
    "NAXIS2  =                    1",
    "PCOUNT  =                    4",
    "GCOUNT  =                    1",
    "TFIELDS =                    2",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB(4)'",
    "TTYPE2  = 'ZSCALE'",
    "TFORM2  = '1A'",
    "ZIMAGE  =                    T",
    "ZBITPIX =                  -32",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    2",
    "ZTILE1  =                    2",
    "ZCMPTYPE= 'NOCOMPRESS'",
]) + pad2880(struct.pack(">ii", 4, 0) + b"A" + b"\x00\x00\x00\x01")

# Issue #1742.
FILES["missing_tform"] = PRIMARY_EMPTY + make_header([
    "XTENSION= 'BINTABLE'",
    "BITPIX  =                    8",
    "NAXIS   =                    2",
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    "PCOUNT  =                    0",
    "GCOUNT  =                    1",
    "TFIELDS =                    1",
    "ZIMAGE  =                    T",
    "ZBITPIX =                   16",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    2",
    "ZTILE1  =                    2",
    "ZCMPTYPE= 'NOCOMPRESS'",
]) + pad2880(b"\x00" * 8)

# Issue #1743.
big_i64 = zlib.compress(struct.pack(">qq", (1 << 63) - 1, -(1 << 63)), wbits=31)
FILES["largest_i64"] = PRIMARY_EMPTY + make_header([
    "XTENSION= 'BINTABLE'",
    "BITPIX  =                    8",
    "NAXIS   =                    2",
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    f"PCOUNT  =                    {len(big_i64)}",
    "GCOUNT  =                    1",
    "TFIELDS =                    1",
    "TTYPE1  = 'COMPRESSED_DATA'",
    f"TFORM1  = '1PB({len(big_i64)})'",
    "ZIMAGE  =                    T",
    "ZBITPIX =                   16",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    2",
    "ZTILE1  =                    2",
    "ZCMPTYPE= 'GZIP_1'",
]) + pad2880(struct.pack(">ii", len(big_i64), 0) + big_i64)

# Issue #1744.
FILES["infinite_setting"] = PRIMARY_EMPTY + make_header([
    "XTENSION= 'BINTABLE'",
    "BITPIX  =                    8",
    "NAXIS   =                    2",
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    "PCOUNT  =                    0",
    "GCOUNT  =                    1",
    "TFIELDS =                    1",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB(0)'",
    "ZIMAGE  =                    T",
    "ZBITPIX =                   16",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    2",
    "ZTILE1  =                    2",
    "ZCMPTYPE= 'NOCOMPRESS'",
    "ZNAME1  = 'BLOCKSIZE'",
    "ZVAL1   =                  inf",
]) + pad2880(b"\x00" * 8)

# Issue #1745.
bad = zlib.compress(b"\x01" * 10, wbits=31)
FILES["odd_tile_length"] = PRIMARY_EMPTY + make_header([
    "XTENSION= 'BINTABLE'",
    "BITPIX  =                    8",
    "NAXIS   =                    2",
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    f"PCOUNT  =                    {len(bad)}",
    "GCOUNT  =                    1",
    "TFIELDS =                    1",
    "TTYPE1  = 'COMPRESSED_DATA'",
    f"TFORM1  = '1PB({len(bad)})'",
    "ZIMAGE  =                    T",
    "ZBITPIX =                  -32",
    "ZNAXIS  =                    2",
    "ZNAXIS1 =                    2",
    "ZNAXIS2 =                    2",
    "ZTILE1  =                    2",
    "ZTILE2  =                    2",
    "ZCMPTYPE= 'GZIP_1'",
]) + pad2880(struct.pack(">ii", len(bad), 0) + bad)


def tile(cards, data):
    """A file of an empty primary HDU and the one-row table of a compressed image: `cards`,
    after those every table here has, and `data`, its row and its heap."""
    return PRIMARY_EMPTY + make_header([
        "XTENSION= 'BINTABLE'",
        "BITPIX  =                    8",
        "NAXIS   =                    2",
        "GCOUNT  =                    1",
        "ZIMAGE  =                    T",
        *cards,
    ]) + pad2880(bytes.fromhex(data))


# Issue #1790.
FILES["nan_zblank"] = tile([
    "NAXIS1  =                   32",
    "NAXIS2  =                    1",
    "PCOUNT  =                   16",
    "TFIELDS =                    4",
    "ZCMPTYPE= 'NOCOMPRESS'",
    "ZBITPIX =                  -32",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    4",
    "ZTILE1  =                    4",
    "ZQUANTIZ= 'NO_DITHER'",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB'",
    "TTYPE2  = 'ZSCALE'",
    "TFORM2  = '1D'",
    "TTYPE3  = 'ZZERO'",
    "TFORM3  = '1D'",
    "TTYPE4  = 'ZBLANK'",
    "TFORM4  = '1D'",
], (
    "00000010000000003ff000000000000000000000000000007ff8000000000000"
    "00000001000000020000000300000004"
))

# Issue #1791.
FILES["smallest_seed"] = tile([
    "NAXIS1  =                   24",
    "NAXIS2  =                    1",
    "PCOUNT  =                   16",
    "TFIELDS =                    3",
    "ZCMPTYPE= 'NOCOMPRESS'",
    "ZBITPIX =                  -32",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    4",
    "ZTILE1  =                    4",
    "ZQUANTIZ= 'SUBTRACTIVE_DITHER_1'",
    "ZDITHER0= -9223372036854775808",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB'",
    "TTYPE2  = 'ZSCALE'",
    "TFORM2  = '1D'",
    "TTYPE3  = 'ZZERO'",
    "TFORM3  = '1D'",
], "00000010000000003ff0000000000000000000000000000000000001000000020000000300000004")
FILES["largest_seed"] = tile([
    "NAXIS1  =                   24",
    "NAXIS2  =                    2",
    "PCOUNT  =                   32",
    "TFIELDS =                    3",
    "ZCMPTYPE= 'NOCOMPRESS'",
    "ZBITPIX =                  -32",
    "ZNAXIS  =                    2",
    "ZNAXIS1 =                    4",
    "ZTILE1  =                    4",
    "ZNAXIS2 =                    2",
    "ZTILE2  =                    1",
    "ZQUANTIZ= 'SUBTRACTIVE_DITHER_1'",
    "ZDITHER0=  9223372036854775807",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB'",
    "TTYPE2  = 'ZSCALE'",
    "TFORM2  = '1D'",
    "TTYPE3  = 'ZZERO'",
    "TFORM3  = '1D'",
], (
    "00000010000000003ff000000000000000000000000000000000001000000010"
    "3ff0000000000000000000000000000000000001000000020000000300000004"
    "00000005000000060000000700000008"
))

# Issue #1792.
FILES["plio_unknown_code"] = tile([
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    "PCOUNT  =                   18",
    "TFIELDS =                    1",
    "ZCMPTYPE= 'PLIO_1'",
    "ZBITPIX =                   16",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    4",
    "ZTILE1  =                    4",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB'",
], "00000012000000000000000700000009000000000000f0054004")

# Issue #1793.
FILES["rice_unused_bytes"] = tile([
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    "PCOUNT  =                   28",
    "TFIELDS =                    1",
    "ZCMPTYPE= 'RICE_1'",
    "ZBITPIX =                   32",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    4",
    "ZTILE1  =                    4",
    "ZNAME1  = 'BLOCKSIZE'",
    "ZVAL1   =                    4",
    "ZNAME2  = 'BYTEPIX'",
    "ZVAL2   =                    4",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB'",
], "0000001c0000000000000001d880000000000000008000000000800000000080")
FILES["rice_split_30"] = tile([
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    "PCOUNT  =                   30",
    "TFIELDS =                    1",
    "ZCMPTYPE= 'RICE_1'",
    "ZBITPIX =                   32",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    4",
    "ZTILE1  =                    4",
    "ZNAME1  = 'BLOCKSIZE'",
    "ZVAL1   =                    4",
    "ZNAME2  = 'BYTEPIX'",
    "ZVAL2   =                    4",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB'",
], "0000001e0000000000000001f8000000000000000001ffffffffffffffffffffffffffffffff")

# A blank HCOMPRESS_1 tile, whose 25 bytes may claim any size (pull request #3148).
FILES["blank_and_huge"] = tile([
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    "PCOUNT  =                   26",
    "TFIELDS =                    1",
    "ZCMPTYPE= 'HCOMPRESS_1'",
    "ZBITPIX =                   16",
    "ZNAXIS  =                    2",
    "ZNAXIS1 =                60000",
    "ZNAXIS2 =                60000",
    "ZTILE1  =                60000",
    "ZTILE2  =                60000",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB'",
], "0000001a00000000" + "dd990000ea600000ea60" + "00" * 16)

# A primary header that is not a FITS file's, before a compressed image that claims 18 TB.
FILES["not_simple_and_huge"] = tile([
    "NAXIS1  =                    8",
    "NAXIS2  =                    1",
    "PCOUNT  =                    8",
    "TFIELDS =                    1",
    "ZCMPTYPE= 'RICE_1'",
    "ZBITPIX =                   16",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =        9000000000000",
    "ZTILE1  =        9000000000000",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB'",
], "0000000800000000" + "00" * 8).replace(b"SIMPLE  =                    T", b"SIMPLE  =                    F")

# Floats whose dithering has lost the quotes of its name.
FILES["dither_without_quotes"] = tile([
    "NAXIS1  =                   24",
    "NAXIS2  =                    1",
    "PCOUNT  =                   16",
    "TFIELDS =                    3",
    "ZCMPTYPE= 'NOCOMPRESS'",
    "ZBITPIX =                  -32",
    "ZNAXIS  =                    1",
    "ZNAXIS1 =                    4",
    "ZTILE1  =                    4",
    "ZQUANTIZ= SUBTRACTIVE_DITHER_1",
    "ZDITHER0=                    1",
    "TTYPE1  = 'COMPRESSED_DATA'",
    "TFORM1  = '1PB'",
    "TTYPE2  = 'ZSCALE'",
    "TFORM2  = '1D'",
    "TTYPE3  = 'ZZERO'",
    "TFORM3  = '1D'",
], "00000010000000003ff0000000000000000000000000000000000001000000020000000300000004")


for name, data in FILES.items():
    with open(os.path.join(HERE, f"{name}.fits"), "wb") as f:
        f.write(data)

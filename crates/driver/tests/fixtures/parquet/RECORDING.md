# Recording the Parquet files again

The scripts that wrote the files of this directory, which [`README.md`](README.md) lists
with what each holds. The tests never run them, so that no test needs another library.

To record the `types_*` files and `types.csv` again, run this with polars in this directory:

```text
import csv, io, math, random, struct
import polars as pl

random.seed(7)
n = 120
words = ["", "a", "héllo", "日本語", "x,y", 'q"r', "line\nbreak", "long" * 20]


def maybe(value):
    return None if random.random() < 0.2 else value


def single(value):
    return struct.unpack("<f", struct.pack("<f", value))[0]


doubles = [0.0, -0.0, math.inf, -math.inf, 5e-324, 1.7976931348623157e308,
           2.2250738585072014e-308, 1.5e-310]
singles = [1.5, -0.0, 1e-45, 3.4028234663852886e38]
columns = {
    "f": [maybe(random.choice(doubles + [random.uniform(-1e6, 1e6)])) for _ in range(n)],
    "g": [single(random.choice(singles + [random.uniform(-1e3, 1e3)])) for _ in range(n)],
    "a": [maybe(random.randint(-128, 127)) for _ in range(n)],
    "b": [random.randint(-32768, 32767) for _ in range(n)],
    "c": [maybe(random.randint(-2**31, 2**31 - 1)) for _ in range(n)],
    "d": [maybe(random.choice([random.randint(-2**63, 2**63 - 1), 3])) for _ in range(n)],
    "p": [random.randint(0, 255) for _ in range(n)],
    "q": [maybe(random.randint(0, 65535)) for _ in range(n)],
    "r": [random.randint(0, 2**32 - 1) for _ in range(n)],
    "s": [maybe(random.choice([random.randint(0, 2**64 - 1), 7])) for _ in range(n)],
    "t": [maybe(random.random() < 0.5) for _ in range(n)],
    "u": [random.random() < 0.5 for _ in range(n)],
    "w": [maybe(random.choice(words)) for _ in range(n)],
    "x": [random.choice(words) + str(i % 7) for i in range(n)],
    "z": [None for _ in range(n)],
    "extra": [i for i in range(n)],
}
types = {
    "f": pl.Float64, "g": pl.Float32, "a": pl.Int8, "b": pl.Int16, "c": pl.Int32,
    "d": pl.Int64, "p": pl.UInt8, "q": pl.UInt16, "r": pl.UInt32, "s": pl.UInt64,
    "t": pl.Boolean, "u": pl.Boolean, "w": pl.String, "x": pl.String, "z": pl.Float64,
    "extra": pl.Int64,
}
frame = pl.DataFrame(columns, schema=types)
for codec in ("uncompressed", "snappy", "gzip", "zstd", "lz4"):
    frame.write_parquet(
        f"types_{codec}.parquet", compression=codec, row_group_size=50, data_page_size=64,
        statistics=False,
    )


def shown(name, value):
    if value is None:
        return "<none>"
    if name == "g":
        return str(pl.Series([value], dtype=pl.Float32).to_numpy()[0])
    return str(value)


out = io.StringIO()
writer = csv.writer(out, lineterminator="\n")
names = [name for name in columns if name != "extra"]
writer.writerow(names)
for row in range(n):
    writer.writerow([shown(name, columns[name][row]) for name in names])
open("types.csv", "w", newline="").write(out.getvalue())
```

The files of version 2 pages come from this script, saved as `pages.py` and run as
`python pages.py pages_v2.parquet 0` and `python pages.py pages_v2_gzip.parquet 2`, the
number being the codec:

```text
"""Writes a Parquet file with version 2 data pages by hand, for reader tests."""
import struct, sys, zlib

def varint(n):
    out = bytearray()
    while True:
        if n < 0x80:
            out.append(n); return bytes(out)
        out.append(n & 0x7F | 0x80); n >>= 7

def zigzag(n): return varint((n << 1) ^ (n >> 63))

class Struct:
    def __init__(self): self.out = bytearray(); self.last = 0
    def head(self, field, kind):
        delta = field - self.last
        self.out += bytes([delta << 4 | kind]) if 0 < delta < 16 else bytes([kind]) + zigzag(field)
        self.last = field
    def i32(self, field, value): self.head(field, 5); self.out += zigzag(value); return self
    def i64(self, field, value): self.head(field, 6); self.out += zigzag(value); return self
    def flag(self, field, value): self.head(field, 1 if value else 2); return self
    def text(self, field, value):
        raw = value.encode(); self.head(field, 8); self.out += varint(len(raw)) + raw; return self
    def struct(self, field, value): self.head(field, 12); self.out += value.done(); return self
    def items(self, field, kind, values):
        self.head(field, 9)
        if len(values) < 15: self.out += bytes([len(values) << 4 | kind])
        else: self.out += bytes([0xF0 | kind]) + varint(len(values))
        for value in values: self.out += value
        return self
    def done(self): return bytes(self.out) + b"\0"

def levels(valid):
    """Definition levels as bit-packed runs of the RLE hybrid, width 1."""
    groups = (len(valid) + 7) // 8
    bits = bytearray(groups)
    for i, there in enumerate(valid):
        if there: bits[i // 8] |= 1 << (i % 8)
    return varint(groups << 1 | 1) + bytes(bits)

def packed(numbers, width):
    """Bit-packed run of the RLE hybrid."""
    groups = (len(numbers) + 7) // 8
    total = 0
    for i, n in enumerate(numbers): total |= n << (i * width)
    return varint(groups << 1 | 1) + total.to_bytes(groups * width, "little")

def runs(numbers, width):
    """The numbers as repeated runs of the RLE hybrid, one for each stretch of equal ones."""
    out = bytearray(); i = 0
    while i < len(numbers):
        j = i
        while j < len(numbers) and numbers[j] == numbers[i]: j += 1
        out += varint((j - i) << 1) + numbers[i].to_bytes((width + 7) // 8, "little")
        i = j
    return bytes(out)

def page_v2(values, nulls, rows, encoding, level_bytes, body, codec, squeeze=True):
    stored = zlib.compress(body, wbits=31) if codec == 2 and squeeze else body
    inner = Struct().i32(1, values).i32(2, nulls).i32(3, rows).i32(4, encoding)
    inner.i32(5, len(level_bytes)).i32(6, 0)
    if not squeeze: inner.flag(7, False)
    head = Struct().i32(1, 3).i32(2, len(level_bytes) + len(body))
    head.i32(3, len(level_bytes) + len(stored)).struct(8, inner)
    return head.done() + level_bytes + stored, len(level_bytes) + len(body)

def dictionary_page(body, count, codec):
    stored = zlib.compress(body, wbits=31) if codec == 2 else body
    head = Struct().i32(1, 2).i32(2, len(body)).i32(3, len(stored))
    head.struct(7, Struct().i32(1, count).i32(2, 0))
    return head.done() + stored, len(body)

def write(path, codec):
    out = bytearray(b"PAR1"); chunks = []
    def chunk(name, kind, encodings, pages, count, dictionary=None):
        start = len(out); raw = 0; first = None
        if dictionary is not None:
            blob, size = dictionary; out.extend(blob); raw += size
            first = start
        data = len(out)
        for blob, size in pages: out.extend(blob); raw += size
        meta = Struct().i32(1, kind).items(2, 5, [zigzag(e) for e in encodings])
        meta.items(3, 8, [varint(len(name)) + name.encode()]).i32(4, codec).i64(5, count)
        meta.i64(6, raw).i64(7, len(out) - start).i64(9, data)
        if first is not None: meta.i64(11, first)
        chunks.append(Struct().i64(2, start).struct(3, meta).done())
    # n: optional int64 through a dictionary, two pages: bit-packed runs, then repeated ones
    table = [10, -20, 9007199254740993]
    first = [0, None, 1, 2, None, 0, 1]; second = [2, 2, None]
    pages = []
    for part, pack in ((first, True), (second, False)):
        valid = [v is not None for v in part]; held = [v for v in part if v is not None]
        body = bytes([2]) + (packed(held, 2) if pack else runs(held, 2))
        marks = levels(valid) if pack else runs([int(v) for v in valid], 1)
        pages.append(page_v2(len(part), valid.count(False), len(part), 8, marks, body, codec))
    plain = b"".join(struct.pack("<q", v) for v in table)
    chunk("n", 2, [0, 3, 8], pages, 10, dictionary_page(plain, 3, codec))
    # s: required text, PLAIN, two pages
    words = ["alpha", "", "héllo", "d,e", "x", "y", "z", "tail", "日本", "end"]
    pages = []
    for part in (words[:7], words[7:]):
        body = b"".join(struct.pack("<i", len(w.encode())) + w.encode() for w in part)
        pages.append(page_v2(len(part), 0, len(part), 0, b"", body, codec))
    chunk("s", 6, [0], pages, 10)
    # b: optional bool as RLE, one page
    flags = [True, None, False, True, True, None, False, False, True, None]
    valid = [v is not None for v in flags]; held = [int(v) for v in flags if v is not None]
    run = packed(held, 1)
    body = struct.pack("<i", len(run)) + run
    chunk("b", 0, [3], [page_v2(10, 3, 10, 3, levels(valid), body, codec)], 10)
    # x: optional float64, PLAIN, pages marked as not compressed
    numbers = [1.5, None, -0.0, 2.5e-300, None, 1e300, 3.0, None, 4.25, 5.0]
    pages = []
    for part in (numbers[:4], numbers[4:]):
        valid = [v is not None for v in part]
        body = b"".join(struct.pack("<d", v) for v in part if v is not None)
        nulls = valid.count(False)
        pages.append(page_v2(len(part), nulls, len(part), 0, levels(valid), body, codec, False))
    chunk("x", 5, [0, 3], pages, 10)
    def leaf(name, kind, repetition, text=False):
        element = Struct().i32(1, kind).i32(3, repetition).text(4, name)
        if text: element.i32(6, 0).struct(10, Struct().struct(1, Struct()))
        return element.done()
    schema = [Struct().text(4, "schema").i32(5, 4).done(), leaf("n", 2, 1), leaf("s", 6, 0, True),
              leaf("b", 0, 1), leaf("x", 5, 1)]
    group = Struct().items(1, 12, chunks).i64(2, len(out) - 4).i64(3, 10).done()
    footer = Struct().i32(1, 2).items(2, 12, schema).i64(3, 10).items(4, 12, [group])
    footer = footer.text(6, "baryon test fixture").done()
    out.extend(footer); out.extend(struct.pack("<i", len(footer))); out.extend(b"PAR1")
    open(path, "wb").write(out)

if __name__ == "__main__":
    write(sys.argv[1], int(sys.argv[2]))
```

`delta.parquet` and `delta.csv` come from this script, saved as `delta.py` beside the one
above saved as `pages.py`, and run as `python delta.py`:

```text
"""Writes `delta.parquet`, a file in the delta encodings and split byte streams, by hand,
and `delta.csv`, its values as CSV. Needs `pages.py` beside it and NumPy."""
import csv, io, random, struct
import numpy
from pages import Struct, levels, page_v2, varint, zigzag


def delta_packed(values, bits):
    """`DELTA_BINARY_PACKED`: blocks of 128 differences in 4 miniblocks of 32."""
    mask = (1 << bits) - 1
    half = 1 << (bits - 1)
    out = bytearray(varint(128) + varint(4) + varint(len(values)))
    out += zigzag(values[0] if values else 0)
    deltas = [((b - a + half) & mask) - half for a, b in zip(values, values[1:])]
    for start in range(0, len(deltas), 128):
        block = deltas[start:start + 128]
        least = min(block)
        out += zigzag(least)
        over = [(d - least) & mask for d in block]
        minis = [over[k:k + 32] for k in range(0, 128, 32)]
        out += bytes(max(v.bit_length() for v in mini) if mini else 0 for mini in minis)
        for mini in minis:
            if mini:
                width = max(v.bit_length() for v in mini)
                total = 0
                for k, value in enumerate(mini):
                    total |= value << (k * width)
                out += total.to_bytes(4 * width, "little")
    return bytes(out)


def split(raw, width):
    """`BYTE_STREAM_SPLIT`: byte 0 of every value, then byte 1 of every value, and on."""
    return b"".join(raw[part::width] for part in range(width))


random.seed(11)
rows = 300
low, high = -(2 ** 63), 2 ** 63 - 1
n = [random.choice([low, high, 0, random.randint(-1000, 1000), random.randint(low, high)])
     if random.random() > 0.15 else None for _ in range(rows)]
m = [random.choice([-(2 ** 31), 2 ** 31 - 1, 5, random.randint(-9, 9)]) for _ in range(rows)]
k = [7] * rows
stems = ["", "inter", "interval", "international", "日本", "日本語", "x"]
s = [random.choice(stems) + random.choice(["", "s", "ly", "-9"]) for _ in range(rows)]
t = [random.choice(stems) * random.randint(0, 3) if random.random() > 0.2 else None
     for _ in range(rows)]
x = [random.choice([0.0, -0.0, 1.5, 5e-324, 1.7976931348623157e308, random.uniform(-9, 9)])
     for _ in range(rows)]
y = [struct.unpack("<f", struct.pack("<f", random.uniform(-9, 9)))[0] for _ in range(rows)]

out = bytearray(b"PAR1")
chunks = []
schema = []


def column(name, kind, repetition, encoding, values, encode, text=False):
    """Adds a column chunk of two pages of version 2, the second three rows long."""
    start = len(out)
    raw = 0
    for part in (values[:-3], values[-3:]):
        valid = [v is not None for v in part]
        held = [v for v in part if v is not None]
        marks = levels(valid) if repetition == 1 else b""
        blob, size = page_v2(len(part), valid.count(False), len(part), encoding, marks,
                             encode(held), 0)
        out.extend(blob)
        raw += size
    meta = Struct().i32(1, kind).items(2, 5, [zigzag(encoding), zigzag(3)])
    meta.items(3, 8, [varint(len(name)) + name.encode()]).i32(4, 0).i64(5, len(values))
    meta.i64(6, raw).i64(7, len(out) - start).i64(9, start)
    chunks.append(Struct().i64(2, start).struct(3, meta).done())
    element = Struct().i32(1, kind).i32(3, repetition).text(4, name)
    if text:
        element.i32(6, 0).struct(10, Struct().struct(1, Struct()))
    schema.append(element.done())


def shared(values):
    """`DELTA_BYTE_ARRAY`: shared prefix lengths, rest lengths, then the rests."""
    raws = [v.encode() for v in values]
    prefixes, rests = [], []
    last = b""
    for value in raws:
        same = 0
        while same < min(len(last), len(value)) and last[same] == value[same]:
            same += 1
        prefixes.append(same)
        rests.append(value[same:])
        last = value
    lengths = delta_packed([len(r) for r in rests], 32)
    return delta_packed(prefixes, 32) + lengths + b"".join(rests)


def lengths(values):
    """`DELTA_LENGTH_BYTE_ARRAY`: the lengths, then the bytes."""
    raws = [v.encode() for v in values]
    return delta_packed([len(r) for r in raws], 32) + b"".join(raws)


column("n", 2, 1, 5, n, lambda held: delta_packed(held, 64))
column("m", 1, 0, 5, m, lambda held: delta_packed(held, 32))
column("k", 2, 0, 5, k, lambda held: delta_packed(held, 64))
column("s", 6, 0, 7, s, shared, True)
column("t", 6, 1, 6, t, lengths, True)
column("x", 5, 0, 9, x, lambda held: split(b"".join(struct.pack("<d", v) for v in held), 8))
column("y", 4, 0, 9, y, lambda held: split(b"".join(struct.pack("<f", v) for v in held), 4))
root = Struct().text(4, "schema").i32(5, len(schema)).done()
group = Struct().items(1, 12, chunks).i64(2, len(out) - 4).i64(3, rows).done()
footer = Struct().i32(1, 2).items(2, 12, [root] + schema).i64(3, rows).items(4, 12, [group])
footer = footer.text(6, "baryon test fixture").done()
out.extend(footer)
out.extend(struct.pack("<i", len(footer)))
out.extend(b"PAR1")
open("delta.parquet", "wb").write(out)

text = io.StringIO()
writer = csv.writer(text, lineterminator="\n")
writer.writerow(["n", "m", "k", "s", "t", "x", "y"])
for row in range(rows):
    cells = [n[row], m[row], k[row], s[row], t[row], x[row], str(numpy.float32(y[row]))]
    writer.writerow(["<none>" if cell is None else cell for cell in cells])
open("delta.csv", "w", newline="").write(text.getvalue())
```

And `other.parquet`:

```text
import datetime
from decimal import Decimal
import polars as pl

pl.DataFrame(
    {
        "when": [datetime.date(2026, 1, 2), datetime.date(2026, 1, 3), None],
        "stamp": [datetime.datetime(2026, 1, 2, 3, 4, 5)] * 3,
        "amount": [Decimal("1.25"), Decimal("2.50"), Decimal("3.75")],
        "items": [[1, 2], [], [3]],
        "count": [1, None, 3],
        "ratio": [0.5, None, 1.5],
        "label": ["a", "b", "c"],
        "big": [1, 300, -1],
    },
    schema={
        "when": pl.Date, "stamp": pl.Datetime("us"), "amount": pl.Decimal(10, 2),
        "items": pl.List(pl.Int64), "count": pl.Int64, "ratio": pl.Float64,
        "label": pl.String, "big": pl.Int64,
    },
).write_parquet("other.parquet", compression="snappy", statistics=False)
```

And `dates.parquet`:

```text
import datetime
from decimal import Decimal
import polars as pl

d = datetime.date
t = datetime.datetime
pl.DataFrame(
    {
        "day": [d(1970, 1, 1), d(2026, 1, 2), d(1969, 12, 31), d(1, 1, 1), d(9999, 12, 31)],
        "day_gap": [d(2026, 1, 2), None, d(1969, 12, 31), None, d(2000, 2, 29)],
        "ms": [
            t(1970, 1, 1), t(2026, 1, 2, 3, 4, 5, 678000), t(1969, 12, 31, 23, 59, 59, 999000),
            t(1, 1, 1), t(9999, 12, 31, 23, 59, 59),
        ],
        "us": [
            t(1970, 1, 1), t(2026, 1, 2, 3, 4, 5, 678901), t(1969, 12, 31, 23, 59, 59, 999999),
            t(1, 1, 1), t(9999, 12, 31, 23, 59, 59),
        ],
        "ns": [
            t(1970, 1, 1), t(2026, 1, 2, 3, 4, 5, 678901), t(1969, 12, 31, 23, 59, 59, 999999),
            t(1700, 1, 1), t(2200, 12, 31, 23, 59, 59),
        ],
        "us_gap": [t(2026, 1, 2, 3, 4, 5), None, None, t(1969, 12, 31, 23, 59, 59), t(2000, 2, 29)],
        "zone": [t(2026, 1, 2, 3, 4, 5)] * 5,
        "small": [
            Decimal("1.25"), Decimal("-2.50"), Decimal("0.00"), Decimal("99999.99"),
            Decimal("-99999.99"),
        ],
        "money": [
            Decimal("1.25"), Decimal("-2.50"), Decimal("0.10"), Decimal("12345678.90"),
            Decimal("0.30"),
        ],
        "money_gap": [Decimal("1.25"), None, Decimal("0.10"), None, Decimal("-0.01")],
        "units": [
            Decimal("1"), Decimal("-2"), Decimal("0"), Decimal("123456789012345678"), Decimal("7"),
        ],
        "huge": [Decimal("1.25")] * 5,
        "clock": [datetime.time(1, 2, 3)] * 5,
    },
    schema={
        "day": pl.Date, "day_gap": pl.Date, "ms": pl.Datetime("ms"), "us": pl.Datetime("us"),
        "ns": pl.Datetime("ns"), "us_gap": pl.Datetime("us"), "zone": pl.Datetime("us", "UTC"),
        "small": pl.Decimal(7, 2), "money": pl.Decimal(10, 2), "money_gap": pl.Decimal(10, 2),
        "units": pl.Decimal(18, 0), "huge": pl.Decimal(30, 2), "clock": pl.Time,
    },
).write_parquet("dates.parquet", compression="snappy", statistics=False)
```

And `decimals.parquet`:

```text
from decimal import Decimal
import polars as pl

D = Decimal
pl.DataFrame(
    {
        "price": pl.Series(
            [D("189.50"), D("-0.01"), D("0.10"), D("12345678901234567.89"), D("0.00"),
             D("-189.50")],
            dtype=pl.Decimal(20, 2),
        ),
        "price_gap": pl.Series(
            [D("1.25"), None, D("-2.50"), None, D("0.30"), None], dtype=pl.Decimal(20, 2)
        ),
        "huge": pl.Series(
            [
                D("1.0000000000"),
                D("-1.0000000000"),
                D("1234567890123456789012345678.0123456789"),
                D("-1234567890123456789012345678.0123456789"),
                D("0.0000000001"),
                D("18446744073709551616.0000000000"),
            ],
            dtype=pl.Decimal(38, 10),
        ),
        "tiny": pl.Series(
            [D("1E-30"), D("-1E-30"), D("0.5"), D("0.123456789012345678901234567890"),
             D("99999999.999999999999999999999999999999"), D("0")],
            dtype=pl.Decimal(38, 30),
        ),
        "whole": pl.Series(
            [D("0"), D("1"), D("-1"), D("99999999999999999999999999999999999999"),
             D("-99999999999999999999999999999999999999"), D("9007199254740993")],
            dtype=pl.Decimal(38, 0),
        ),
    }
).write_parquet("decimals.parquet", compression="snappy", statistics=False)
```

And `decimals_delta.parquet`, with pyarrow in this directory:

```text
import pyarrow.parquet as pq

table = pq.read_table("decimals.parquet")
pq.write_table(
    table,
    "decimals_delta.parquet",
    use_dictionary=False,
    column_encoding={name: "DELTA_BYTE_ARRAY" for name in table.column_names},
    compression="snappy",
    write_statistics=False,
)
assert pq.read_table("decimals_delta.parquet").equals(table)
```

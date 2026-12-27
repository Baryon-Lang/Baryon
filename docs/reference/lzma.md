# `lzma`

[What works and what is coming](status.md#compression) says which parts of this page the compiler
builds into programs yet. The other formats, and the byte arrays every one of them takes, are in
[Compression](compression.md).

xz files compress tighter than bzip2 and decompress faster; source archives, Linux packages and
many data releases ship as `.xz`. Baryon's `lzma` module keeps Python's name and reads xz files
and the older `.lzma` files, whole or through [`lzma.open`](#lzmaopen), and writes xz data with
[`lzma.compress`](#lzmacompress).

```python
import lzma
from zlib import crc32


def main() -> Raises[None, OSError]:
    table = lzma.decompress(Array.fromfile("level6.xz", u8))
    print(len(table), "bytes, CRC-32", crc32(table))
```

This reads `level6.xz`, a file Python's `lzma.compress` wrote from the table at the top of the
[Compression](compression.md) chapter, and prints `11600 bytes, CRC-32 1019181682`.

## `lzma.decompress`

`decompress(data)` gives the bytes the streams in `data` hold, joined, as Python's does. Like
Python's default, `FORMAT_AUTO`, it tells an xz file from a `.lzma` file by its first bytes. It
checks each block's CRC-32, CRC-64 or SHA-256, and the index and footer of each stream. As in
Python, bytes after the first stream that start no other stream are ignored. The `format`,
`memlimit` and `filters` arguments are not built yet, and neither are blocks with a filter
before LZMA2, such as the x86 branch filter some packages use.

Data Python refuses raises `OSError` with the kind `INVALID_DATA` and, in `strerror`, the
message Python's `LZMAError` carries:

| Data | Message |
| --- | --- |
| Empty, or a stream cut short | `Compressed data ended before the end-of-stream marker was reached` |
| Bytes that are neither format | `Input format not supported by decoder` |
| A header naming options liblzma cannot decode, or a filter Baryon does not decode yet | `Invalid or unsupported options` |
| Any damage, a wrong check included | `Corrupt input data` |

The decoder checks each part in the order liblzma checks it, so a damaged or cut file gets
Python's message: all of 4,563 damaged and cut files in tests did.

**Cost.** One pass over `data` and one over the output, which is copied each time its buffer
doubles. The probabilities take 7 to 50 KiB, and up to 12 MiB for a `.lzma` file with the
largest literal context. Decoding takes about three times the time Python's takes.

## `lzma.compress`

`compress(data, *, preset=6)` gives `data` as one xz stream with a CRC-64 check, which any xz
decoder reads, Python's `lzma` and the `xz` tool included. `preset` runs from 0, fastest, to 9,
and sets the dictionary, from 256 KiB at 0 to 8 MiB at 6 and 64 MiB at 9, as XZ Utils sets it.
A preset outside 0 to 9 raises `OSError` with the kind `INVALID_DATA` and Python's message,
`Invalid or unsupported options`. The `format`, `check` and `filters` arguments, and
`PRESET_EXTREME`, are not built.

The encoder works as XZ Utils' fast mode, which liblzma uses for presets 0 to 3: hash chains
find the longest match, and one step of lookahead decides between it, a match at one of the
last four distances, and a literal. Data that does not shrink is stored. Presets 0 to 3 come
within 3% of Python's size. For presets 4 to 9, liblzma searches for the cheapest way to code
the whole data, which Baryon does not do yet, so Baryon searches as at preset 3 with the
larger dictionary and its streams come out larger than Python's: about 28% larger on a 3.9 MB
table of numbers, about 4% larger on 2.4 MB of `float64` samples. The bytes are Baryon's own
([decision 0049](../decisions/0049-compression.md)); empty data and one byte give exactly
Python's stream.

**Cost.** Two passes over the data, plus the compressed copy, a 4 MiB hash table and 4 bytes
for each byte of the dictionary, up to the data's length. On the table above, presets 0 to 3
take about the time Python's take, and preset 6 takes 1.6 s where Python's takes 3.9 s.

## `lzma.open`

`open(filename, mode="rb", preset=6)` opens an xz or `.lzma` file and gives an `LZMAFile`, as
Python's does. Use it in `with`, which closes the file at the end of the block, however the
block ends, or call `f.close()` yourself.

```python
import lzma


def main() -> Raises[None, OSError | ValueError]:
    with lzma.open("table.txt.xz", "wb") as f:
        f.write(Array.fromfile("text.txt", u8))
    with lzma.open("table.txt.xz") as f:
        print(len(f.read()), "bytes")
```

This writes the 11,600-byte table as an xz file, reads it back and prints `11600 bytes`.

| Mode | What it does | When the file is there | When it is not |
| --- | --- | --- | --- |
| `"rb"` or `"r"`, the default | read an xz or `.lzma` file | reads it from the start | `OSError` `FILE_NOT_FOUND` |
| `"wb"` or `"w"` | write an xz file | empties it first | creates it |
| `"ab"` or `"a"` | write a new xz stream after the file's end | keeps what it holds | creates it |
| `"xb"` or `"x"` | write an xz file | `OSError` `FILE_EXISTS` | creates it |

| Method | Gives | What it does |
| --- | --- | --- |
| `f.read()` | `Array[u8, 1]` | the rest of the data |
| `f.read(size)` | `Array[u8, 1]` | the next `size` bytes, fewer at the end, none after it |
| `f.write(data)` | `int` | adds the bytes of `data`, an `Array[u8, 1]`, and gives how many |
| `f.close()` | `None` | writes the file out, for a file opened to write; a second call does nothing |
| `f.name` | `str` | the path the file was opened with |

- **Reading whole.** `open` reads the file's bytes, and the first `read` decompresses all of
  them with [`decompress`](#lzmadecompress), so the file and its data must both fit in memory.
  A file that is not xz or `.lzma` raises at that first `read`, as in Python, with the same
  messages.
- **Writing.** Data is compressed at `preset`, 0 to 9, as [`compress`](#lzmacompress) does it,
  with the same fast mode and the same sizes.
  - **Several streams.** Data is gathered a part at a time, the preset's dictionary and at
    least 4 MiB, and each part becomes one xz stream with a CRC-64 check. `xz`, Python and
    `decompress` read a file of several streams as the data of all of them joined. Python
    writes one stream for the whole file, so for data longer than a part Baryon's file is a few
    bytes longer and loses the matches that would reach back across a part.
  - **Memory.** Baryon cannot yet add bytes to the end of a file, so the streams stay in memory
    until `close` writes them, and `"ab"` reads the file's bytes in first. Writing needs memory
    for the compressed file and one part of data.
  - **Errors and limits.** A preset outside 0 to 9 raises `OSError` `INVALID_DATA` `Invalid or
    unsupported options` at `open`. `format`, `check` and `filters` are not built, and `preset`
    may be passed by position, where Python takes it by keyword only.
- **A dropped file is closed.** A file opened to write and dropped without `close()`, at the
  end of a function or when its variable is given a new value, is closed then and written out,
  as in CPython ([decision 0063](../decisions/0063-drop-hooks.md)). An error writing it there
  cannot be raised, so it ends the program with a panic; `with` or `close()` raises it instead.
- **Text modes.** `"rt"`, `"wt"`, `"at"` and `"xt"`, written as a literal, pick the text
  overload of `open` ([decision 0067](../decisions/0067-library-overloading.md), amendment of
  2026-12-05) and give an `LZMATextFile`, which reads and writes `str` as UTF-8 as the
  [gzip text modes](compression.md#text-modes) do: `read()`, `readline()`, `readlines()`,
  `for line in f:` and `write(text)`. It decodes the whole file at its first read.
- **Errors.** `read` on a file opened to write raises `OSError` `File not open for reading`,
  and `write` on one opened to read `File not open for writing`, Python's messages. Either on a
  closed file raises `ValueError` `I/O operation on closed file`. Any other mode written as a
  literal is a compile error that lists the modes; held in a variable, it raises `ValueError`
  `Invalid mode`, as in Python.

**Cost.** Writing a 4.8 MB text table, 200,000 rows of three numbers, took 0.39 s at preset 0,
where Python took 0.30 s, and 2.0 s at preset 6, where Python took 5.4 s, each built with
`--release` on a Linux x86_64 server. At preset 0 the file was the size of Python's; at preset 6
it was 17% larger, until the optimal parser of roadmap row 3.27.12 is built.

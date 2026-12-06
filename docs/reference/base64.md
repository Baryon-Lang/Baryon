# Base64

[What builds today](status.md#compression) says which parts of this chapter the compiler builds
into programs yet.

Base64 writes bytes as text of 64 printable ASCII characters, four characters for every three
bytes (RFC 4648). It carries binary data where only text may go: images inside HTML, SVG and
JSON, keys and checksums in configuration files, and FITS and VOTable cells. The `base64` module
has Python's names and gives Python 3.13's bytes, byte for byte, written in Baryon itself.

| Function | What it gives |
| --- | --- |
| [`b64encode(s, altchars=None)`](#b64encode) | `s` in base64, padded with `=` |
| [`b64decode(s, altchars=None, validate=False)`](#b64decode) | The bytes the base64 text `s` stands for |
| [`urlsafe_b64encode(s)`, `urlsafe_b64decode(s)`](#the-url-safe-and-standard-pairs) | The same, with `-` and `_` in place of `+` and `/` |
| [`standard_b64encode(s)`, `standard_b64decode(s)`](#the-url-safe-and-standard-pairs) | `b64encode(s)` and `b64decode(s)` |

As in [`zlib`](compression.md), bytes are `Array[u8, 1]` where Python has `bytes`, and text to
decode is its ASCII bytes. `text.encode()` gives a `str`'s bytes and `data.decode()` gives the
text back ([strings](types.md#indexing-slicing-and-methods)).

```python
from base64 import b64decode, b64encode


def main() -> Raises[None, ValueError]:
    encoded = b64encode("Baryon".encode())
    print(encoded.decode())
    print(b64decode(encoded).decode())
```

This prints `QmFyeW9u`, then `Baryon`.

## `b64encode`

`b64encode(s, altchars=None)` gives the bytes `s` in base64 with no newline. Each three bytes
become four characters from `A` to `Z`, `a` to `z`, `0` to `9`, `+` and `/`; a last group of one
or two bytes is padded to four characters with `=`, so the result's length is always a multiple
of four. `altchars`, two bytes, replace `+` and `/`.

```python
from base64 import b64encode


def main() -> Raises[None, ValueError]:
    print(b64encode("foob".encode()).decode())
    print(b64encode("ÿþ?".encode(), altchars="*.".encode()).decode())
```

This prints `Zm9vYg==`, then `w7.Dvj8=`.

## `b64decode`

`b64decode(s, altchars=None, validate=False)` gives the bytes the base64 text `s` stands for.
`altchars`, two bytes, are read as `+` and `/`; `+` and `/` themselves are still read, as in
Python.

With `validate=False`, the default, a byte outside the alphabet, such as a newline or a space,
is skipped, and so is padding that does not end a group. Data after padding is read on as part
of the same group, as Python 3.13 reads it: `Zg==Zg==` gives the bytes `66 06 60`. With
`validate=True` each of those raises `ValueError` instead.

```python
from base64 import b64decode


def main():
    for text in ["Zm9v\nYmFy", "Zm9", "Zm9v YmFy"]:
        try:
            print(b64decode(text.encode(), validate=True).decode())
        except ValueError as error:
            print(error.message)
```

This prints `Only base64 data is allowed`, then `Incorrect padding`, then
`Only base64 data is allowed`.

## The URL-safe and standard pairs

`urlsafe_b64encode(s)` gives `b64encode(s)` with `-` and `_` in place of `+` and `/`, the
alphabet RFC 4648 gives for URLs and file names; the padding stays. `urlsafe_b64decode(s)`
reads `-` and `_` as `+` and `/`, still reads `+` and `/`, and skips bytes outside the
alphabet. `standard_b64encode(s)` and `standard_b64decode(s)` are `b64encode(s)` and
`b64decode(s)`.

## Errors

Text that is not base64 raises `ValueError` with the message Python's `binascii.Error` carries:

| Message | When |
| --- | --- |
| `Incorrect padding` | The last group has two or three characters and too few `=` after them |
| `Invalid base64-encoded string: number of data characters (N) cannot be 1 more than a multiple of 4` | The last group has one character, which no bytes encode to |
| `Only base64 data is allowed` | With `validate=True`, a byte outside the alphabet |
| `Leading padding not allowed` | With `validate=True`, the text starts with `=` |
| `Excess padding not allowed` | With `validate=True`, an `=` where no group needs one |
| `Excess data after padding` | With `validate=True`, data after a group's padding |
| `Discontinuous padding not allowed` | With `validate=True`, data in the middle of a group's padding |

An `altchars` of another length than two panics.

## Cost

Each function makes one pass over `s` and one new array for the result. Encoding gives four
bytes for every three; decoding gives three for every four characters.

## Differences from Python

| Python | Baryon | Why |
| --- | --- | --- |
| A bad text raises `binascii.Error` | It raises `ValueError` with the same message, and there is no `binascii.Error` to catch by name | `binascii.Error` is a subclass of `ValueError`, and Baryon has no error subclasses |
| An `altchars` of another length than two fails an `assert`, raising `AssertionError` | It panics | A wrong `altchars` is a mistake in the program, not in its data |
| The functions take and give `bytes`; the decoders also take an ASCII `str` | They take and give `Array[u8, 1]`; a `str` goes through `text.encode()` first | Baryon has no `bytes` type yet |
| The module also has `b32encode`, `b16encode`, `a85encode`, `b85encode`, `encodebytes` and the file functions `encode` and `decode` | Not built yet | Row 3.29.1 covers the base64 functions alone |

Python before 3.13 stopped reading at the first padding that ends a group when `validate` was
false, so `Zg==Zg==` gave the one byte `66`. Baryon follows Python 3.13.

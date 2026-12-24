# Base64

[What works and what is coming](status.md#compression) says which parts of this chapter the compiler
builds into programs yet.

Base64 writes bytes as text of 64 printable ASCII characters, four characters for every three
bytes (RFC 4648). It carries binary data where only text may go: images inside HTML, SVG and
JSON, keys and checksums in configuration files, and FITS and VOTable cells. The `base64` module
has Python's names and gives Python 3.13's bytes, byte for byte, written in Baryon itself.
Base32 and base16, the same idea with 32 and 16 characters, are there too, and so are the
three base85 encodings, which spend five characters on every four bytes.

| Function | What it gives |
| --- | --- |
| [`b64encode(s, altchars=None)`](#b64encode) | `s` in base64, padded with `=` |
| [`b64decode(s, altchars=None, validate=False)`](#b64decode) | The bytes the base64 text `s` stands for |
| [`urlsafe_b64encode(s)`, `urlsafe_b64decode(s)`](#the-url-safe-and-standard-pairs) | The same, with `-` and `_` in place of `+` and `/` |
| [`standard_b64encode(s)`, `standard_b64decode(s)`](#the-url-safe-and-standard-pairs) | `b64encode(s)` and `b64decode(s)` |
| [`b32encode(s)`, `b32decode(s, casefold=False, map01=None)`](#base32) | Base32: eight characters from `A` to `Z` and `2` to `7` for every five bytes |
| [`b32hexencode(s)`, `b32hexdecode(s, casefold=False)`](#base32) | Base32 with the alphabet `0` to `9` and `A` to `V` |
| [`b16encode(s)`, `b16decode(s, casefold=False)`](#base16) | Base16: two uppercase hexadecimal digits for each byte |
| [`a85encode(b, *, foldspaces=False, wrapcol=0, pad=False, adobe=False)`, `a85decode(b, *, foldspaces=False, adobe=False, ignorechars=None)`](#ascii85) | Ascii85, as `btoa`, PostScript and PDF write it: five characters for every four bytes |
| [`b85encode(b, pad=False)`, `b85decode(b)`](#base85-and-z85) | Base85 with the alphabet of Git's binary patches |
| [`z85encode(s)`, `z85decode(s)`](#base85-and-z85) | ZeroMQ's Z85, new in Python 3.13 |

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

## Base32

`b32encode(s)` gives eight characters for every five bytes, from the alphabet `A` to `Z` and
`2` to `7`; a last group of one to four bytes is padded with `=` to eight characters.
`b32hexencode(s)` does the same with the alphabet `0` to `9` and `A` to `V` (RFC 4648 section
7), whose text sorts in the same order as the bytes it stands for.

`b32decode(s, casefold=False, map01=None)` and `b32hexdecode(s, casefold=False)` read them back.
The length of `s` must be a multiple of 8, and the `=` at its end must number 0, 1, 3, 4 or 6.
Every other byte must be in the alphabet; there is no `validate=False` that skips bytes, as
`b64decode` has. With `casefold=True` lowercase letters are read as uppercase. `map01`, one byte
and only for `b32decode`, reads the digit `0` as the letter `O` and the digit `1` as that byte,
usually `L` or `I`, for text a person copied by hand (RFC 4648 section 2.4).

```python
from base64 import b32decode, b32encode


def main() -> Raises[None, ValueError]:
    print(b32encode("foob".encode()).decode())
    print(b32decode("mzxw6yq=".encode(), casefold=True).decode())
```

This prints `MZXW6YQ=`, then `foob`.

## Base16

`b16encode(s)` gives two uppercase hexadecimal digits for each byte, and `b16decode(s,
casefold=False)` reads them back. Only `0` to `9` and `A` to `F` are read, and with
`casefold=True` `a` to `f` too.

```python
from base64 import b16decode, b16encode


def main() -> Raises[None, ValueError]:
    print(b16encode("foo".encode()).decode())
    print(b16decode("666f6f".encode(), casefold=True).decode())
```

This prints `666F6F`, then `foo`.

## Ascii85

`a85encode(b, *, foldspaces=False, wrapcol=0, pad=False, adobe=False)` reads the bytes four at
a time as a big-endian number and writes it as five digits in base 85, the characters `!` to
`u`. Four zero bytes are written as the one character `z`. The keywords:

- `foldspaces=True` writes four spaces as `y`, as `btoa` does; PDF does not read it.
- `wrapcol`, when not 0, puts a newline after every `wrapcol` characters, at least 1, or 2 with
  `adobe`.
- `pad=True` keeps the characters of the zero bytes that fill out the last group, so the length
  is a multiple of 5.
- `adobe=True` frames the text in `<~` and `~>`, as PostScript writes it.

`a85decode(b, *, foldspaces=False, adobe=False, ignorechars=None)` reads it back. With
`adobe=True` the text must end with `~>`, and a `<~` at its start is passed over. Bytes in
`ignorechars` are skipped; `None` stands for Python's default, the ASCII whitespace
`b' \t\n\r\v'`.

```python
from base64 import a85decode, a85encode


def main() -> Raises[None, ValueError]:
    encoded = a85encode("Baryon".encode(), adobe=True)
    print(encoded.decode())
    print(a85decode(encoded, adobe=True).decode())
```

This prints `<~6=Fn[Df,~>`, then `Baryon`.

## Base85 and Z85

`b85encode(b, pad=False)` is the same scheme with the alphabet `0` to `9`, `A` to `Z`, `a` to
`z` and `` !#$%&()*+-;<=>?@^_`{|}~ ``, the one Git's binary patches use, and no `z` shorthand.
`pad` works as for `a85encode`. `b85decode(b)` reads it back, every byte in the alphabet.

`z85encode(s)` and `z85decode(s)` are ZeroMQ's Z85, base85 with an alphabet that leaves out
quotes and backslash so the text fits in source code. Python added them in 3.13.

```python
from base64 import z85decode, z85encode


def main() -> Raises[None, ValueError]:
    print(z85encode("Baryon".encode()).decode())
    print(z85decode("lsB[Wz/b".encode()).decode())
```

This prints `lsB[Wz/b`, then `Baryon`.

## Errors

Text that is not base64, base32 or base16 raises `ValueError` with the message Python's
`binascii.Error` carries:

| Message | When |
| --- | --- |
| `Incorrect padding` | The last group has two or three characters and too few `=` after them |
| `Invalid base64-encoded string: number of data characters (N) cannot be 1 more than a multiple of 4` | The last group has one character, which no bytes encode to |
| `Only base64 data is allowed` | With `validate=True`, a byte outside the alphabet |
| `Leading padding not allowed` | With `validate=True`, the text starts with `=` |
| `Excess padding not allowed` | With `validate=True`, an `=` where no group needs one |
| `Excess data after padding` | With `validate=True`, data after a group's padding |
| `Discontinuous padding not allowed` | With `validate=True`, data in the middle of a group's padding |
| `Incorrect padding` | From `b32decode` and `b32hexdecode`: a length that is not a multiple of 8, or a number of `=` at the end other than 0, 1, 3, 4 or 6 |
| `Non-base32 digit found` | From `b32decode` and `b32hexdecode`: a byte outside the alphabet, `=` in the middle included |
| `Non-base16 digit found` | From `b16decode`: a byte other than a hexadecimal digit of the right case |
| `Odd-length string` | From `b16decode`: an odd number of digits |

The base85 decoders raise `ValueError` in Python too, with these messages:

| Message | When |
| --- | --- |
| `Non-Ascii85 digit found: C` | From `a85decode`: the character `C` outside `!` to `u` that is not `z`, a `y` with `foldspaces`, or in `ignorechars` |
| `z inside Ascii85 5-tuple`, `y inside Ascii85 5-tuple` | From `a85decode`: a `z`, or a `y` with `foldspaces`, in the middle of a group |
| `Ascii85 overflow` | From `a85decode`: a group of five worth more than four bytes |
| `Ascii85 encoded byte sequences must end with b'~>'` | From `a85decode` with `adobe=True` |
| `bad base85 character at position N` | From `b85decode`: the byte at `N` is outside the alphabet |
| `base85 overflow in hunk starting at byte N` | From `b85decode`: the group at `N` is worth more than four bytes |
| `bad z85 character at position N`, `z85 overflow in hunk starting at byte N` | The same from `z85decode` |

An `altchars` of another length than two panics, and so does a `map01` of another length than
one.

## Cost

Each function makes one pass over `s` and one new array for the result. Base64 encoding gives
four bytes for every three, base32 eight for every five, base16 two for every one and base85
five for every four; decoding gives the inverse. `b32decode` and `b16decode` make one more
array the size of `s`.

## Differences from Python

| Python | Baryon | Why |
| --- | --- | --- |
| A bad text raises `binascii.Error` | It raises `ValueError` with the same message, and there is no `binascii.Error` to catch by name | `binascii.Error` is a subclass of `ValueError`, and Baryon has no error subclasses |
| An `altchars` of another length than two, or a `map01` of another length than one, fails an `assert`, raising `AssertionError` | It panics | A wrong `altchars` or `map01` is a mistake in the program, not in its data |
| The functions take and give `bytes`; the decoders and `map01` also take an ASCII `str` | They take and give `Array[u8, 1]`; a `str` goes through `text.encode()` first | Baryon has no `bytes` type yet |
| `a85decode`'s `ignorechars` defaults to `b' \t\n\r\v'` | It defaults to `None`, which stands for those five bytes | A default that is an array would be made again at each call |
| The module also has `encodebytes`, `decodebytes` and the file functions `encode` and `decode` | Not built yet | Rows 3.29.1 to 3.29.3 cover the encodings themselves |

Python before 3.13 stopped reading at the first padding that ends a group when `validate` was
false, so `Zg==Zg==` gave the one byte `66`. Baryon follows Python 3.13.

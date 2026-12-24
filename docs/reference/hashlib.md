# Digests: `hashlib`

[What works and what is coming](status.md#compression) says which parts of this chapter the compiler
builds into programs yet.

A digest is a short number worked out from any amount of data, so that data with one bit changed
has another digest. Two files with the same digest hold the same bytes, in practice, so a digest
printed beside a download shows whether it arrived whole, and one in an XISF image shows whether
the file was damaged. The `hashlib` module has Python's names and gives Python's digests.

| Function | The digest | Use |
| --- | --- | --- |
| `sha256(data=None)` | SHA-256, 32 bytes | The usual choice, and what most download pages print |
| `sha512(data=None)` | SHA-512, 64 bytes | Formats that ask for it |
| `sha1(data=None)` | SHA-1, 20 bytes | Old formats alone: two files with one SHA-1 can be made on purpose |
| `md5(data=None)` | MD5, 16 bytes | Finding equal files, and sums that others wrote as MD5 |

Each gives a `Hash`, to which more data can be added:

| Member | What it gives |
| --- | --- |
| `h.update(data)` | Adds `data` after the data so far |
| `h.hexdigest()` | The digest of all data so far, as text of two hexadecimal digits a byte |
| `h.digest()` | The digest as bytes, an `Array[u8, 1]` |
| `h.copy()` | A second `Hash` of the same data so far, to go on from separately |
| `h.name`, `h.digest_size`, `h.block_size` | `"sha256"`, 32 and 64 for SHA-256: the algorithm, the bytes in its digest, and the bytes it takes at a time |

As in [`zlib`](compression.md), bytes are `Array[u8, 1]` where Python has `bytes`;
`text.encode()` gives a `str`'s bytes.

```python
from hashlib import sha256


def main():
    print(sha256("abc".encode()).hexdigest())
    h = sha256()
    for piece in ["a", "b", "c"]:
        h.update(piece.encode())
    print(h.hexdigest() == sha256("abc".encode()).hexdigest(), h.digest_size)
```

This prints `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`, then `True 32`.

`md5` is for finding equal files, not for security: anyone can make two files with one MD5 on
purpose, in seconds. Where someone could want to fool the program, use `sha256`.

None of these is a way to store passwords: they are quick, so guesses are quick to try.

## Cost

`update` reads whole blocks where they lie and keeps at most one block, so a file read in pieces
needs only a piece's memory. A `--release` build works through about this much a second on one
core, beside Python's `hashlib`, which calls OpenSSL, on the same machine:

| Algorithm | Baryon | Python |
| --- | --- | --- |
| `sha256`, with the processor's instructions | 1,300 MB | 1,100 MB |
| `sha256`, without them | 200 MB | |
| `md5` | 600 MB | 660 MB |
| `sha1`, with the processor's instructions | 1,200 MB | 1,100 MB |
| `sha1`, without them | 310 MB | |
| `sha512` | 410 MB | 690 MB |

`sha256` and `sha1` use the processor's own instructions where it has them: AMD processors since
2017, Intel's since about 2019 and every Apple one. It asks the processor when the program runs, so
one executable works on all, with the same digests. Bytes that do not lie side by side, as in
`data[::2]`, are worked without them, and `sha512` takes twice as long for such bytes. `sha512` is
behind OpenSSL, which has it in assembly for each kind of processor; where you may choose, `sha256`
serves the same uses and is three times as fast.

## Differences from Python

| Python | Baryon | Why |
| --- | --- | --- |
| `sha256(b"abc")` | `sha256("abc".encode())` | Baryon has no `bytes` type yet |
| `sha256(data, usedforsecurity=False)` | `sha256(data)` | There is no mode in which an algorithm is blocked |
| `sha224`, `sha384`, `sha3_256`, `blake2b` and the rest, `new(name)`, `file_digest`, `pbkdf2_hmac`, `scrypt` | Not built yet | Roadmap 1.13.22 and 1.7.138 cover what XISF files and scripts that look for equal files use |

## Validation

MD5, SHA-1, SHA-256 and SHA-512 of data of 101 lengths up to 257 bytes, and of 5,000 bytes added in
pieces of nine sizes from 1 byte up, are Python 3.13's. SHA-1 and SHA-256 with and without the
processor's instructions, and SHA-512 for bytes side by side and apart, give the same digest for
every length up to 300 bytes.

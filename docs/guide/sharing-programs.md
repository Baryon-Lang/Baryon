# Sharing a program you built

`baryon build --release` writes one file that runs by itself. Baryon's license lets you give it away
or sell it, with or without your source. In return, some notices have to go with it, because the
file holds more than your code: the runtime, and each part of the library your program imports, are
compiled into it.

This page says what Baryon knows about its own parts. It is not legal advice.

Say this is your program:

File `falling/main.byn`:

```python
from math import sqrt


def main():
    height = 20.0
    print(f"It lands after {sqrt(2.0 * height / 9.81):.2f} s.")
```

This command writes the file you can share, `lands`. It runs without Baryon on other computers with
the same kind of processor and operating system:

```text
$ baryon build --release falling lands
built lands from 1 file(s)
```

On Linux, build on the oldest system that the program should run on. The file uses the C library of
the computer it runs on, glibc, and may ask for one as new as the one it was built with. Built on
Ubuntu 24.04, a program that takes the remainder of two floats, `x % y`, stops on Ubuntu 22.04 with
``version `GLIBC_2.38' not found``, and one that starts other programs with
[`subprocess`](../reference/subprocess.md) stops there in the same way. One that opens a window
stops on Red Hat Enterprise Linux 9, whose glibc is 2.34, unless it was built there. No program runs
on a Linux older than [Baryon itself needs](install.md), with glibc 2.34. A program built with
[`--blas`](../reference/commands.md#matrix-products-through-blas) or that opens a
[window](../reference/window.md) needs a library on that computer too, which those pages name.

## The short answer

Put these four files beside your program, in a folder such as `licenses`. The first three are in the
folder you unpacked Baryon from, next to `baryon`:

| File | Covers |
| --- | --- |
| `LICENSE-MIT` or `LICENSE` | Baryon itself. You choose which of the two licenses to use it under. A program that imports `byplot` takes `LICENSE` along in any case: some of its colors are under that license too |
| `THIRD-PARTY-NOTICES.md` | Code from other projects that Baryon's library was ported from, such as SciPy's |
| `CRATE-LICENSES.md` | The Rust libraries in the runtime |
| Your own license | Your code, under any terms you like |

Together they cover every program, whatever it imports, so you never have to work out which notice
belongs to which import. For an app with a window, an "About" page that shows the same texts does
the job. For a web service that only you run, you give nobody a copy, so there is nothing to add.

Take the files from the release you build with. If you built Baryon from source, the first two are
in the repository, and `cargo xtask crate-licenses CRATE-LICENSES.md` writes the third. The files of
0.5.0 and before lack several notices, among them those of LAPACK, which `linalg` needs, the HDF5
library, which `h5by` needs, MINPACK, which `curve_fit` and `least_squares` need, matplotlib, which
`byplot` needs, and Python, which `argparse`, `base64` and others need. Use the
[`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md) of a later release.

## If your program has documentation

MINPACK's notice asks for one sentence in the documentation, if there is any. A program that uses
`curve_fit`, `least_squares`, `root` or `fsolve`, or fits a model with AstroBaryon or
Photutils-Baryon, should say:

> This product includes software developed by the University of Chicago, as Operator of Argonne
> National Laboratory.

## What is in a program

Two things are in every program: the runtime, with parts of LLVM's C library, tables from the
Unicode Character Database and steps from NumPy, and your code. The rest comes in with what you
import:

| Your program imports | Notices in `THIRD-PARTY-NOTICES.md` |
| --- | --- |
| Nothing, or only `fft` | [LLVM's C library](../../THIRD-PARTY-NOTICES.md#llvms-c-library), [Unicode](../../THIRD-PARTY-NOTICES.md#the-unicode-character-database), [NumPy](../../THIRD-PARTY-NOTICES.md#numpy) |
| `linalg` | [LAPACK](../../THIRD-PARTY-NOTICES.md#lapack) and [JAMA](../../THIRD-PARTY-NOTICES.md#jama-and-eispack) |
| Nothing for it, but calls `read_parquet` | [zlib](../../THIRD-PARTY-NOTICES.md#zlib) and [Zstandard](../../THIRD-PARTY-NOTICES.md#zstandard) |
| Nothing for it, but reads or writes `.npz` files | [zlib](../../THIRD-PARTY-NOTICES.md#zlib) and [miniz](../../THIRD-PARTY-NOTICES.md#miniz) |
| `h5by`, `netCDF4` | [The HDF5 library](../../THIRD-PARTY-NOTICES.md#the-hdf5-library), [h5py](../../THIRD-PARTY-NOTICES.md#h5py), [zlib](../../THIRD-PARTY-NOTICES.md#zlib) and [miniz](../../THIRD-PARTY-NOTICES.md#miniz) |
| `zlib`, `gzip`, `bz2`, `lzma`, `compression.zstd` | [zlib](../../THIRD-PARTY-NOTICES.md#zlib), [miniz](../../THIRD-PARTY-NOTICES.md#miniz), [Zstandard](../../THIRD-PARTY-NOTICES.md#zstandard), [bzip2](../../THIRD-PARTY-NOTICES.md#bzip2) and [XZ Utils](../../THIRD-PARTY-NOTICES.md#xz-utils) |
| `xml.etree.ElementTree` | [Expat](../../THIRD-PARTY-NOTICES.md#expat) |
| `math`, complex numbers, `argparse`, `base64`, `calendar`, `colorsys`, `datetime`, `statistics`, `textwrap` or `urllib.parse` | [Python's standard library](../../THIRD-PARTY-NOTICES.md#pythons-standard-library) |
| `re` | [Python's regular expression parser](../../THIRD-PARTY-NOTICES.md#pythons-regular-expression-parser), whose notice is Secret Labs' and whose license is CNRI's |
| `optimize` | [MINPACK](../../THIRD-PARTY-NOTICES.md#minpack), [LAPACK](../../THIRD-PARTY-NOTICES.md#lapack) and SciPy |
| `cluster`, `interpolate`, `integrate`, `ndimage`, `spatial`, `signal`, `stats` | SciPy, whose text is under [FITPACK](../../THIRD-PARTY-NOTICES.md#scipys-fitpack-in-c); for `interpolate` and `integrate`, [LAPACK](../../THIRD-PARTY-NOTICES.md#lapack) too; for `integrate`, [QUADPACK](../../THIRD-PARTY-NOTICES.md#quadpack) and [ODEPACK](../../THIRD-PARTY-NOTICES.md#odepacks-lsoda-by-way-of-scipy) too |
| `random` | [NumPy's random numbers](../../THIRD-PARTY-NOTICES.md#numpys-random-numbers), and for `Random` [Python's standard library](../../THIRD-PARTY-NOTICES.md#pythons-standard-library) and [the Mersenne Twister](../../THIRD-PARTY-NOTICES.md#the-mersenne-twister) |
| `byplot` | [matplotlib](../../THIRD-PARTY-NOTICES.md#matplotlib), with ColorBrewer's colors, [DejaVu Sans](../../THIRD-PARTY-NOTICES.md#dejavu-sans), the font in the plots, and for the files it saves [zlib](../../THIRD-PARTY-NOTICES.md#zlib) and [miniz](../../THIRD-PARTY-NOTICES.md#miniz) |
| `images` | [Pillow](../../THIRD-PARTY-NOTICES.md#pillow), [zlib](../../THIRD-PARTY-NOTICES.md#zlib) and [miniz](../../THIRD-PARTY-NOTICES.md#miniz), and for `images.analysis` [scikit-image](../../THIRD-PARTY-NOTICES.md#scikit-image) and [PyWavelets](../../THIRD-PARTY-NOTICES.md#pywavelets) |
| `astrobaryon`, `erfa` | [ERFA](../../THIRD-PARTY-NOTICES.md#erfa), [AstroPy](../../THIRD-PARTY-NOTICES.md#astropys-time-units-statistics-and-convolution) and the sections after it |
| `photutils` | [Photutils](../../THIRD-PARTY-NOTICES.md#photutils), and those of AstroPy and SciPy |

A module can import others, so the table is a guide and not a full list. That is why the short
answer is to ship the whole file. Every license in it allows commercial use and closed source.

## Sharing the source instead

Someone who builds your source with their own Baryon gets the notices with it, so a repository of
`.byn` files needs your license alone. If you copy a library file into it, copy its notice too.

# Data files

[What works and what is coming](status.md#data-files) says which parts of this chapter the compiler
builds into programs yet.

Data comes in files other programs wrote and goes out in files other programs read. Baryon reads
and writes arrays with NumPy's names and NumPy's bytes, as `Array` functions beside
[`Array.fromfile`](files-and-processes.md#array-files)
([decision 0043](../decisions/0043-array-data-files.md)): a program moved from NumPy changes
`numpy.` to `Array.` and gets the same numbers. FITS files keep AstroPy's names, in a `fits`
module ([decision 0044](../decisions/0044-fits-images-and-headers.md)), NetCDF files keep
Unidata's `netCDF4` names ([decision 0047](../decisions/0047-netcdf-classic-files.md)), and
HDF5 files keep h5py's names ([decision 0052](../decisions/0052-hdf5-files.md)).

[Tables and files](../guide/tables-and-files.md) in the guide reads a table from each kind of file,
one short program each.

| Format | Read | Write |
| --- | --- | --- |
| [Text tables](#text-tables) of numbers: CSV, whitespace-separated columns | `Array.loadtxt(fname)` | `Array.savetxt(fname, X)` |
| [CSV files](csv-files.md) with a header row and columns of mixed types | `DataFrame.read_csv(path)` | `df.to_csv(path)` |
| [Parquet files](parquet-files.md), the compressed column format of data warehouses | `DataFrame.read_parquet(path)` | `df.to_parquet(path)` |
| [`.npy` files](#npy-files), NumPy's own format | `Array.load(file)` | `Array.save(file, arr)` |
| [`.npz` archives](#npz-archives), several arrays with a name each | `Array.load(file)[name]` | `Array.savez(file, name=arr)` |
| [FITS images and headers](#fits-files), astronomy's format | `fits.getdata(filename)`, `fits.getheader(filename)` | `fits.writeto(filename, data, header)` |
| [FITS binary tables](fits-tables.md), astronomy's catalogues | `fits.getdata(filename, ext)` into a `DataFrame` | `fits.writeto(filename, df)` |
| [NetCDF files](#netcdf-files), classic and NetCDF-4, the format of climate and weather data | `Dataset(filename).variables[name][:]` | `ds.variables[name][:] = values`, classic formats only |
| [HDF5 files](hdf5-files.md), the format of simulations, instruments and machine learning | `h5by.File(name)[path][...]` | `f.create_dataset(name, data=values)` |
| Raw binary arrays | [`Array.fromfile(path, dtype)`](files-and-processes.md#array-files) | [`a.tofile(path)`](files-and-processes.md#array-files) |

## Text tables

A text table holds one row of numbers per line, the numbers split by whitespace or by a
delimiter such as a comma. `Array.loadtxt` reads one into an array, and `Array.savetxt` writes
an array as one. Both read and write exactly what `numpy.loadtxt` and `numpy.savetxt` do: a file
either writes, the other reads, and the same array gives the same bytes.

```python
def main() -> Raises[None, OSError | ValueError]:
    run = Array.loadtxt("run.csv", delimiter=",", skiprows=1)
    energy = run[:, 1].copy()
    print(run.shape, energy.sum() / len(energy))
    Array.savetxt("energy.txt", energy, header="energy in eV")
```

With `run.csv` holding the lines `time,energy`, `0.0,-1.5` and `0.5,-1.25`, this prints
`(2, 2) -1.375` and writes `energy.txt` as NumPy would:

```text
# energy in eV
-1.500000000000000000e+00
-1.250000000000000000e+00
```

### Reading: `Array.loadtxt`

| Argument | Default | Means |
| --- | --- | --- |
| `fname` | | the file's path, a `str` |
| `dtype` | `f64` | the element type; `f64` is the only one so far |
| `comments` | `"#"` | the text that starts a comment, which runs to the end of the line; `""` for none |
| `delimiter` | `""` | the text between two numbers; `""` means any run of whitespace |
| `skiprows` | `0` | how many lines to skip first, whatever they hold |
| `max_rows` | `None` | how many rows to read at most; `None` means all |
| `unpack` | `False` | `True` gives the columns, `t, v = Array.loadtxt("run.txt", unpack=True)` |
| `usecols` | every column | the columns to read, counted from 0: `2`, `(0, 2)` or a list |

`fname` and `dtype` may be given by position; the rest are given by keyword.

- **The rank comes from the context.** The result is an `Array[f64, 2]`, one row per line, as
  NumPy's `ndmin=2` gives, unless the context needs a rank-1 array:
  `x: Array[f64, 1] = Array.loadtxt("x.txt")`. A rank-1 result reads a file of one column or one
  row, as NumPy squeezes it; a file of more rows and columns raises `ValueError`. NumPy decides
  the rank from the file, which a compiled program cannot know before it runs.
- **`usecols` reads some of the columns**, in the order it names them, a negative one counted
  from the end of each row. The other fields are never read, so they may hold text, and the rows
  may differ in length. One column, `usecols=2` or `usecols=(2,)`, gives a rank-1 array, as in
  NumPy, unless the context needs a table; NumPy gives a plain number when the file has one row.
- **`unpack=True` gives each name a column.** The result is the table turned on its side, one row
  for each column of the file, and [an array unpacks into its rows](arrays.md). A file with
  another number of columns than there are names panics with both counts. From a file of one row
  each name gets an array of one number, where NumPy gives the number itself.
- **Lines are read as NumPy reads them.** After the first `skiprows` lines, everything from
  `comments` to the end of a line is dropped, and a line with nothing left is skipped, with the
  default `delimiter` one of whitespace alone too. Any other `delimiter` splits at each place it
  stands, so a tab or space that starts or ends a line of `delimiter="\t"` or `" "` makes an empty
  field, which is not a number. Each field
  is read with [`float(text)`](types.md#indexing-slicing-and-methods) after its whitespace is
  stripped, so `inf`, `-Infinity` and `nan` are numbers, and `0x10` and `1_000` are not.
- **Bad data raises `ValueError`, with NumPy's message.** A field that is not a number gives
  `could not convert string 'x' to float64 at row 1, column 2.`, counting data rows from 0 and
  columns from 1 as NumPy does, and quoting the field as Python's `repr` does, a tab as `\t`. A
  row with another number of columns than the first gives `the number of columns changed from 3
  to 2 at row 2; use ...`, and one without a column of `usecols` gives `invalid column index 4 at
  row 1 with 3 columns`. A negative `skiprows` or `max_rows` gives `argument must be
  nonnegative`, and a line break as `delimiter` or `comments` gives `control character
  'delimiter' cannot be a newline`, a `TypeError` in NumPy. A file that cannot be opened or read
  raises [`OSError`](files-and-processes.md#errors-oserror).
- **A file with no data** gives an array of shape `(0, 1)`, as NumPy's does, or `(0,)` at rank 1.
- **Cost.** The file is read one line at a time. The numbers are kept in a list until the last
  line, then copied into the array, so for a moment a table of n numbers takes about 2n numbers
  of memory. A gzipped file is unpacked in memory first, as a whole.

A file with a column of names, read for its two columns of numbers and then for one of them:

```python
def main() -> Raises[None, OSError | ValueError]:
    with open("stars.csv", "w") as out:
        out.write("star,time,flux\nVega,0.5,12.75\nRigel,1.5,8.5\n")
    table = Array.loadtxt("stars.csv", delimiter=",", skiprows=1, usecols=(1, 2))
    flux = Array.loadtxt("stars.csv", delimiter=",", skiprows=1, usecols=2)
    print(table.shape, flux)
    Array.savetxt("flux.csv", table, fmt=("%d", "%.1f"), delimiter=",")
```

This prints `(2, 2) [12.75  8.5 ]` and writes the lines `0,12.8` and `1,8.5`.

### Writing: `Array.savetxt`

| Argument | Default | Means |
| --- | --- | --- |
| `fname` | | the file's path; the file is made, or emptied when it exists |
| `X` | | the array, an `Array[f64, 2]` written one row per line, or an `Array[f64, 1]` written one number per line |
| `fmt` | `"%.18e"` | how each number is written, a [format](#formats) or one for each column |
| `delimiter` | `" "` | the text between two numbers in a row |
| `newline` | `"\n"` | the text that ends each line |
| `header` | `""` | text written before the table, each of its lines behind `comments` |
| `footer` | `""` | text written after the table, the same way |
| `comments` | `"# "` | the text put before each line of `header` and `footer` |

A name that ends in `.gz` gives a gzipped file, as in NumPy, and `Array.loadtxt` reads one whatever
its name. `.bz2`, `.xz` and other compressed names raise `OSError`; NumPy writes those two.

`fname` and `X` may be given by position; the rest are given by keyword. Without `fmt`, every
number is written as NumPy's default format, `%.18e`, writes it: 19 significant digits, enough to
read the same `f64` back. A failure to write raises
[`OSError`](files-and-processes.md#errors-oserror).

#### Formats

`fmt` takes the `%` formats of C and Python, and writes what NumPy writes with them:

| `fmt` | Writes |
| --- | --- |
| `"%.3f"` | every number with three decimals |
| `"%d"` | every number as a whole number, its fraction cut off: `-12.75` is `-12` |
| `"%10.4e"` | every number with an exponent, at least 10 characters wide |
| `"%.6g"` | every number with six significant digits, in the shorter of the two forms |
| `("%d", "%.3f")` | the first column with `%d` and the second with `%.3f`; a list works too |
| `"%d: %.3f"` | the whole row, a format for each column; `delimiter` is not used |

Between the `%` and the letter come, in this order and each optional: the flags `-` (left), `+`
and a space (what stands before a positive number), `0` (pad with zeros) and `#` (keep the
decimal point); the width; and `.` with the precision. The letters are `d`, `i`, `u`, `e`, `E`,
`f`, `F`, `g`, `G`, `s` and `r`, and `%%` is a percent sign, in a format for one column of
several.

- **A wrong format raises `ValueError`** with NumPy's message, so a function that calls `savetxt`
  with `fmt` declares or catches it too: `fmt has wrong number of % formats:  %d %d %d`,
  `fmt has wrong shape.  ['%d']`, an error for `%x`, which needs whole numbers, and
  `cannot convert float NaN to integer` for a NaN written with `%d`. Where NumPy raises
  `AttributeError`, `TypeError` or `OverflowError`, Baryon raises `ValueError`.
- **The file is opened after the format is read**, so a format that does not fit leaves an older
  file as it was. NumPy has emptied it by then.
- **An array of whole numbers** is converted first: `Array.savetxt("n.txt", n.astype(f64),
  fmt="%d")` writes whole numbers up to 2**53 exactly.

### Coming

The first version reads and writes `f64` only. NumPy's other keywords, `converters`, `ndmin`,
`encoding`, `quotechar` and `like` for `loadtxt`, and `encoding` for `savetxt`, are compile errors
that name the keyword, never ignored. Until they come, `open`, the `str` methods and f-strings do
the same work by hand ([Text files](files-and-processes.md#text-files)). NumPy also accepts
`comments=None` and `delimiter=None`; a `str` argument cannot be `None` yet, so for now they are
written `comments=""` and `delimiter=""`.

## `.npy` files

A `.npy` file is NumPy's own format for one array: a short header that names the element type
and the shape, then the elements as they lie in memory. `Array.save` writes one and
`Array.load` reads one, byte for byte as `numpy.save` and `numpy.load` do, so an array moves
between Baryon and NumPy with its type and shape intact.

```python
def main() -> Raises[None, OSError]:
    grid = Array.zeros((64, 64))
    grid[32, 32] = 1.0
    Array.save("heat.npy", grid)
    again: Array[f64, 2] = Array.load("heat.npy")
    print(again.shape, again[32, 32])
```

This prints `(64, 64) 1.0`, and `numpy.load("heat.npy")` gives the same 64 by 64 array of
`float64`.

| Call | Gives | Does |
| --- | --- | --- |
| `Array.save(file, arr)` | `None` | makes the file, or empties the one there, and writes NumPy's header, then every element of `arr` in row-major order; a view writes the elements it sees |
| `Array.load(file)` | `Array[T, rank]` | reads the file into a new array, with the shape the file names |

- **The element type and rank come from the context**, as they do for `Array.zeros`:
  `grid: Array[f64, 2] = Array.load("heat.npy")`. With no context the result is an
  `Array[f64, 1]`. The file names its own type and shape, and `Array.load` checks them: a file
  of another element type or rank raises `OSError` with the kind `INVALID_DATA`, saying what the
  file holds, where NumPy would hand back whatever the file holds.
- **Elements are numbers, `bool`s or complex numbers**, each written with NumPy's name for it:
  `'<f8'` for `f64`, `'<i4'` for `i32`, `'|b1'` for `bool`, `'<c16'` for `complex128`. Arrays
  of structs need NumPy's structured types, which roadmap 3.25 adds.
- **Files NumPy writes are read**: format versions 1.0, 2.0 and 3.0, little-endian, in row-major
  order. A file in Fortran order, of big-endian numbers, of records or of Python objects raises
  `OSError` with the kind `INVALID_DATA`; `numpy.ascontiguousarray(a).astype("<f8")` makes one
  Baryon reads. An archive of several arrays is [a `.npz` file](#npz-archives).
- **Cost.** One pass over the bytes, straight into or out of the array's memory, as
  [`Array.fromfile`](files-and-processes.md#array-files) reads and `a.tofile` writes. The header
  is 128 bytes for most arrays.

## `.npz` archives

A `.npz` archive is a zip file of `.npy` files: NumPy's way to keep several arrays in one file,
each under a name. `Array.savez` writes one, `Array.savez_compressed` writes one with each array
compressed, and `Array.load(file)["x"]` reads the array called `x`.

```python
def main() -> Raises[None, OSError | KeyError]:
    time = Array.arange(5) * 0.1
    grid = Array.ones((2, 3), f32)
    Array.savez("run.npz", time=time, grid=grid)
    again = Array.load("run.npz")["time"]
    cells: Array[f32, 2] = Array.load("run.npz")["grid"]
    print(again, cells.shape)
```

This prints `[0.  0.1 0.2 0.3 0.4] (2, 3)`, and `numpy.load("run.npz")["grid"]` gives the same 2
by 3 array of `float32`.

| Call | Gives | Does |
| --- | --- | --- |
| `Array.savez(file, *arrays, **named)` | `None` | writes the arrays given by keyword under their keywords, then those given by position under `arr_0`, `arr_1` and so on; adds `.npz` to a path without it |
| `Array.savez_compressed(file, *arrays, **named)` | `None` | the same, each array compressed as `zlib` compresses it |
| `Array.load(file)[name]` | `Array[T, rank]` | reads the array `name` into a new array |

- **The name is any `str`**, a variable too. NumPy also takes the member's whole name, `"x.npy"`,
  and so does Baryon. A name the archive lacks raises `KeyError`, `x is not a file in the archive`.
- **The element type and rank come from the context**, and are checked, as for a
  [`.npy` file](#npy-files).
- **`data = Array.load("run.npz")` is a compile error** that shows the `["x"]` form. An archive has
  no type of its own yet, so NumPy's `data.files`, `"x" in data` and `with numpy.load(...) as data`
  have no Baryon form.
- **Each `["x"]` opens the file again.** It reads the list of arrays at the end of the file and
  then the one array, not the others, so reading every array of an archive costs one more small
  read for each of them than NumPy's open archive does. A compressed array is unpacked each time
  it is asked for: keep the array, not the expression, in a loop.
- **Files go both ways.** `Array.savez` writes the bytes NumPy writes for the same C-ordered
  arrays. The compressed bytes differ, since Baryon has its own compressor, and hold the same
  arrays. Archives that other programs compress with LZMA or bzip2, or encrypt, raise `OSError`.
- **A damaged archive raises `OSError`** with the kind `INVALID_DATA`: one cut off, with sizes that
  cannot be true, or whose checksum does not match. A small file can unpack to 1,032 times its
  size, so Baryon unpacks only as many bytes as the array's own header says it has.
- **Memory.** Reading holds the array and its bytes in the file, and for a compressed one the
  unpacked bytes too. Writing puts the whole archive together in memory first, so it takes about
  twice the arrays' size on top of the arrays. For arrays that fill half the memory, save each with
  `Array.save`.

## FITS files

FITS, the Flexible Image Transport System, is the file format of astronomy: telescope images,
spectra and catalogues arrive as FITS. A FITS file is a list of HDUs, header and data units. Each
HDU's header is 80-character text cards, such as `EXPTIME =                 30.0 / seconds`, and
its data is an image of big-endian numbers. The `fits` module reads and writes images and their
headers with the names of AstroPy's `astropy.io.fits`, byte for byte as AstroPy does
([decision 0044](../decisions/0044-fits-images-and-headers.md)).

```python
import fits


def main() -> Raises[None, OSError | KeyError]:
    image: Array[f32, 2] = fits.getdata("m31.fits")
    header = fits.getheader("m31.fits")
    exposure: float = header["EXPTIME"]
    image /= f32(exposure)
    header["BUNIT"] = ("counts / s", "rate")
    fits.writeto("m31_rate.fits", image, header, overwrite=True)
```

This reads an image as `f32`s, divides it by the exposure time its header gives, and writes it
with the header and a new card, as the same lines with `from astropy.io import fits` would.

| Call | Gives | Does |
| --- | --- | --- |
| `fits.getdata(filename, ext=None, *, checksum=False)` | `Array[T, rank]` | reads the image of HDU `ext` into a new array: with no `ext`, the primary HDU, or HDU 1 when the primary HDU has no axes, as AstroPy chooses; -1 is the last HDU, -2 the one before it; with `checksum=True`, checks the file's [checksums](fits-compressed.md#checksums) first |
| `data, header = fits.getdata(filename, ext=None, header=True)` | `tuple[Array[T, rank], fits.Header]` | reads the image and the header of the same HDU; `True` is written out, since it decides the type. For an image other than an `Array[f64, 2]`, give the pair its type |
| `fits.getdata(filename, ext)` | `DataFrame[S]` | reads the binary table of HDU `ext` into a frame, where the context names one: see [FITS binary tables](fits-tables.md) |
| `fits.getheader(filename, ext=0)` | `fits.Header` | reads the cards of HDU `ext`, counted from the end when it is negative |
| `fits.writeto(filename, data, header=None, overwrite=False, *, checksum=False)` | `None` | writes `data` as the image of a new file, with `header`'s cards after the ones the image needs, and [checksum cards](fits-compressed.md#checksums) when `checksum=True` |
| `fits.writeto(filename, frame, overwrite=False)` | `None` | writes a frame as a binary table: see [Writing a table](fits-tables.md#writing-a-table) |

- **The image's element type and rank come from the context**, as `Array.load`'s do:
  `image: Array[f32, 2] = fits.getdata(path)`. With no context the result is an
  `Array[f64, 2]`. The shape is the FITS axes reversed, as AstroPy gives it, so `image[y, x]` is
  the pixel at `NAXIS1 = x + 1`, `NAXIS2 = y + 1`.
- **Pixels are converted as AstroPy converts them.** A float array reads any image, with
  `BSCALE` and `BZERO` applied in its own precision: an `Array[f32, 2]` of a 16-bit image gives
  the `float32` values AstroPy gives, and an unsigned image gives the float nearest each whole
  number. An integer array reads an image stored as its type, or an
  unsigned one stored with AstroPy's `BZERO` shift, as `Array[u16, 2]` reads a `uint16` image.
  An image another type cannot hold, of another rank, or an HDU with no image raises `OSError`
  with the kind `INVALID_DATA`, saying what the file holds.
- **A missing pixel is NaN in a float array.** An integer image names the stored number of a missing
  pixel in its `BLANK` card, and a float array gives NaN there, as AstroPy does. An integer array
  has no NaN and gives the number itself, so read such an image as floats. `BLANK` means nothing in
  an image of floats, where the FITS standard forbids it, so `fits.writeto` leaves a header's
  `BLANK` out of one; AstroPy writes it and warns of an invalid keyword.
- **An `f32` array of a scaled 32 or 64-bit image** is scaled in `f32`, where AstroPy gives
  `float64`: read it as an `f64` array to keep small values next to a large `BZERO`.
- **Images hold integers or floats**: `u8`, `i8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64`, `f32`
  and `f64`. `fits.writeto` writes each with AstroPy's `BITPIX` and, for the unsigned types and
  `i8`, its `BZERO`, so AstroPy reads back the array that was written.
- **Writing never replaces a file by accident**: a file already there raises `OSError` with the kind
  `FILE_EXISTS` unless `overwrite=True`, as in AstroPy. An image written with `overwrite=True` over
  a plain file is a new file with the old one's name, permissions and, [where the system allows
  it](fits-updates.md), owner, so a program that has the old one open keeps reading the old one. A
  symbolic link, or a file with a second hard link, is written through, where AstroPy replaces it.
- **Compressed images read like any other**: see [Compressed
  images](fits-compressed.md#compressed-images).
- **A gzipped file, `.fits.gz`, is read as it is**: see [Gzipped files](#gzipped-files).
- **Cost.** Reading skips the data of the HDUs before the one asked for, then makes one pass
  over the pixels, on every core, converting them from big-endian a chunk of 256 KiB at a time as
  they are copied into the array. Writing makes one pass over the array. An 8,000 by 8,000 image of
  `f32`s, in the system's file cache, is read in 40 ms on 4 cores and 83 ms on one, much of it the
  system handing out the array's memory. AstroPy opens it in 0.1 ms and reads each pixel when the
  program first uses it.

### Compressed images and checksums

Tile-compressed images, which `fits.getdata` reads and `fits.CompImageHDU` writes, and the
`CHECKSUM` and `DATASUM` cards that `checksum=True` writes and checks, have a page of their own:
[FITS compressed images and checksums](fits-compressed.md).

### Gzipped files

Archives hand out many images as `.fits.gz`. `fits.open`, `fits.getdata`, `fits.getheader`,
`fits.info`, `fits.getval`, `fits.FITSDiff` and [`Table.read`](astrobaryon-table-fits.md) read one
without unpacking it first, and `fits.writeto`, `hdul.writeto` and `Table.write` write one, as
AstroPy does (roadmap 4.2.19.29 and 4.2.19.48):

```python
import fits


def main() -> Raises[None, OSError | KeyError]:
    pixels = Array.arange(6).astype(f32).reshape((2, 3)).copy()
    fits.writeto("m31.fits.gz", pixels, overwrite=True)
    image: Array[f32, 2] = fits.getdata("m31.fits.gz")
    print(image)
```

It prints:

```text
[[0. 1. 2.]
 [3. 4. 5.]]
```

- **When reading, how the file starts counts, not its name**, so a gzipped file named `m31.fits` is
  read too, and so is a plain file named `m31.fits.gz`, as Baryon 1.0.0 wrote it.
- **When writing, the name counts**: one that ends in `.gz` gives a gzipped file, whose content is,
  byte for byte, the file that the name without `.gz` gives. The plain file is written first, beside
  the other, as `m31.fits.gz.0.plain`, so the disk needs room for both, and an older file stays as
  it was until the new one is whole.
- **Other compressed names are refused**: `.bz2`, `.xz`, `.zst`, `.zip` and `.Z` raise `OSError`, `a
  .bz2 file is not written; end the name in .gz, or leave .bz2 out: 'm31.fits.bz2'`, and nothing is
  written. AstroPy writes `.bz2` and `.xz`, and [`bz2` and `lzma`](compression.md) do it by hand.
- **`fits.open` keeps the data of every HDU in memory**, unzipped once, and `hdu.data` and
  `hdu.section` then read it from there. For one HDU of a large file, `fits.getdata` needs less: it
  unzips up to that HDU, keeps that one alone and stops. An `ext` below 0 unzips the file twice.
- **A damaged file raises `OSError`** with the message of Python's `gzip`, such as `CRC check
  failed`. `fits.open` checks the whole file; `fits.getdata` checks what it reads, and the checksum
  with the last HDU, as gzip keeps it at the end. A header that claims more data than the file can
  unzip to, or a header of more than 11 MB, is refused before memory is taken for it.
- **It is not changed in place**: `mode="update"`, `fits.setval`, `delval`, `append` and `update`
  raise `OSError`, and so does `checksum=True`. Unpack the file first, with `gunzip`. AstroPy writes
  it gzipped again.
- **A tile-compressed image inside a gzipped file** gives its header and no pixels: `OSError`.
- **Cost.** Unzipping: 64 MB of pixels take about 1 second, as in AstroPy. A plain file is read as
  fast as before.

### Headers

A `fits.Header` holds an HDU's cards, in order, with their comments. Its values are read and set
as AstroPy's are; keywords match in any case.

| Code | Gives | Does |
| --- | --- | --- |
| `header[key]` | the type the context needs | the card's value, as a `str`, an `int`, a `float` or a `bool` |
| `header.get(key, default)` | the type of `default` | the card's value, or `default` when there is no card `key` |
| `key in header`, `key not in header` | `bool` | whether there is a card `key` |
| `header[key] = value` | | sets the card's value, keeping its comment, or adds the card before the commentary cards at the end, as AstroPy does |
| `header[key] = (value, comment)` | | sets the card's value and comment |

- **A value's type comes from where it goes**, since a card can hold text, an integer, a float
  or a logical value, and a Baryon value has one type:
  `exposure: float = header["EXPTIME"]`, `name: str = header["OBJECT"]`. A `float` reads an
  integer card too, as Python's numbers mix. Where nothing gives a type, as in
  `print(header["EXPTIME"])`, the checker asks for one.
- **A missing card raises `KeyError`** with AstroPy's message, `Keyword 'EXPTIME' not found.`,
  and so does a card of another type, such as a `str` read as a `float`. A program handles it, or
  reads with `get` and a default.
- **Values are written as AstroPy writes them**: a string in quotes, at least 8 characters,
  a float as Python's shortest text for it, right-justified to column 30, so a file written
  from a header matches AstroPy's byte for byte.
- **The header of a change, or of `in`, is a variable**, such as `header` here. A header kept
  in a struct's field is read with `header[key]` but changed through a variable.

[FITS headers](fits-headers.md) has the rest of `fits.Header`: `fits.Header()`, `append`,
`insert`, `remove`, `rename_keyword`, `count`, `index`, `keys`, the commentary cards,
`tostring` and `totextfile`, with long strings on `CONTINUE` cards and HIERARCH keywords.

### Opening a file

`fits.open` lists the HDUs of a file, the headers and data units it is made of, as in AstroPy
(roadmap 4.2.19.2):

```python
import fits


class Star(Struct):
    ra: float
    flux: float


def main() -> Raises[None, OSError | KeyError | ValueError]:
    stars = DataFrame([Star(10.5, 3.0), Star(11.25, 4.5)])
    fits.writeto("stars.fits", stars, overwrite=True)
    with fits.open("stars.fits") as hdul:
        print(len(hdul), hdul[0].name, hdul[1].is_image)
        rows: int = hdul[1].header["NAXIS2"]
        table: DataFrame[Star] = hdul[1].data
        print(rows, table.flux.max())
```

It prints:

```text
2 PRIMARY False
2 4.5
```

- **Each use of `hdu.data` reads the file again**, so name it once, before a loop:

  ```python
  # Slow: reads the whole image 1,000 times. `baryon check` warns.
  for row in range(1000):
      total += hdul[1].data[row, 0]

  # Fast: reads it once.
  image: Array[f32, 2] = hdul[1].data
  for row in range(1000):
      total += image[row, 0]
  ```

  AstroPy reads the data once and keeps it in the HDU.
- **The type comes from the line `hdu.data` is on**, as `fits.getdata`'s does:
  `image: Array[f32, 2] = hdul[1].data` or `stars: DataFrame[Star] = hdul["CAT"].data`, and an
  `Array[f64, 2]` where nothing says. It converts pixels and raises errors as `fits.getdata` does;
  an HDU with no data raises `OSError`, where AstroPy gives None.
- **`hdu.data` cannot be changed**: `hdul[1].data[0, 0] = 5.0`, `hdul[1].data *= 2.0` and a call
  that takes `hdul[1].data` as `InOut` are errors. Name the array, change it and write it with
  `fits.writeto`, or make [a new HDU](#writing-a-file-of-several-hdus) of it.

| Code | Gives | Does |
| --- | --- | --- |
| `fits.open(name)` | `fits.HDUList` | reads every header of the file and no data. `fits.fitsopen` is the same function. `disable_image_compression=True` gives the [table that stores a compressed image](fits-compressed.md#the-header-of-a-compressed-image) |
| `hdul[i]`, `hdul["SCI"]`, `hdul["SCI", 2]` | the `fits.HDU` in the list | finds it by number, -1 being the last; by name, in any case, the first when several have it; or by name and version, `EXTVER`. `"PRIMARY"` is also the first HDU. No such name raises `KeyError` with AstroPy's message; no such number stops the program |
| `len(hdul)`, `for hdu in hdul`, `"SCI" in hdul`, `("SCI", 2) in hdul` | | as in AstroPy |
| `hdul.index_of(key)` | `int` | the number of the HDU of a name, or of a name and a version |
| `hdul.info()` | `None` | prints what [`fits.info`](#changing-and-listing-a-file) prints, from the headers as they now are |
| `hdul.filename()` | `str` | the name `fits.open` was given; `""` for a list made in the program, where AstroPy gives None |
| `hdul.close()` | `None` | saves the changes of a file opened [to change it](fits-updates.md); else nothing: no file stays open, and the list can still be read after it or after its `with` block |
| `fits.open(name, mode="update")` | `fits.HDUList` | opens the file [to change it](fits-updates.md) |
| `hdu.header` | `fits.Header` | the HDU's cards. Setting one, `hdul[0].header["OBSERVER"] = "me"`, changes the list and not the file, unless it is open [for update](fits-updates.md); [`fits.setval`](#changing-and-listing-a-file) changes the file |
| `hdu.name` | `str` | the card `EXTNAME`; without one, `PRIMARY` for the first HDU, `COMPRESSED_IMAGE` for a compressed image, and `""` |
| `hdu.ver` | `int` | the card `EXTVER`, or 1 |
| `hdu.columns` | `fits.ColDefs` | the names, formats and units of [a table's columns](fits-tables.md#tables-made-of-columns); raises `ValueError` for an image |
| `hdu.section` | `fits.Section` | [a part of the image](#reading-a-part-of-an-image), `hdu.section[0:10, ::4]`, read without the rest |
| `hdu.is_image` | `bool` | whether it is an image, compressed or not. A primary HDU counts, though it may be empty |

- **One type, `fits.HDU`**, serves every kind of HDU, where AstroPy has `PrimaryHDU`, `ImageHDU`,
  `BinTableHDU` and others. Ask `hdu.is_image`, not `isinstance`.
- **A compressed image's `header`** is the image's, not that of the table that stores it, as in
  AstroPy ([The header of a compressed image](fits-compressed.md#the-header-of-a-compressed-image)).
- **`hdu = hdul[1]` needs a copy**, `hdu = hdul[1].copy()`, since the list keeps its HDUs, and the
  error says so. The copy holds the header and the HDU's place in the file, and reads no data.
  `hdul[1].header` and `hdul[1].data` need no copy.
- **The `hdu` of a `for` loop is borrowed**, as any element is, so it can be read and not changed:
  change a header as `hdul[k].header["OBSERVER"] = "me"`.
- **A file changed after `fits.open`** gives its new data and keeps its old headers in the list.
- **`memmap=` is accepted and changes nothing.** `fits.open` reads headers alone, and each use of
  `data` reads one HDU; `hdu.section` reads a part of a large image.

#### Reading a part of an image

`hdu.section[...]` reads the pixels a subscript picks and leaves the rest in the file, as in AstroPy
(roadmap 4.2.19.13): a cutout of a mosaic too large for memory, one plane of a cube, every tenth
pixel for a preview.

```python
import fits


def main() -> Raises[None, OSError | IndexError]:
    cube = Array.arange(120).astype(f32).reshape((4, 5, 6)).copy()
    fits.writeto("cube.fits", cube, overwrite=True)
    with fits.open("cube.fits") as hdul:
        print(hdul[0].section.shape)
        cutout: Array[f32, 3] = hdul[0].section[1:3, 0:2, 4:]
        print(cutout)
        plane: Array[f32, 2] = hdul[0].section[-1, ::2, ::3]
        print(plane)
```

It prints:

```text
[4, 5, 6]
[[[34. 35.]
  [40. 41.]]

 [[64. 65.]
  [70. 71.]]]
[[ 90.  93.]
 [102. 105.]
 [114. 117.]]
```

- **A subscript is integers, slices and at most one `...`**, read as NumPy reads them: below 0 from
  the end, slices with any step, axes left out whole. An integer past the end raises `IndexError`,
  as do more positions than axes. AstroPy also takes a list of positions or a mask.
- **The type comes from the line it is on**, as `hdu.data`'s does, and its rank is the number of
  slices. Another rank raises `OSError`. One pixel is a section of one: `section[5, 7:8]`.
- **Cost:** the headers, then the pixels picked. Rows that follow each other in the file, or lie
  evenly spaced as a cutout's do, are read straight into the array on every core; other parts, such
  as every tenth pixel of a row, go through a buffer of up to 4 MB on one core. Of an 8,000 by 8,000
  image of `f32`s in the system's file cache, a 100 by 100 cutout takes 0.2 ms and 2,000 whole rows
  12 ms on 4 cores, where `hdu.data` reads 256 MB. A tile-compressed image is
  decoded whole first; AstroPy decodes only the tiles it needs.
- **`section.shape`** is a `list[int]`, where AstroPy gives a tuple. `fits.Section` names the type.
- **Every kind of HDU has a section.** One without an image raises `OSError` when read, where
  AstroPy's has no `section`; one the program made can be read too, where AstroPy 8.0.3 raises
  `TypeError`.

### Writing a file of several HDUs

A program makes HDUs, puts them in a `fits.HDUList` and writes them, as in AstroPy (roadmap
4.2.19.4):

```python
import fits


class Star(Struct):
    name: str
    flux: f64


def main() -> Raises[None, OSError | KeyError | ValueError | fits.VerifyError]:
    primary = fits.PrimaryHDU()
    primary.header["OBSERVER"] = "me"
    image = Array.zeros((2, 3), f32)
    image[1, 2] = 7.0
    stars = DataFrame([Star("Vega", 3.0), Star("Sirius", 4.5)])

    hdul = fits.HDUList([primary, fits.ImageHDU(image, name="SCI")])
    hdul.append(fits.BinTableHDU(stars, name="STARS"))
    hdul.writeto("night.fits", overwrite=True)

    with fits.open("night.fits") as night:
        night.info()
        print(night["SCI"].data.max())
```

It prints:

```text
Filename: night.fits
No.    Name      Ver    Type      Cards   Dimensions   Format
  0  PRIMARY       1 PrimaryHDU       5   ()
  1  SCI           1 ImageHDU         8   (3, 2)   float32
  2  STARS         1 BinTableHDU     13   2R x 2C   [6A, D]
7.0
```

| Code | Gives | Does |
| --- | --- | --- |
| `fits.PrimaryHDU(data=None, header=None)` | `fits.HDU` | the first HDU of a file: an `Array` of integers or floats of any rank, or a header alone |
| `fits.ImageHDU(data=None, header=None, name=None, *, ver=None)` | `fits.HDU` | an image after the first. `name` and `ver` set the cards `EXTNAME`, in capitals, and `EXTVER` |
| `fits.BinTableHDU(data, header=None, name=None, *, ver=None)` | `fits.HDU` | a table of a `DataFrame`, with the columns [`fits.writeto`](fits-tables.md) of a frame writes. Raises `ValueError` for text that is not ASCII. [`fits.BinTableHDU.from_columns`](fits-tables.md#tables-made-of-columns) takes `fits.Column`s |
| `fits.table_to_hdu(table, *, name=None)` | `fits.HDU` | the same table, by AstroPy's other name for it, without its `character_as_bytes` |
| `fits.HDUList(hdus=[])` | `fits.HDUList` | the list of a `list` of HDUs, or of one HDU |
| `hdul.append(hdu)` | `None` | adds an HDU at the end. A primary HDU after others becomes an image extension; first in the list, an image becomes the primary HDU, and a table gets an empty primary HDU before it |
| `hdul.writeto(name, overwrite=False, checksum=False)` | `None` | writes the file. `checksum` adds the `CHECKSUM` and `DATASUM` cards. An empty list writes nothing |
| `hdu.writeto(name, overwrite=False, checksum=False)` | `None` | writes one HDU, after an empty primary HDU when it is an extension |

- **The file is AstroPy's**, byte for byte, but for the time in checksum cards: the order of the
  cards, their comments, `BZERO` for `i8` and the unsigned types, and `EXTEND`.
- **The cards that say how the data is laid out come from the data.** A header read from one HDU
  serves another: its `NAXISn`, `BITPIX`, `BSCALE`, `BZERO` and `TFORMn` are left out. When a
  program changes or deletes one of an HDU's, it is written as the data needs it, where AstroPy
  raises an error or writes a file that cannot be read.
- **An HDU keeps a copy of the data**, as a file stores it, so a later change to the array does not
  reach it, where AstroPy shares the array. `hdu.data` gives the numbers back.
- **`hdul.append(night[1].copy())`** takes an HDU of another file. Its data is copied from that file
  as it is stored when the list is written, so the file must still be there. A scaled image keeps
  its `BSCALE` and `BZERO`; AstroPy writes such an image as floats once its `data` was read.
- **`hdul.writeto` raises** `OSError` when the file is there and `overwrite` is false, and
  `fits.VerifyError`, with AstroPy's report, when the first HDU is not a primary one or a later one
  is. Nothing is written then.
- **A checksum that no longer fits is renewed**, also without `checksum=True`, where AstroPy keeps
  the old card and the file fails its check.
- **Cost:** the file is built in memory, each HDU's data copied into it once, and written in one
  call. Built with `--release`, on one core of a 2.3 GHz Xeon, an `f64` and an `f32` image of 2048 by
  2048 become HDUs in 21 ms and a new file in the place of an old one in 48, or 64 with checksums
  (roadmap 4.2.19.40). AstroPy takes 1, 26 and 41: it shares the arrays, and removes the old file
  before it writes, where here the old one stays until the new one is whole.
- **Not built yet:** a `fits.CompImageHDU` in a list, and `output_verify=`.

### Writing an image piece by piece

An image larger than memory is written with `fits.StreamingHDU`, as in AstroPy (roadmap 4.2.5.15):
a header that says how large it is to be, then its numbers, some rows at a time.

```python
import fits


def main() -> Raises[None, OSError | KeyError | ValueError | fits.VerifyError]:
    header = fits.PrimaryHDU(Array.zeros((0, 4), f32)).header.copy()
    header["NAXIS2"] = 300
    with fits.StreamingHDU("long.fits", header) as hdu:
        for part in range(3):
            rows = Array.fill((100, 4), f32(part))
            print(hdu.write(rows))
    print(fits.getdata("long.fits").shape)
```

It prints:

```text
False
False
True
(300, 4)
```

| Code | Gives | Does |
| --- | --- | --- |
| `fits.StreamingHDU(name, header)` | `fits.StreamingHDU` | writes the header to the end of the file `name`, which is made when it is not there. The header of an extension then follows an empty primary HDU, and a primary one in a file that has HDUs becomes that of an image extension |
| `hdu.write(data)` | `bool` | adds the next numbers, an array of any shape, and says whether the image is complete, which fills its last block |
| `hdu.writecomplete`, `hdu.size` | `bool`, `int` | whether it is complete, and the bytes of data the header promises |
| `hdu.close()` | `None` | nothing more: no file stays open between two pieces. The end of a `with` block calls it |

- **The file is AstroPy's**, byte for byte.
- **Errors.** `write` raises `OSError` for more numbers than the header promises, and `ValueError`,
  where AstroPy raises `TypeError`, for an array of another type than its `BITPIX`: `f32` for -32,
  `f64` for -64, and `u8`, `i16`, `i32` and `i64`. Nothing of that piece is written then, nor of one
  that the disk has no room for. A header without `BITPIX`, `NAXIS` or an axis raises `KeyError`,
  and a gzipped file `OSError`.
- **A file whose image is not complete** is short, as with AstroPy, and `fits.open` says so. Unlike
  `writeto`, which puts a whole file in place, a program stopped halfway leaves what it had written.
- **Cost:** the memory of one piece, twice. An image of 640 MB in pieces of 4 MB takes 0.3 s and 19
  MB of memory, where AstroPy takes 0.7 s and 55 MB.

### Changing the HDUs of a file

`fits.append` adds an HDU to a file and `fits.update` replaces one, each in one call. For more
changes, `fits.open` the file, change the list, and write it (roadmap 4.2.19.5), or open it with
[`mode="update"`](fits-updates.md), which also keeps the file safe from a crash:

```python
import fits


def main() -> Raises[None, OSError | KeyError | ValueError | fits.VerifyError]:
    image = Array.zeros((4, 5), f32)
    header = fits.Header()
    header["EXTNAME"] = "SCI"
    fits.writeto("m31.fits", image, overwrite=True)
    fits.append("m31.fits", image, header)
    header["FLATTED"] = True
    fits.update("m31.fits", image + 1.0, header, "SCI")

    with fits.open("m31.fits") as hdul:
        flat: Array[f32, 2] = hdul["SCI"].data
        hdul["SCI"].data = flat[1:3, 1:3] * 2.0
        hdul.insert(1, fits.ImageHDU(image, name="RAW"))
        hdul.writeto("m31.fits", overwrite=True)
    fits.info("m31.fits")
```

It prints:

```text
Filename: m31.fits
No.    Name      Ver    Type      Cards   Dimensions   Format
  0  PRIMARY       1 PrimaryHDU       6   (5, 4)   float32
  1  RAW           1 ImageHDU         8   (5, 4)   float32
  2  SCI           1 ImageHDU         9   (2, 2)   float32
```

| Code | Does |
| --- | --- |
| `fits.append(filename, data, header=None, *, checksum=False)` | adds an image, or the table of a `DataFrame`, at the end of a file. A file that is not there, or is empty, is made, as `fits.writeto` makes it |
| `fits.update(filename, data, header=None, ext, ver=1)` | puts a new image or table in the place of the HDU `ext`: a number, a name, a name with its version after it, or both in a tuple, `("SCI", 2)`. The header is the new one alone. `header` may be left out: `fits.update("m31.fits", image, 1)` |
| `hdu.data = image` | sets the image of an HDU. The header keeps its other cards, and says how the new numbers are stored |
| `hdul.insert(index, hdu)` | puts an HDU before the one at `index`. At 0 the primary HDU there becomes an image extension and the new one the primary |
| `hdul[index] = hdu`, `hdul[name] = hdu` | puts an HDU in the place of another |
| `del hdul[index]`, `del hdul[name]` | takes an HDU out |

- **The file is AstroPy's**, byte for byte, but for the time in checksum cards. Every other HDU is
  copied as it is.
- **Errors.** `fits.update` raises AstroPy's `KeyError` for a name that is not there, `IndexError`
  for a number, and `fits.VerifyError` for HDU 0, since the new HDU is an extension. The file then
  stays as it was; AstroPy may add an `EXTEND` card to it. `hdu.data = image` raises `ValueError`
  when the HDU is a table or a compressed image. `ext` must be given: AstroPy without one tries
  HDU 0 and fails.
- **A new type of number is stored right.** AstroPy keeps the `BZERO` card of an image of unsigned
  integers when its `data` is set to floats, so the file reads back wrong, and may keep the old
  `DATASUM`; here both follow the data.
- **Cost:** `fits.append` and `fits.update` copy the file, and [keep the old one until the copy is
  whole](fits-updates.md#the-calls-that-write-in-one-step). To add many HDUs, collect them in a
  `fits.HDUList` and write once.

### Changing and listing a file

Four functions work on a file in one call, with AstroPy's names (roadmap 4.2.5.8):

```python
import fits


def main() -> Raises[None, OSError | KeyError | ValueError]:
    fits.writeto("m31.fits", Array.zeros((100, 120)), overwrite=True)
    fits.setval("m31.fits", "EXPTIME", value=30.0, comment="seconds")
    fits.setval("m31.fits", "OBJECT", value="M31", before="EXPTIME")
    fits.setval("m31.fits", "EXPTIME", value=60.0)
    exposure: float = fits.getval("m31.fits", "EXPTIME")
    print(exposure)
    fits.delval("m31.fits", "OBJECT")
    fits.info("m31.fits")
```

It prints:

```text
60.0
Filename: m31.fits
No.    Name      Ver    Type      Cards   Dimensions   Format
  0  PRIMARY       1 PrimaryHDU       7   (120, 100)   float64
```

| Call | Does |
| --- | --- |
| `fits.getval(filename, keyword, ext=0)` | gives the value of the card `keyword`, as `fits.getheader(filename, ext)[keyword]` does: the type comes from where it goes |
| `fits.setval(filename, keyword, ext=0, *, value, comment=None, before=None, after=None, savecomment=False)` | sets a card to a `str`, `int`, `float` or `bool`. A card that is there keeps its place, and its comment when `comment` is left out or `savecomment=True`; a new one goes at the end. `before` or `after` names the card to put it next to |
| `fits.setval(filename, keyword, ext=0, *, comment, before=None, after=None)` | sets a card's comment and keeps its value |
| `fits.delval(filename, keyword, ext=0)` | deletes every card `keyword` |
| `fits.info(filename)` | prints a line for each HDU: its number, name, version, type, number of cards, size and what it holds |

- **Every other byte stays as it is.** A header that keeps its length is changed in place, and a
  longer or shorter one makes a new file; [a crash loses neither](fits-updates.md#the-calls-that-write-in-one-step).
  To change several cards, open the file once with [`mode="update"`](fits-updates.md).
- **An error changes nothing.** A missing `before`, `after` or, for `delval`, `keyword` raises
  `KeyError` with AstroPy's message. AstroPy has by then changed the value, and saves it.
- **The cards that say how the data is laid out**, from `SIMPLE` or `XTENSION` to the last
  `NAXISn`, `EXTEND`, `PCOUNT`, `GCOUNT` or `TFIELDS`, cannot be changed, moved or parted:
  `ValueError`. AstroPy puts some of them back and writes others.
- **Checksums still hold.** A changed header that has a `CHECKSUM` or `DATASUM` card gets new ones,
  as in AstroPy, so `fits.getdata(filename, checksum=True)` still passes. AstroPy also writes the
  time in the cards of the file's other HDUs again; here they keep theirs. `delval` of `CHECKSUM`
  deletes the card, which AstroPy writes back. In a compressed image AstroPy drops both cards.
- **A compressed image** changes the cards of the table that holds it, which `fits.getheader`
  reads.
- **`ext`** is a number. AstroPy's `extname=` and `extver=`, an index for `before` and `after`,
  and `info`'s `output=` are not built.

### Coming

Writing ASCII tables, `HCOMPRESS_1` tiles [smoothed on reading](fits-compressed.md#compressed-images),
compressed images of more than three dimensions, memory maps and the header methods [FITS
headers](fits-headers.md#coming) lists are roadmap 4.2.5's or come later. Each is an error that
names it, never silently ignored: `getdata` of a table into an array raises `OSError` naming the
table, not its bytes as pixels.

## NetCDF files

NetCDF is the file format of climate, weather, ocean and much of earth science: model output,
reanalyses and satellite products arrive as `.nc` files. A NetCDF file holds named dimensions,
named variables, each an array over some of the dimensions, and attributes, small named values
on the file or on a variable such as `units = "K"`. One dimension may be unlimited: the
records, usually time, that a model appends as it runs.

- **Classic files, read and written.** The `netCDF4` module reads and writes the classic
  formats, CDF-1 and the 64-bit offset CDF-2, with the names of Unidata's `netCDF4` package
  ([decision 0047](../decisions/0047-netcdf-classic-files.md)).
- **NetCDF-4 files, read.** `Dataset(path)` also reads NetCDF-4 files, which are HDF5 files
  underneath, through Baryon's own HDF5 reader
  ([decision 0052](../decisions/0052-hdf5-files.md)): the same program reads either format.
- **Compressed variables.** A NetCDF-4 variable compressed with `zlib=True`, the deflate filter
  with or without shuffle, reads as any other: its chunks are inflated by the native
  [`zlib`](compression.md), as an HDF5 dataset's are, and a subscript inflates only the chunks
  it touches.

```python
from netCDF4 import Dataset


def main() -> Raises[None, OSError | KeyError | AttributeError]:
    ds = Dataset("air.nc")
    air: Array[f32, 3] = ds.variables["air"][:]
    units: str = ds.variables["air"].getncattr("units")
    steps = ds.dimensions["time"].size
    print(f"{steps} steps, mean {air.mean()} {units}")
    ds.close()
```

This reads a variable over `(time, lat, lon)` as `f32`s, its units and the number of time steps,
as the same lines would in Python.

| Code | Gives | Does |
| --- | --- | --- |
| `Dataset(filename, mode="r")` | `Dataset` | opens the file and reads its header |
| `ds.variables[name]` | `Variable` | the variable `name` |
| `var[:]` | `Array[T, rank]` | reads every value of the variable into a new array |
| `var[0, :, ::2]` | `Array[T, rank]` | reads the values a subscript picks, as `netCDF4` picks them |
| `ds.dimensions[name]` | `Dimension` | the dimension `name`: its `name`, its `size` and `isunlimited()` |
| `ds.getncattr(name)`, `var.getncattr(name)` | the type the context needs | an attribute of the file or of a variable |
| `ds.ncattrs()`, `var.ncattrs()` | `list[str]` | the names of the attributes, in the file's order |
| `var.name`, `var.dimensions` | `str`, `list[str]` | the variable's name and its dimensions' names, slowest first |
| `ds.close()` | `None` | closes the file, as `netCDF4` asks |

- **A variable's element type and rank come from the context**, as `fits.getdata`'s do:
  `air: Array[f32, 3] = ds.variables["air"][:]`. With no context the result is an
  `Array[f64, 2]`. The axes are in the file's order, as `netCDF4` gives them, the unlimited one
  first. A variable of another rank, or one whose values the type cannot hold, such as `i4`
  values in an `Array[i16, 1]`, raises `OSError` with the kind `INVALID_DATA`. A classic file
  holds `i1`, `i2`, `i4`, `f4` and `f8` values, so an array of `i8`, `i16`, `i32`, `i64`, `f32` or
  `f64` reads them, and text variables are not read yet. A read that picks more values than an
  array can hold, 2^63 or more, raises `OSError` with the kind `INVALID_DATA` before any memory
  is set aside.
- **Packed values are unpacked as `netCDF4` unpacks them.** A float array of a variable with
  `scale_factor` or `add_offset` gets `value * scale_factor + add_offset`, each step in the
  precision NumPy gives it, so the numbers match `netCDF4`'s bit for bit: an `i1`, `i2` or `f4`
  value times an `f4` factor is a `float32`, rounded before an `f8` offset is added in
  `float64`; an `i4` or `f8` value, or an `f8` factor, makes the step `float64`. Reading a
  packed variable into an integer array raises `OSError`, and so does an attribute of either name
  that holds several numbers, where `netCDF4` warns and gives the values still packed.
- **Any name or text is kept whole.** A dimension, variable or attribute name, or a text
  attribute, may hold a tab, a comma or a `%`; it is written to the file as it is and reads back
  the same.
- **An attribute's type comes from where it goes**: `units: str = var.getncattr("units")`,
  `version: int = ds.getncattr("version")`. A `float` reads an integer attribute too. Where
  nothing gives a type, as in `print(ds.getncattr("title"))`, the checker asks for one.
- **A missing name raises what `netCDF4` raises**: `KeyError` for a variable or a dimension,
  with the name quoted, `'pressure'`, and `AttributeError` for an attribute, with `netCDF4`'s
  message, `NetCDF: Attribute not found`. An attribute that does not hold the type read, such
  as text read as a `float` or an attribute of two numbers, raises `AttributeError` too.
- **A subscript picks part of a variable** as `netCDF4` and NumPy pick it: an integer takes one
  position and drops its axis, counting from the end when negative, a slice `start:stop:step`
  takes the positions Python's slices take and keeps its axis, and the axes after the last item
  are taken whole. `temp[0, :, ::2]` of a variable over `(time, lat, lon)` is an
  `Array[T, 2]`. The rank in the program's type is the number of axes kept; another rank
  raises `OSError`. Items are integers or slices of integers, constant or not.
- **A subscript that picks nothing raises what `netCDF4` raises**: an index out of bounds
  raises `IndexError` with `netCDF4`'s message, `index 5 is out of bounds for the dimension time
  of length 2`, and a step of zero raises `ValueError`, `slice step cannot be zero`. So a
  subscripted read or write can fail with `OSError | IndexError | ValueError`; `var[:]` only
  with `OSError`.
- **Cost.** Opening reads the header only. `var[:]` reads the header again, then makes one pass
  over the variable's values, converting them from big-endian as they are copied into the
  array; a record variable is read one record at a time. A subscript reads only the stretches
  of the file it picks, one run of values along the last axis at a time.

- **A damaged file raises `OSError`** with the kind `INVALID_DATA`, and so does a subscript that
  picks more values than memory holds, so a header that claims billions of records never ends the
  program. Neither format's values carry a checksum by default: altered ones read as they are.

### Differences from `netCDF4`

- **Fill values are not masked.** `netCDF4` gives a masked array, with each point that holds
  the `_FillValue` masked. Baryon has no masked arrays yet (roadmap D.21), so fill values are
  read as stored, as `netCDF4` gives them after `ds.set_auto_mask(False)`. A program tests for
  the fill value itself.
- **Types come from the program**: a variable is read as the array type it goes into, and an
  attribute as the type it goes into, where `netCDF4` gives NumPy's type for each.
- **Attributes are read with `getncattr`.** `netCDF4` also gives them as attributes, `ds.title`,
  which needs the name known only when the file is read; Baryon reads
  `ds.getncattr("title")`.
- **`var.dimensions` is a `list[str]`**, where `netCDF4` gives a tuple of the same names.
- **A subscript takes integers and slices.** `netCDF4` also takes arrays of indices, of
  booleans and `...`; those are compile errors so far.
- **A NetCDF-4 file's attributes are listed in name order** by `ncattrs()`, where `netCDF4`
  lists them in the order they were written.

### Writing a NetCDF file

`Dataset(path, "w", format=...)` makes a new classic file, replacing any file there, and the
same calls as in Python define and fill it:

```python
from netCDF4 import Dataset


def main() -> Raises[None, OSError]:
    ds = Dataset("grid.nc", "w", format="NETCDF3_CLASSIC")
    ds.setncattr("title", "test grid")
    ds.createDimension("time", None)
    ds.createDimension("lat", 2)
    temp = ds.createVariable("temp", "f4", ("time", "lat"))
    temp.setncattr("units", "K")
    values: Array[f32, 2] = Array.zeros((3, 2))
    temp[:] = values
    ds.close()
```

This writes three records of a two-point grid, and its bytes are the bytes `netCDF4` writes for
the same calls, fill values and padding included; the tests compare them.

| Code | Gives | Does |
| --- | --- | --- |
| `Dataset(filename, "w", format=...)` | `Dataset` | makes a new file: `format` is `"NETCDF3_CLASSIC"` or `"NETCDF3_64BIT_OFFSET"` |
| `Dataset(filename, "a")` or `"r+"` | `Dataset` | opens a file to add to it |
| `ds.createDimension(dimname, size=None)` | `Dimension` | a new dimension; `None` or `0` makes it the unlimited one |
| `ds.createVariable(varname, datatype, dimensions=())` | `Variable` | a new variable over the dimensions named, slowest first |
| `ds.setncattr(name, value)`, `var.setncattr(name, value)` | `None` | sets an attribute of the file or of a variable |
| `var[:] = values` | `None` | writes an array as all the variable's values |
| `var[1, ::2] = values` | `None` | writes an array as the values a subscript picks |
| `with Dataset(...) as ds:` | | binds `ds` for the block, as `ds = Dataset(...)` does |

- **Each call changes the file at once.** The file is the only state, so `ds.close()` and the
  end of a `with` block have nothing left to write, and a program that stops halfway leaves a
  valid file with what it defined and wrote so far.
- **A new dimension, variable or attribute is safe against a crash.** It writes the new file
  beside the old one and then renames it over it, so a crash or a full disk in the middle of a
  definition leaves the old file or the new one, never one cut short, and the file keeps its
  permissions.
- **A write of values, `var[...] = values`, changes the file in place:** records it adds go
  first, then its values, then the header's count of records, each step flushed to the disk
  before the next. A crash in the middle of a write may leave that one write partly done, some
  of its values written and others not, but the file stays valid and everything written before
  it stays.
- **A variable is filled with its type's fill value** until it is written.
- **What a change costs.** A new dimension, variable or attribute changes the header's length,
  which moves every value, so the file is copied into its new layout: one pass over the file
  through a buffer of a megabyte, whatever its size (a definition on a 1 GB file takes about
  4 s and 13 MB of memory). A write of values moves nothing, so it writes only the bytes it
  changes, the records it adds and four bytes of header, whatever the file's size: writing one
  record to a 1 GB file writes one record. Define everything first, then write the values.
- **A type is named as `netCDF4` names it** (`"f4"`, `"f8"`, `"i1"`, `"i2"`, `"i4"`) or as NumPy
  names or codes it (`"float32"`, `"f"`, `"int16"`, `"h"` and so on). `dimensions` is a tuple of
  names, or one name, and up to four of them so far.
- **An attribute is a `str`, an `int` or a `float`**, stored as `netCDF4` stores a Python value
  of that type: text, one 32-bit integer, or one 64-bit float. An integer too big for 32 bits
  raises `OSError` with the kind `INVALID_DATA`.
- **Values are written by a plain `=`.** `var[:] += 1.0` is a compile error, since `var[:]` reads
  the values into a new array: read them, `values: Array[f64, 1] = var[:]`, change the array and
  write it back. A variable is made by `createVariable` and a dimension by `createDimension`;
  assigning to `ds.variables[name]` or `ds.dimensions[name]` is an error too, since in `netCDF4`
  it leaves the file as it was.
- **`var[:] = values` takes an array of signed integers or floats** of the variable's rank,
  converted to the variable's type as NumPy converts, and packed by `scale_factor` and
  `add_offset` as `netCDF4` packs. A record variable takes as many records as the array's first
  length, adding records to the file; every other length must be the dimension's.
  `ds.variables[name][:] = values` writes a variable found by name.
- **A subscript writes part of a variable**, picked as a read picks it. The array's rank is the
  number of axes the subscript keeps and its lengths the positions it picks. Along the
  unlimited dimension a write may go past the last record, as `netCDF4`'s may: `temp[5] = row`
  of a file of two records adds four, filling the ones not written, and a slice there with no
  stop, `temp[2:] = values`, takes as many records as the array has rows. A slice with a
  negative step along the unlimited dimension is refused with `OSError`, where `netCDF4` writes
  the wrong positions.
  Along any other dimension an index out of bounds raises `IndexError`, and a step of zero
  raises `ValueError`, as a read's does.
- **What the format refuses raises `OSError`** with the kind `INVALID_DATA` and `netCDF4`'s
  message: a name already in use, a second unlimited dimension, or the unlimited dimension
  anywhere but first. So does any write to a damaged file whose header puts one variable over
  another, or over the header, before a byte of the file is changed.

### Coming

Listing `ds.variables` and `ds.dimensions`, attributes set as `var.units = "K"`, `fill_value=` and
compression in `createVariable`, subscripts of arrays of indices, booleans or `...`, text variables,
attributes of several values and CDF-5 files come later. In NetCDF-4 files, variables compressed by
a filter other than deflate and shuffle, groups, variables of unsigned, 64-bit or string types, a
variable shorter than its unlimited dimension, and writing come later too. Each is an error that
names it, never silently ignored.

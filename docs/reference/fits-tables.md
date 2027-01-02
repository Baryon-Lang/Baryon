# FITS binary tables

[What works and what is coming](status.md#data-files) says which parts of this chapter the compiler
builds into programs yet.

Astronomy's catalogues, the lists of stars, galaxies and sources that surveys such as
Hipparcos, Gaia and SDSS publish, mostly arrive as FITS binary tables: an HDU (a header and
data unit of a [FITS file](data-files.md#fits-files)) whose header names each column and its
type, and whose data is rows of fixed size, stored big-endian. `fits.getdata(filename, ext)`
reads one into a [`DataFrame`](dataframes.md) when the program says the result is a frame, with
AstroPy's names ([decision 0079](../decisions/0079-fits-binary-tables-read-into-frames.md),
roadmap 4.2.5.1), and `fits.writeto(filename, frame)` writes a frame as one
([Writing a table](#writing-a-table), roadmap 4.2.5.2). The reader and the writer are written in
Baryon from the FITS standard 4.0, so a program that reads or writes tables needs no other
library.

## Reading a table

With `stars.fits` holding a catalogue in HDU 1 with the columns `NAME`, `RA`, `DEC`, `VMAG`,
`HIP` and more, this program reads five of them:

```python
import fits


class Star(Struct):
    NAME: str | None
    RA: f64
    DEC: f64
    VMAG: f64 | None
    HIP: i32 | None


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = fits.getdata("stars.fits", 1)
    print(stars)
    bright = stars[stars.VMAG < 0.5]
    print(len(bright))
```

```text
      NAME          RA        DEC  VMAG    HIP
0   Sirius  101.287155 -16.716116 -1.46  32349
1  Canopus   95.987958 -52.695661 -0.74  30438
2     <NA>  213.915300  19.182409  <NA>   <NA>
3     Vega  279.234735  38.783689  0.03  91262
3
```

These are the values `Table.read("stars.fits")` of AstroPy gives, its masked values shown as
`<NA>`. The build tests read tables AstroPy 8.0.2 wrote and check every value against AstroPy's.

- **The schema comes from the program.** The table names its columns and their types, but a
  compiled program must know them before it runs, so the frame's type is written down, as
  for [`DataFrame.read_parquet`](parquet-files.md#reading-a-file): a struct with one field for
  each column wanted, and an annotation, a parameter or a return type that names
  `DataFrame[Star]`. Where the context names an `Array` instead, or nothing,
  `fits.getdata` reads an image as before ([FITS files](data-files.md#fits-files)).
- **Columns are matched by name**, the `TTYPE` of each column: the one with the field's name,
  else the one with that name in any case, as AstroPy finds a column, so a field `ra` reads the
  column `RA`. A column the schema does not name is never decoded.
- **The HDU is `ext`, as in AstroPy.** `fits.getdata(path, 2)` or `ext=2` reads HDU 2, and
  `ext=-1` the last HDU. With no `ext`, it reads the primary HDU, or HDU 1 when the primary HDU
  has no data, which is where a catalogue file keeps its table, as AstroPy chooses.

## Column types

A column's type is its `TFORM`: a repeat count and a type code, such as `12A` for 12 bytes of
text or `D` for one 64-bit float. A field's type says which codes it reads, and the reader
checks the code before it reads a value:

| Field | The table's column holds |
| --- | --- |
| `f64` | floats (`D`, `E`) or whole numbers (`B`, `I`, `J`, `K`), with `TSCAL` and `TZERO` applied |
| `f32` | 32-bit floats (`E`), bytes (`B`) or 16-bit whole numbers (`I`), with `TSCAL` and `TZERO` applied |
| `i8` to `i64`, `u8` to `u32` | whole numbers (`B`, `I`, `J`, `K`), unscaled or with a whole `TZERO` alone, each value within the field's range |
| `u64` | whole numbers as above, or a `K` column with `TZERO = 9223372036854775808`, which is how a table stores `u64`s |
| `bool` | logical values (`L`), or one bit (`X`) |
| `str` | text (`A`) of any width |

- **Scaling is AstroPy's.** A column with `TSCAL` and `TZERO` holds `TZERO + TSCAL * stored`,
  and a stored 0 with a negative `TSCAL` and no `TZERO` reads as -0.
  Read as floats, every column is scaled, in `f64`. Read as whole numbers, a column scaled by
  anything but a whole `TZERO` is a `ValueError`, since its values need not be whole; a whole
  `TZERO` is how a table stores unsigned numbers, `I` with `TZERO = 32768` for a `u16`, `J`
  with `TZERO = 2147483648` for a `u32`, and `B` with `TZERO = -128` for an `i8`.
- **Text is read as AstroPy reads it**: the bytes of the cell up to the first 0 byte, without
  the spaces at their end. The bytes must be UTF-8; the FITS standard allows ASCII alone.
- **Floats keep every bit.** An unscaled `D` column is the file's bits, a NaN's payload
  included; an `E` column read as `f64` is each `float32` widened exactly.

## Missing values

A table marks a missing value four ways: a whole number equal to the column's `TNULL`, a
logical byte of 0 instead of `T` or `F`, a NaN in a float column, and an empty text. AstroPy's
`Table.read` masks three of them; it reads the logical 0 as `False`, with a warning. A field
that may be `None` reads each as `None`, as `HIP` and `VMAG` do above. A field that may not:

| Field | A missing value |
| --- | --- |
| a float | is NaN, as AstroPy's unmasked data holds it |
| `str` | is the empty text `""` |
| a whole number or `bool` | is a `ValueError` that names the column and the row |

## Errors

`fits.getdata` into a frame raises `OSError` or `ValueError`, and the function that calls it
handles both or declares them:

| Error | When |
| --- | --- |
| `OSError` | The file cannot be read, is not FITS, is cut short, has no HDU `ext`, or has a header that does not say what the standard requires; the kind is `INVALID_DATA` for all but the first |
| `ValueError` | The HDU is an image, not a table; the characters of an [ASCII table's](#ascii-tables) number are none; the table has no column of a field's name (the message lists its columns); a column holds a type its field does not read; a value is missing where the field cannot hold `None`; a whole number is outside its field's range; a text is not UTF-8 |

Each message starts with the file's path and names the column, and a row where one is at
fault: `catalog.fits: column 'HIP', row 3: the value is missing, and the column's type has no
None`.

## ASCII tables

The oldest FITS catalogues are ASCII tables, `XTENSION = 'TABLE'`: each row is a line of characters,
`TBCOLn` says where a column starts in it, and `TFORMn` how it is written, `A8`, `I6`, `F10.5`,
`E15.7` or `D25.17`. `fits.getdata`, `hdu.data` of `fits.open`, `Table.read` and `Table.info` read
one as they read a binary table, from a gzipped file too (roadmap 4.2.5.11). The columns have
AstroPy's types:

| `TFORMn` | A field reads it as |
| --- | --- |
| `Aw` | `str` |
| `Iw`, up to 4 wide, up to 9, wider | 16-bit, 32-bit and 64-bit whole numbers, so any type they fit, or a float |
| `Fw.d`, `Ew.d`, `Dw.d` | `f64` |

A number that is blank, or is written as `TNULLn` says, is missing. In a column of whole numbers
AstroPy's `getdata` gives 0 for one. A number without a decimal point is read as it stands, as in
AstroPy, though the standard lets `F10.5` put a point before the last five digits. A column that is
not asked for is not parsed, so an error in it does no harm.

**Cost:** the table's rows are held in memory, and 300,000 rows of three numbers take 0.13 s, about
half of AstroPy's time and 15 times as long as the same rows in a binary table.

## Writing a table

`fits.writeto(filename, frame, overwrite=False)` writes a frame as a FITS file: an empty
primary HDU, then the frame as a binary table in HDU 1, one column for each field, named by the
field. A program that reads a table, keeps the bright stars and writes them out:

```python
import fits


class Star(Struct):
    NAME: str | None
    RA: f64
    DEC: f64
    VMAG: f64 | None
    HIP: i32 | None


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = fits.getdata("stars.fits", 1)
    fits.writeto("bright.fits", stars[stars.VMAG < 0.5], overwrite=True)
```

The file is the one AstroPy 8's `Table.write` writes for the same columns, byte for byte,
except for the columns AstroPy gets wrong, below. Each column is stored as AstroPy stores
it:

| Field | `TFORM` | Stored |
| --- | --- | --- |
| `f64`, `f32` | `D`, `E` | every bit of each value, a NaN's payload included |
| `i16`, `i32`, `i64` | `I`, `J`, `K` | as they are |
| `u8` | `B` | as they are |
| `u16`, `u32`, `u64` | `I`, `J`, `K` | shifted by `TZERO = 32768`, `2147483648` or `9223372036854775808`, as the standard stores unsigned numbers |
| `i8` | `B` | shifted by `TZERO = -128`, the standard's signed bytes |
| `i8 \| None`, `u16 \| None`, `u32 \| None` | `I`, `J`, `K` | as they are, in the next wider signed type, so that AstroPy finds the missing ones: see [Differences from AstroPy](#differences-from-astropy) |
| `bool` | `L` | `T` or `F` |
| `str` | `nA` | each text in `n` bytes, `n` the longest text's length and at least 1, followed by 0 bytes |

- **A missing value** is written as a table marks one: NaN in a float column, the byte 0 in a
  logical column, all 0 bytes in a text column, and the column's `TNULL` in a whole-number
  column. That `TNULL` is 999999, AstroPy's, when the stored type holds it and no value in the
  column is stored as 999999; otherwise it is the smallest stored value no value uses, such as
  -32768 in an `I` column. A `u64 | None` column's is 999999 or the next number no value is or is
  stored as. A column of 8-bit numbers whose values use all 256 stored values has
  no number left for `TNULL`, and is a `ValueError`.
- **Text must be ASCII**, all the standard allows in a table. Text that is not raises
  `ValueError` with Python's message, as AstroPy does: `'ascii' codec can't encode character
  '\xe9' in position 3: ordinal not in range(128)`. So must a column's name.
- **A column's name fits one card**: at most 68 characters once each quote is doubled. A longer
  one raises `ValueError` with AstroPy's message, `Column name must be a string able to fit in
  a single FITS card...`, where AstroPy raises `AssertionError`. A table has at most 999
  columns.
- **A file already there** raises `OSError` with the kind `FILE_EXISTS` and AstroPy's message,
  `File bright.fits already exists. If you mean to replace it then use the argument
  "overwrite=True".`, unless `overwrite=True`.
- **No `header=` yet.** The table's header is made from the frame's columns; giving one is a
  compile error. A column whose type a table cannot hold is a compile error that names it.

## What a frame does not read yet

These columns are a `ValueError` that names the column and says why, never read wrong:

- **More than one value in a row**, such as `3E`, a vector of three floats, `12X`, a field of
  12 bits, or `6A` with `TDIM = '(3,2)'`, an array of strings: a frame's column holds one value
  in each row. [`hdu.columns["VEC"].array`](#a-spectrum-in-each-row) reads rows of numbers.
- **Complex numbers**, `C` and `M`: a frame holds them, and is neither read from nor written to a
  table of a file with them. [`BinTableHDU.from_columns`](#tables-made-of-columns) writes them.
- **Variable-length arrays**, `P` and `Q`: roadmap 4.2.5.

Writing a frame's table with a header of the program, compressed tables and memory-mapping a table
larger than memory are roadmap 4.2.5's.

[`Table.read`](astrobaryon-table-fits.md) reads the same tables with the units of their
columns, and a column whose name is not a Baryon name, such as `B-V`, by `columns=`.

## Cost

The reader walks the headers of the HDUs before the table, reading 2,880 bytes at a time and
none of their data. Then it reads the table's rows once, in chunks of about 256 KiB, and copies
each column the schema names out of every chunk, turning its numbers from big-endian as it
copies. A float column is read out of a chunk by one strided
[`Array.frombuffer`](array-functions.md#bytes-as-numbers) and lands straight in its array; the
bytes of any other column are kept until its values are made from them. The table is never held
in memory whole: a frame costs its own size, one chunk, and the stored bytes of those of its
columns that are not floats.

When the schema names a quarter of the table's bytes or less, every core reads chunks of its own,
with 4 MiB of cells beside the frame (roadmap 4.2.5.27). Where 128 KiB or more of each row lie
between two columns of the schema, such as the spectra of a radio telescope, they are not read at
all. So two columns of a table larger than memory need the memory of two columns:

| Two `D` columns of a table of | Baryon | AstroPy 8.0.3, `memmap=True` |
| --- | --- | --- |
| 1.2 GB, 100 `D` columns, 1,500,000 rows, in the system's cache | 0.06 s, 35 MB | 0.04 s, 1,217 MB |
| The same, from an SSD | 0.69 s, 35 MB | 0.72 s, 1,217 MB |
| 20 GB, 100 `D` columns, 25,000,000 rows | 4.3 s, 0.40 GB | 12.6 s, 9.8 GB |
| 20 GB, with a spectrum of 32,768 channels in each of 152,000 rows | 0.05 s, 29 MB | 0.28 s, 5.7 GB |

The memory is the most the process had, and AstroPy's holds the parts of the file it touched, which
the system can take back. The files of 20 GB are empty but for their headers, since the machine's
disk has no room for more, so their times leave the disk out.

**A file that is cut short**, by a full disk or while another program is still writing it, is an
`OSError` in every way of reading a table, also when only bytes that nobody asked for are missing.
It never gives zeros.

Built with `--release` on a four-core Linux x86-64 container, a table of three columns, two `D`
and one `E`, reads 1,000,000 rows in 0.019 seconds and 10,000,000 rows in 0.18 seconds. In
AstroPy 8.0.2 on the same machine, `fits.getdata`, which maps the file into memory, followed by
the same three columns copied into arrays in the machine's byte order, as a frame holds them,
takes 0.018 and 0.13 seconds, so Baryon is 1.1 to 1.4 times slower. Both sides are timed inside
the process, Python's start left out; `getdata` alone reads nothing until a column is used. The
difference is copies: Baryon copies each float twice, out of the chunk and into the column,
where NumPy copies it once.

Writing builds the file in memory once, the size of the table, then writes it in one call. Each
column's values are copied out of the frame in one step, then placed in the rows, a block of
4,096 rows at a time, every column in turn, each number's bytes turned around to big-endian as
it is placed, so each byte is copied once more and the block stays in the cache. Built with
`--release` on the same container, a table of 1,000,000 rows of ten `D` columns, 80 MB, is
written in 0.157 seconds, the fastest of five runs; AstroPy 8.0.3's `Table.write` of the same
table, the same bytes, takes 0.41 seconds there, so Baryon is 2.6 times faster. Both are timed
inside the process, on one core, from the frame or table in memory to the file closed.

## Tables made of columns

`fits.BinTableHDU.from_columns` makes a table of a list of `fits.Column`s, as in AstroPy (roadmap
4.2.19.7). A frame's fields are known when a program is compiled; a list of columns can be built, and
their names and formats chosen, while it runs.

```python
import fits


def main() -> Raises[None, OSError | KeyError | ValueError | fits.VerifyError]:
    fluxes = Array([1.5, 0.25])
    columns = [
        fits.Column(name="target", format="8A", array=["M31", "M33"]),
        fits.Column(name="flux", format="E", unit="Jy", array=fluxes),
        fits.Column(name="counts", format="3J", array=Array([[1, 2, 3], [4, 5, 6]])),
    ]
    table = fits.BinTableHDU.from_columns(columns, name="CATALOG")
    fits.HDUList([fits.PrimaryHDU(), table]).writeto("catalog.fits", overwrite=True)

    with fits.open("catalog.fits") as hdul:
        stored = hdul["CATALOG"].columns
        print(stored.names, stored.formats, stored["flux"].unit)
        ratio = fits.ColDefs([fits.Column(name="ratio", format="D", array=fluxes / 2.0)])
        wider = fits.BinTableHDU.from_columns(stored + ratio)
        print(wider.columns.names, len(wider.header))
```

It prints:

```text
['target', 'flux', 'counts'] ['8A', 'E', '3J'] Jy
['target', 'flux', 'counts', 'ratio'] 17
```

| Code | Gives | Does |
| --- | --- | --- |
| `fits.Column(name, format, unit="", *, null=None, disp="", dim="", bzero=0.0, start=None, array=...)` | `fits.Column` | a column and its cells. `array` is a list or an `Array` of numbers, `bool`s or text, or a rank-2 `Array` of numbers with a row for each cell; without it the column has no rows |
| `column.name`, `.unit`, `.disp`, `.dim`, `.null`, `.start` | `str`, and for the last two `int` or None | what the column's cards say, `""` for none. They can be set |
| `column.format`, `.bzero`, `.bscale` | `str`, and `f64` or None | how its cells are stored. They cannot be set |
| `fits.ColDefs(columns)` | `fits.ColDefs` | a list of columns with AstroPy's names on it |
| `columns.names`, `.formats`, `.units` | `list[str]` | one for each column |
| `columns["flux"]`, `columns[0]`, `len(columns)`, `a + b` | | a column by its name, as written or else in any case, or by its place; how many there are; the columns of both. No such name raises AstroPy's `KeyError` |
| `columns.add_col(column)`, `.del_col(name)`, `.change_name(name, new_name)`, `.change_unit(name, new_unit)` | `None` | change the columns, not a table made of them |
| `columns.info()` | `None` | prints what the columns' cards say, as AstroPy does |
| `hdu.columns` | `fits.ColDefs` | the columns of a table, of a file or made here. Raises `ValueError` for an image |
| `fits.BinTableHDU.from_columns(columns, header=None, name=None, *, ver=None)` | `fits.HDU` | the table of a list of columns or a `ColDefs`. The cards of `header` follow the table's own, without those that say how a table is laid out |

- **`format`** is a count and a letter: `L` for `bool`, `B` for `u8`, `I`, `J` and `K` for `i16`,
  `i32` and `i64`, `E` and `D` for `f32` and `f64`, `C` and `M` for `complex64` and `complex128`, and
  `20A` for text of up to 20 characters. NumPy's `f4`, `f8`, `i2`, `i4` and `i8` are taken too.
- **The numbers are converted to the format**, a float to a whole number by cutting its fraction.
  Text is cut to the format's length, and spaces at its end are left out.
- **`bzero=32768`** in an `I` column, `2147483648` in a `J` or `2.0**63` in a `K` stores unsigned
  numbers, and `-128` in a `B` column signed bytes.
- **`null`** is the stored whole number that stands for a missing one, and `dim="(3,2)"` says that the
  six numbers of a cell are two rows of three.
- **A shorter column is filled up** with 0, or empty text, to the length of the longest.
- **A column holds its cells as a file stores them**, so that one type, `fits.Column`, serves every
  kind and a list can mix them. [`column.array`](#a-spectrum-in-each-row) makes numbers of them.
- **`hdu.columns` reads no cell.** `from_columns` reads them from the file, which must still be
  there, and copies them as they are stored.
- **A column of a list needs a copy** to go in another one, `stored["flux"].copy()`, as any element
  does.
- **`print(columns)`** writes AstroPy's text, a line for each column, such as
  `name = 'flux'; format = 'E'; unit = 'Jy'`, and `print(columns["flux"])` that line alone.

What differs from AstroPy:

- A number the format cannot hold raises `ValueError`; AstroPy stores another number, `40000` as
  `-25536` in an `I` column, without a word. NaN and infinity in a column of whole numbers do too.
- A row with more or fewer numbers than the format says raises `ValueError`; AstroPy fills it up, or
  gives a flat array one number for each cell.
- Unsigned numbers of a file's column are filled up with 0, as are those of a new one; AstroPy fills
  the first with 32768.
- `dim` must be the shape of the format's count.
- **Not built yet:** columns of bits (`X`) and of rows of different lengths (`P`, `Q`), text of
  several strings in a cell, `bscale=`, `ascii=`, `nrows=` and `fill=`. `hdu.columns` names such
  columns of a file, and `from_columns` of one raises `ValueError`.

**Cost:** each column copies its cells once and `from_columns` once more. Of a file's table it reads
only the columns it is given.

## A spectrum in each row

Spectra often come as a table with few rows and long cells: Hubble's `x1d` and `sx1` files hold
the wavelengths, the fluxes and their errors of a whole exposure in one row, `1024D` and `1024E`. A
frame's column holds one value in each row, so read such a column by itself (roadmap 4.2.5.21):

```python
import fits


def main() -> Raises[None, OSError | ValueError | KeyError]:
    table = fits.open("obrt01010_sx1.fits")[1].columns
    wavelength = table["WAVELENGTH"].array[0].copy()
    flux = table["FLUX"].array[0].copy()
    print(wavelength[flux.argmax()], table["FLUX"].unit)
```

- **`column.array`** is an `Array[f64, 2]`: a row for each row of the table, with all its numbers, and
  one number for a plain column. A cell that `TDIMn` shapes, an image in each row, is one row too:
  `reshape` gives it its shape.
- **The numbers are what they mean**: `TZEROn` plus `TSCALn` times what is stored, and NaN where a
  whole number is `TNULLn`. This is AstroPy's `hdu.data["FLUX"]`; AstroPy's own `column.array` has the
  stored numbers of a column that is scaled.
- **Whole numbers above 2^53**, about 9e15, lose their last digits, since an `f64` has no more.
  Read a column of large identifiers, one in each row, [into a frame](#reading-a-table) with an `i64` field.
- **Each use reads the file**, on every core, but only the column's own bytes stay in memory, and
  128 KiB or more of a row beside them are not read. Keep the array in a variable to use it twice.
- **Text, `bool`s, complex numbers, rows of different lengths** (`P`, `Q`) and columns of an ASCII
  table raise `ValueError`, which says what the column holds. So does a damaged header whose `TFORMn`
  claims more bytes than a row has.

## Making an ASCII table

`fits.TableHDU.from_columns` makes an [ASCII table](#ascii-tables) of a list of `fits.Column`s, or of
the columns of another table, for a program or a journal that asks for one (roadmap 4.2.5.12).
Elsewhere a binary table is better: it is smaller, 15 times as fast to read, and keeps every digit.

```python
import fits


def main() -> Raises[None, OSError | ValueError | fits.VerifyError]:
    table = fits.TableHDU.from_columns([
        fits.Column(name="target", format="A8", array=["M31", "M33"]),
        fits.Column(name="flux", format="F8.3", unit="Jy", array=[1.5, 0.25]),
        fits.Column(name="counts", format="I6", start=20, array=[120, 7]),
    ], name="CATALOG")
    table.writeto("catalog.fits", overwrite=True)
    print(table.columns)
```

It prints:

```text
ColDefs(
    name = 'target'; format = 'A8'; start = 1
    name = 'flux'; format = 'F8.3'; unit = 'Jy'; start = 9
    name = 'counts'; format = 'I6'; start = 20
)
```

| Format | A value is written as |
| --- | --- |
| `A8` | text of up to 8 characters |
| `I6` | a whole number, at the right end of 6 characters |
| `F8.3` | a number with 3 digits after the point |
| `F` | as `F16.7` |
| `E15.7`, `D25.17` | a number with a power of ten, `1.5000000E+00` or `1.50000000000000000D+00` |
| `L`, `B` or `I`, `J`, `K`, `E`, `D` | what holds every value of the binary format: `A1`, `I10`, `I11`, `I21`, `E15.7`, `D25.17` |

- **`start`** is the character of a row the column starts at, counted from 1. Without it a column
  follows the one before it at once.
- **`null=-1`** says that -1 stands for a missing number.
- **A number wider than its format** raises `ValueError` with AstroPy's message, `Value '123456.00'
  does not fit into the output's itemsize of 6.`
- **NaN and infinity** are written `nan` and `inf`, as AstroPy writes them, and both read them. The
  FITS standard has no text for them, so another program may not.
- `fits.TableHDU.from_columns` takes `header`, `name` and `ver` as `fits.BinTableHDU.from_columns`
  does, which in turn makes a binary table of columns with these formats.

For `F` alone AstroPy writes `TFORM1 = 'F'`, which gives no width, and six digits after the point.
Where AstroPy stops with an error or writes other numbers, Baryon writes the table: columns of
binary formats without a `null`, unsigned numbers, and a file's columns with one. Unsigned numbers past
2⁶³ are written, but neither reads them back. A column that starts before the end of the one before
it is a `ValueError`; AstroPy warns and writes one over the other.

**Cost:** 300,000 rows of three numbers take 0.20 s to make and write, against AstroPy's 0.45 s, the
same bytes, built with `--release` on a four-core Linux x86-64 container.

## A table as text files to edit

`fits.tabledump` writes a binary table as text files that an editor can change, and `fits.tableload`
makes a table of them again (roadmap 4.2.5.13):

```python
import fits


def main() -> Raises[None, OSError | KeyError | ValueError | fits.VerifyError]:
    stars = fits.BinTableHDU.from_columns([
        fits.Column(name="target", format="4A", array=["M31", "M33"]),
        fits.Column(name="mag", format="E", array=[3.5, 5.75]),
    ])
    stars.writeto("stars.fits", overwrite=True)
    fits.tabledump("stars.fits", "stars.txt", "stars.cd", "stars.h", overwrite=True)
    with open("stars.txt") as file:
        print(file.read())
    edited = fits.tableload("stars.txt", "stars.cd", "stars.h")
    edited.writeto("edited.fits", overwrite=True)
```

It prints:

```text
"M31 " "     3.50000000000000"
"M33 " "     5.75000000000000"

```

| Code | Does |
| --- | --- |
| `fits.tabledump(filename, datafile=None, cdfile=None, hfile=None, ext=1, overwrite=False)` | writes the rows to `datafile`, which is `stars_1.txt` of `stars.fits` when left out, and the columns to `cdfile` and the header to `hfile` when they are given. A file already there that is not empty raises `OSError` unless `overwrite` |
| `fits.tableload(datafile, cdfile, hfile=None)` | gives the `fits.HDU` of the table. Without `hfile` it has only the cards that say how the table is laid out. A line about a column of more than 10,000 characters raises a `ValueError` |

- **The data file** has a line for each row and the values apart by spaces. Quotes are needed only
  around a text with a space in it. `1` and `0` stand for `True` and `False`.
- **The file of columns** has a line for each: the name, format, display format, unit, shape, missing
  number, scale and zero, with `""` for one it does not have.
- **A float has 15 digits**, as AstroPy writes it, so a `D` column can lose its last one or two.
- **Not built yet:** columns of bits, of rows of different lengths and of scaled numbers raise
  `ValueError`.

The files are AstroPy's byte for byte, but for three things that AstroPy's `tableload` fails on: a
unit with a space is in quotes, the missing number 0 is written, and a complex number with a negative
imaginary part is `1-2j`, not `1+-2j`, which is read too. AstroPy's `tableload` writes `False` as a
missing value and gives each column an empty `TDIM` card; Baryon's does neither, and it reads
unsigned numbers, which AstroPy's cannot.

## For AstroPy users

| AstroPy | Baryon | Differences |
| --- | --- | --- |
| `from astropy.io import fits` | `import fits` | None |
| `fits.getdata("stars.fits", 1)` | `stars: DataFrame[Star] = fits.getdata("stars.fits", 1)` | The program names the columns it wants and their types |
| `Table.read("stars.fits", hdu=1)` | The same `fits.getdata` call, or [`Table.read`](astrobaryon-table-fits.md) by the same name | Missing values are masked as `Table.read` masks them |
| `data["RA"]`, `data.field("RA")` | `stars.RA`, `stars["RA"]` | A frame's column, not a NumPy array view |
| `fits.open(path)[1].data` | `stars: DataFrame[Star] = fits.open(path)[1].data` | The frame's type is written, and each use reads the file ([Opening a file](data-files.md#opening-a-file)) |
| `hdu.data["FLUX"]` of a column with an array in each row | `hdu.columns["FLUX"].array` | An `Array[f64, 2]` ([A spectrum in each row](#a-spectrum-in-each-row)) |
| Variable-length array (`P`, `Q`) and complex (`C`, `M`) columns | Not built | A schema naming one is refused ([What a frame does not read yet](#what-a-frame-does-not-read-yet)) |
| `Table.write("bright.fits")`, `fits.writeto(path, fits_rec)` | `fits.writeto("bright.fits", frame)` | The same bytes, except an `i8` column, a missing `bool` and a missing whole number, below; a `header` goes to `fits.BinTableHDU` |
| `BinTableHDU(table, header, name="STARS")` | `fits.BinTableHDU(frame, header, name="STARS")` | A `DataFrame` ([Writing a file of several HDUs](data-files.md#writing-a-file-of-several-hdus)) |
| `fits.Column`, `fits.ColDefs`, `BinTableHDU.from_columns`, `hdu.columns` | The same names | [Tables made of columns](#tables-made-of-columns) |
| `TableHDU.from_columns` | The same name | [Making an ASCII table](#making-an-ascii-table) |

The worked example is [`observing_list.byn`](../examples/observing_list.byn), which reads a
table AstroPy wrote into a frame and prints the values AstroPy reads, side by side with its
AstroPy version in [Star catalogs](catalogs.md#side-by-side-with-astropy).

## Validation

`tests/build/fits_tables_write.rs` writes frames of every column type, with and without
`None`, at their extreme values, and a table of no rows, and expects the files AstroPy 8.0.3
wrote for the same columns (`tests/fixtures/fits_tables_write/`) byte for byte; for the
departures below, the files the FITS standard describes, which the fixtures' script checks
AstroPy reads back with the values written.

`tests/build/fits_tables.rs` reads tables that AstroPy 8.0.2 wrote
(`tests/fixtures/fits_tables/`): every fixed-size type code with its extreme values, AstroPy's
unsigned and signed-byte columns, `TSCAL` and `TZERO` scaling, `TNULL`, NaN, empty text and
logical missing values, tables in later HDUs, an empty table, and a table of 100 rows whose
reading crosses a chunk's end. It expects every value AstroPy's `Table.read` gives for the same
file. The columns a frame does not hold yet are checked for the error that names them.

## Differences from AstroPy

- **Four kinds of column are written as the FITS standard stores them**, where AstroPy 8.0.3 writes
  a file that does not read back as the values written:
  - an `i8` column is `B` with `TZERO = -128`, which AstroPy reads back with the right values,
    as floats; AstroPy writes it as a logical column, `L`, so every value but 0 reads back
    `True`;
  - an `i8`, `u16` or `u32` that may be `None` is written in the next wider signed type, with
    no `TZERO`. AstroPy compares `TNULL` with the shifted value rather than the stored one, so
    in a shifted column it finds no missing value, and it cannot read an unsigned column whose
    `TNULL` is below 0. A frame reads the wider column back as the field's own type. No type is
    wider than a `u64`, so AstroPy reads a missing `u64` as a number, 2^63 + `TNULL`; Baryon
    and other readers of the standard find it;
  - a missing `bool` is the byte 0, the standard's null; AstroPy writes the value under its
    mask;
  - a missing whole number is marked by a `TNULL` no value in the column uses, 999999 where it
    fits; AstroPy always writes 999999, cut to the type, 16959 in an `I` column and 63 in a `B`
    column, so a value equal to it reads back as missing.

  The other columns are AstroPy's bytes. `tests/fixtures/fits_tables_write/` holds both kinds
  of file and checks what AstroPy reads from each.

- **The result is a `DataFrame`**, not AstroPy's `FITS_rec`, a NumPy record array, nor a
  `Table`: its columns are read by name, `stars.RA` or `stars["RA"]`, and filtered, sorted and
  grouped as any [frame](dataframes.md) is.
- **The program names the columns and their types**, and only those are read.
- **Missing values follow `Table.read`**, which masks them, rather than `getdata`, which gives
  the stored numbers: a `TNULL` value is `None` or an error, never the stored number. In a column
  of `u16`, `u32` or `u64`, which a table stores shifted by `TZERO`, both numbers `TNULL` can mean
  are missing: the stored one, as the standard says, and the value itself, as AstroPy writes and
  reads it. So a missing number in a file AstroPy wrote is missing here.

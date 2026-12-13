# FITS binary tables

[What builds today](status.md#data-files) says which parts of this chapter the compiler builds
into programs yet.

Astronomy's catalogues, the lists of stars, galaxies and sources that surveys such as
Hipparcos, Gaia and SDSS publish, mostly arrive as FITS binary tables: an HDU (a header and
data unit of a [FITS file](data-files.md#fits-files)) whose header names each column and its
type, and whose data is rows of fixed size, stored big-endian. `fits.getdata(filename, ext)`
reads one into a [`DataFrame`](dataframes.md) when the program says the result is a frame, with
AstroPy's names ([decision 0079](../decisions/0079-fits-binary-tables-read-into-frames.md),
roadmap 4.2.5.1). The reader is written in Baryon from the FITS standard 4.0, so a program that
reads tables needs no other library.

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
- **The HDU is `ext`, as in AstroPy.** `fits.getdata(path, 2)` or `ext=2` reads HDU 2. With no
  `ext`, it reads the primary HDU, or HDU 1 when the primary HDU has no data, which is where a
  catalogue file keeps its table, as AstroPy chooses.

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

- **Scaling is AstroPy's.** A column with `TSCAL` and `TZERO` holds `TZERO + TSCAL * stored`.
  Read as floats, every column is scaled, in `f64`. Read as whole numbers, a column scaled by
  anything but a whole `TZERO` is a `ValueError`, since its values need not be whole; a whole
  `TZERO` is how a table stores unsigned numbers, `I` with `TZERO = 32768` for a `u16`, `J`
  with `TZERO = 2147483648` for a `u32`, and `B` with `TZERO = -128` for an `i8`.
- **Text is read as AstroPy reads it**: the bytes of the cell up to the first 0 byte, without
  the spaces at their end. The bytes must be UTF-8; the FITS standard allows ASCII alone.
- **Floats keep every bit.** An unscaled `D` column is the file's bits, a NaN's payload
  included; an `E` column read as `f64` is each `float32` widened exactly.

## Missing values

A table marks a missing value four ways, and AstroPy's `Table.read` masks all four: a whole
number equal to the column's `TNULL`, a logical byte of 0 instead of `T` or `F`, a NaN in a
float column, and an empty text. A field that may be `None` reads each as `None`, as `HIP` and
`VMAG` do above. A field that may not:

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
| `ValueError` | The HDU is an image or an ASCII table, not a binary table; the table has no column of a field's name (the message lists its columns); a column holds a type its field does not read; a value is missing where the field cannot hold `None`; a whole number is outside its field's range; a text is not UTF-8 |

Each message starts with the file's path and names the column, and a row where one is at
fault: `catalog.fits: column 'HIP', row 3: the value is missing, and the column's type has no
None`.

## What a frame does not read yet

These columns are a `ValueError` that names the column and says why, never read wrong:

- **More than one value in a row**, such as `3E`, a vector of three floats, `12X`, a field of
  12 bits, or `6A` with `TDIM = '(3,2)'`, an array of strings: a frame's column holds one value
  in each row.
- **Complex numbers**, `C` and `M`: a frame's column does not hold complex numbers yet.
- **Variable-length arrays**, `P` and `Q`: roadmap 4.2.5.

Writing tables, ASCII tables (`XTENSION = 'TABLE'`), compressed tables, `fits.open` and its
list of HDUs, choosing an HDU by its `EXTNAME`, and memory-mapping a table larger than memory
are roadmap 4.2.5's. A column whose name is not a Baryon name, such as `B-V`, cannot be a
field yet.

## Cost

The reader walks the headers of the HDUs before the table, reading 2,880 bytes at a time and
none of their data. Then it reads the table's rows once, in chunks of about 256 KiB, and copies
each column the schema names out of every chunk, turning its numbers from big-endian as it
copies. A float column is read out of a chunk by one strided
[`Array.frombuffer`](array-functions.md#bytes-as-numbers) and lands straight in its array; the
bytes of any other column are kept until its values are made from them. The table is never held
in memory whole: a frame costs its own size, one chunk, and the stored bytes of those of its
columns that are not floats.

Built with `--release` on a four-core Linux x86-64 container, a table of three columns, two `D`
and one `E`, reads 1,000,000 rows in 0.019 seconds and 10,000,000 rows in 0.18 seconds. In
AstroPy 8.0.2 on the same machine, `fits.getdata`, which maps the file into memory, followed by
the same three columns copied into arrays in the machine's byte order, as a frame holds them,
takes 0.018 and 0.13 seconds, so Baryon is 1.1 to 1.4 times slower. Both sides are timed inside
the process, Python's start left out; `getdata` alone reads nothing until a column is used. The
difference is copies: Baryon copies each float twice, out of the chunk and into the column,
where NumPy copies it once.

## For AstroPy users

| AstroPy | Baryon | Differences |
| --- | --- | --- |
| `from astropy.io import fits` | `import fits` | None |
| `fits.getdata("stars.fits", 1)` | `stars: DataFrame[Star] = fits.getdata("stars.fits", 1)` | The program names the columns it wants and their types |
| `Table.read("stars.fits", hdu=1)` | The same `fits.getdata` call | Missing values are masked as `Table.read` masks them |
| `data["RA"]`, `data.field("RA")` | `stars.RA`, `stars["RA"]` | A frame's column, not a NumPy array view |
| `fits.open(path)[1].data` | Not built | Headers are read with `fits.getheader` ([FITS files](data-files.md#fits-files)) |
| Variable-length array (`P`, `Q`), complex (`C`, `M`) and vector columns | Not built | A schema naming one is refused ([What a frame does not read yet](#what-a-frame-does-not-read-yet)) |
| `fits.writeto`, `BinTableHDU.from_columns` | Not built | Writing tables is roadmap 4.2.5.2 |

The worked example is [`observing_list.byn`](../examples/observing_list.byn), which reads a
table AstroPy wrote into a frame and prints the values AstroPy reads, side by side with its
AstroPy version in [Star catalogs](catalogs.md#side-by-side-with-astropy).

## Validation

`tests/build/fits_tables.rs` reads tables that AstroPy 8.0.2 wrote
(`tests/fixtures/fits_tables/`): every fixed-size type code with its extreme values, AstroPy's
unsigned and signed-byte columns, `TSCAL` and `TZERO` scaling, `TNULL`, NaN, empty text and
logical missing values, tables in later HDUs, an empty table, and a table of 100 rows whose
reading crosses a chunk's end. It expects every value AstroPy's `Table.read` gives for the same
file. The columns a frame does not hold yet are checked for the error that names them.

## Differences from AstroPy

- **The result is a `DataFrame`**, not AstroPy's `FITS_rec`, a NumPy record array, nor a
  `Table`: its columns are read by name, `stars.RA` or `stars["RA"]`, and filtered, sorted and
  grouped as any [frame](dataframes.md) is.
- **The program names the columns and their types**, and only those are read.
- **Missing values follow `Table.read`**, which masks them, rather than `getdata`, which gives
  the stored numbers: a `TNULL` value is `None` or an error, never the stored number.

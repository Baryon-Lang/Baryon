# 0079. FITS binary tables are read into a `DataFrame` by `fits.getdata`, typed by the context

Status: Accepted
Date: 2026-12-09
Roadmap: 4.2.5.1

## Context

The 0.5.0 prototype's name lookup (roadmap 4.2.4.3) reads the catalogues users point it at, and
the chief designer added FITS binary tables to its formats on 2026-12-08
([0.5.0 plan, question 8](../design/astrobaryon-0.5.0-plan.md#q8-catalog-file-formats-in-the-prototype)).
Roadmap 4.2.5.1 is that slice of 4.2.5: read-only `BINTABLE` extensions with fixed-size
columns, `TSCAL`/`TZERO` scaling and `TNULL` missing values.

[Decision 0044](0044-fits-images-and-headers.md) built images and headers in a `fits` module
with AstroPy's names, and left tables to 4.2.5. Three questions remain:

1. **Which call reads a table, into what?** AstroPy has two: `fits.getdata(path, ext)`, which
   gives a `FITS_rec`, a NumPy record array, and `Table.read(path)`, which gives a `Table`
   with masked columns. Baryon has no record arrays yet (roadmap 3.25) and no `Table` (roadmap
   4.2.6); it has the `DataFrame` ([decision 0045](0045-dataframe.md)), which CSV and Parquet
   files already read into.
2. **How a compiled program knows the columns.** As with Parquet, the file says, but only when
   the program runs.
3. **What a missing value is.** `getdata` gives the stored `TNULL` number and NaN; `Table.read`
   masks a `TNULL` number, a NaN, an empty string and a logical 0.

## Decision

The chief designer accepted this record on 2026-12-09 (card 134).

1. **`fits.getdata(filename, ext)` reads a binary table into a `DataFrame` when the context
   needs a frame**, as it reads an image into an `Array` when the context needs an array
   (decision 0044, part 2): `stars: DataFrame[Star] = fits.getdata("hip.fits", 1)`. The name
   is AstroPy's, and the rule that the context types the result is decision 0044's; no new
   function is added. With no `ext`, the primary HDU is read, or HDU 1 when the primary HDU has
   no data, as AstroPy chooses.
2. **The frame's struct names the columns and their types**, as `DataFrame.read_parquet`'s
   does: each field reads the column whose `TTYPE` is its name, else that name in any case, as
   AstroPy finds a column. A field's type says which type codes it reads, checked before a
   value is read; the reference page lists them.
3. **Missing values are `Table.read`'s.** A `TNULL` number, a logical 0, a NaN and an empty
   string are `None` in a field that may be `None`. In one that may not, a float keeps its NaN
   and a `str` its empty text, as AstroPy's unmasked data holds them, and a whole number or a
   `bool` raises `ValueError` naming the column and the row.
4. **Scaling is AstroPy's.** Floats read `TZERO + TSCAL * stored`. Whole numbers read a column
   with no scaling or a whole `TZERO` alone, which is how FITS stores unsigned numbers and
   signed bytes, and a `K` column with `TZERO = 2**63` only as `u64`.
5. **Errors are `OSError` for the file and `ValueError` for the fit.** `OSError`, with the kind
   `INVALID_DATA`, for a file that is not FITS, is cut short, lacks the HDU, or has a header
   that breaks the standard, as decision 0044 raises; `ValueError` for an HDU that is not a
   binary table, a missing column, or a column its field does not read, as `read_parquet`
   raises. The call is `Raises[DataFrame[S], OSError | ValueError]`.
6. **What a frame cannot hold is refused by name**: columns of more than one value per row,
   complex numbers and variable-length arrays raise `ValueError` saying why. They come with
   record arrays (3.25), complex frame columns, and the rest of 4.2.5.
7. **The reader is Baryon code in the standard library**, as the Parquet reader is: the
   compiler passes it the column names and calls one function per column type.

## Consequences

- A catalogue in FITS reads in the same three lines as one in CSV or Parquet, so the name
  lookup and any analysis treat the three formats alike.
- An AstroPy user writes the `getdata` they know; the transition guide (4.2.11) lists the
  differences: a frame instead of a `FITS_rec`, the program naming the columns, and missing
  values masked as `Table.read` masks them.
- Reading a table never puts it in memory whole: the reader reads each column in chunks of
  rows, so a frame costs its own size.
- A column whose name is not a Baryon name, such as `B-V`, cannot be read until frames have a
  way to name such a column; the lookup's column map (4.2.4.3) will need one.
- `fits.open`, writing tables and ASCII tables stay in 4.2.5, and the `Table` of 4.2.6 may
  later read the same files with `Table.read`.

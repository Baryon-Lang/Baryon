# FITS binary tables Baryon must write

These files were written by AstroPy 8.0.3 with NumPy 2 on Linux x86-64, by
[`generate.py`](generate.py) in this directory, which also checks what AstroPy's `Table.read`
reads back from each. The build test in
[`../../build/fits_tables_write.rs`](../../build/fits_tables_write.rs) writes the same columns
with `fits.writeto(filename, frame)` and expects these files byte for byte (roadmap 4.2.5.2).

Each file has an empty primary HDU and the table in HDU 1.

- `types.fits`: AstroPy's `Table.write` of five rows of one column of each type a frame holds,
  with no missing value: `F64` (`D`) and `F32` (`E`) with -0.0, infinities, a NaN and extreme
  values; `I16` (`I`), `I32` (`J`) and `I64` (`K`) at their limits; `U8` (`B`); `U16`, `U32`
  and `U64`, stored shifted by `TZERO`; `FLAG` (`L`); and `NAME` (`6A`), one value empty.
- `missing.fits`: AstroPy's `Table.write` of missing values where AstroPy writes them as Baryon
  does: NaN in `F64` and `F32`, `TNULL = 999999` in `I32` and `I64`, and empty text in `NAME`.
- `departures.fits`: the three kinds of column AstroPy writes so that they do not read back,
  built with `fits.Column` as the FITS standard stores them, which is what Baryon writes:
  `I8` as `B` with `TZERO = -128` (AstroPy writes `L`, and reads every value but 0 back as
  `True`); `SEEN`, whose missing value is the byte 0 (AstroPy writes the value under the mask);
  `I16` and `U8`, whose `TNULL` is the smallest stored value, -32768 and 0, since 999999 does
  not fit (AstroPy writes 16959 and 63, 999999 cut to the type); and `TAKEN`, a `J` column
  holding 999999, whose `TNULL` is therefore -2147483648 (AstroPy would write 999999 and read
  the value back as missing). `fits.Column` writes no null logical, so the script sets that
  byte after writing.
- `shifted.fits`: the types a table stores shifted by `TZERO`, each with a missing value, built
  with `fits.Column`. AstroPy compares `TNULL` with the shifted value, so it finds no missing
  value in a shifted column, and cannot read an unsigned one whose `TNULL` is below 0. `I8`,
  `U16` and `U32` are therefore the next wider signed types, `I`, `J` and `K`, unshifted; `U64`
  has no wider type, and AstroPy reads its missing value as a number.
- `empty.fits`: AstroPy's `Table.write` of a column `ID` (`J`) and no rows.

To record them again, run `python3 generate.py` in this directory.

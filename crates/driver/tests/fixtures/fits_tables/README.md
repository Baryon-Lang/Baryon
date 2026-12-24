# FITS binary tables written by AstroPy

These files were written by AstroPy 8.0.2 with NumPy 2.5.5 on Linux x86-64, by
[`generate.py`](generate.py) in this directory. The build tests in
[`../../build/fits_tables.rs`](../../build/fits_tables.rs) read them with `fits.getdata` into
frames and expect the values AstroPy's `Table.read` gives, so the tests show that Baryon reads
AstroPy's tables (decision 0079, roadmap 4.2.5.1) without Python running in the tests.

Each file has an empty primary HDU and the table in HDU 1, except `several.fits`.

- `catalog.fits`: four stars, with `NAME` (`12A`, one empty), `RA` and `DEC` (`D`), `VMAG`
  (`E`, one NaN), `HIP` (`J` with `TNULL = -1`, one missing) and `SEEN` (`L`).
- `types.fits`: three rows of one column of every fixed-size type code, `L`, `X`, `B`, `I`, `J`,
  `K`, `5A`, `E` and `D`, their extreme values among them, and AstroPy's unsigned columns `U2`
  (`I`, `TZERO = 32768`), `U4` (`J`, `TZERO = 2147483648`) and `U8` (`K`,
  `TZERO = 9223372036854775808`), and the signed bytes `S1` (`B`, `TZERO = -128`).
- `scaled.fits`: `TEMP` (`I`, `TSCAL = 0.01`, `TZERO = 100`, reading 100.0, 101.5 and 99.25),
  `COUNT` (`I`, `TNULL = -99`, the second missing) and `FLUX` (`E`, `TSCAL = 2`, `TZERO = 1`,
  reading 1, 3 and 11). AstroPy scales values as it writes them, so the script writes the stored
  numbers and adds the scaling cards after.
- `refused.fits`: columns a frame does not hold: `VEC` (`3E`), `Z` (`C`), `VLA` (`PJ`), `WORDS`
  (`6A` with `TDIM = '(3,2)'`) and `BITS` (`12X`), beside `ID` (`J`).
- `several.fits`: a primary image, an image extension, and two tables, `ID` 1 to 3 in HDU 2
  and 10 and 20 in HDU 3.
- `wide.fits`: 100 rows of 4,012 bytes, `PAD` (`4000A`), `VALUE` (`D`, `row * 0.5`) and `ID`
  (`J`, `row * 1000 - 7`), so the reader's chunks of about 256 KiB end inside the table.
- `unsigned.fits`: `Table.write` of `U2`, `U4` and `U8`, unsigned columns whose second value is
  missing. AstroPy marks it by a `TNULL` that is the value, 16959 or 999999, where the standard
  has the stored number.
- `empty.fits`: a table with the column `ID` and no rows.

To record them again, run `python3 generate.py` in this directory.

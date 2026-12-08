# FITS (`fits`) oracle fixtures

These pre-computed FITS fixtures and JSON reference manifests were generated on Linux x86-64
using:

- Python `3.12.16` (pinned `uv run`)
- `astropy 8.0.3`
- `numpy 2.5.5`

CI does not run Python; it runs compiled Baryon programs against these committed fixtures.

## Regenerating

From this directory (`crates/driver/tests/oracle/fixtures/fits/`), run:

```sh
uv run --with numpy==2.5.5 --with astropy==8.0.3 python3 generate.py
```

## Files

- `generate.py`: deterministic generator script.
- `dtypes.fits`: all 10 numeric dtypes (`u8`, `i8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64`,
  `f32`, `f64`) across HDU 0–9 with boundary values (`i64::MIN`, `u64 > i64::MAX`, `±inf`,
  `-0.0`).
- `specials.fits`: `f32` and `f64` arrays including `inf`, `-inf`, `nan`, `-0.0`, and subnormals.
- `shapes.fits`: 1D, 2D, 3D, and 4D non-square arrays checking FITS axis reversal.
- `scaling.fits`: positive and negative `BSCALE`/`BZERO` scaling across integer (`BITPIX=16`,
  `32`) and float (`BITPIX=-32`) images.
- `multi_skip.fits`: empty primary HDU, a `BinTableHDU` at HDU 1, and `ImageHDU` extensions at
  HDUs 2 and 3.
- `headers.fits`, `continue_card.fits`, `edit_base.fits`: `str`, `int`, `float`, and `bool` header
  cards covering empty strings, space-only strings, trailing spaces, doubled apostrophes, slashes
  inside quotes, `i64` extremes, Fortran `D`-exponent floats, `COMMENT`/`HISTORY` valueless cards,
  `CONTINUE` long strings, and the base header for writer mutation tests.
- `bad_magic.fits`, `truncated.fits`: corrupt and truncated files for `OSError(INVALID_DATA)`.
- `reading.json`, `headers.json`, `writing.json`: expected `astropy.io.fits` outputs, exact
  little-endian value bytes (hex), parsed header values, and byte-for-byte writer digests
  (`FNV-1a` and `SHA-256`).

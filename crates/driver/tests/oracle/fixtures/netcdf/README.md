# NetCDF (`netCDF4`) oracle fixtures

These pre-computed NetCDF fixtures and JSON reference manifests were generated on Linux x86-64
using:

- Python `3.12.16` (pinned `uv run`)
- `netCDF4 1.7.5.1.post1` (linked against `netcdf-c 4.10.1`, `HDF5 2.2.0`)
- `numpy 2.5.5`

CI does not run Python; it runs compiled Baryon programs against these committed fixtures.

## Regenerating

From this directory (`crates/driver/tests/oracle/fixtures/netcdf/`), run:

```sh
uv run --with numpy==2.5.5 --with netCDF4==1.7.5.1.post1 python3 generate.py
```

## Files

- `generate.py`: deterministic generator script.
- `classic.nc`, `cdf2.nc`, `nc4.nc`, `nc4_classic.nc`: multi-format datasets covering
  `NETCDF3_CLASSIC`, `NETCDF3_64BIT_OFFSET`, `NETCDF4`, and `NETCDF4_CLASSIC` across all
  classic numeric dtypes (`i1`, `i2`, `i4`, `f4`, `f8`), special floats (`inf`, `-inf`, `nan`,
  `-0.0`), 1D–4D shapes, unlimited record variables with gaps and 4-byte padding,
  `f32`/`f64` `scale_factor`/`add_offset`, `_FillValue`, global and variable attributes, and
  (`nc4.nc`) `zlib`/`shuffle` filters and non-divisible chunks.
- `nc4_short_rec.nc`, `nc4_u1.nc`, `nc4_i8.nc`, `nc4_group.nc`, `nc4_fletcher32.nc`, `cdf5.nc`,
  `classic_char.nc`, `bad_magic.nc`, `bad_cdf_ver.nc`: dedicated files for documented unsupported
  features ("Not built yet" in `docs/reference/data-files.md`) and corrupt/invalid headers.
- `edges.nc`, `zero_rec.nc`: subscripting edge cases (positive/negative indices and slices,
  negative steps, clamping, partial multi-axis subscripts, scalar 0D variable, 0-record
  unlimited variable) and attribute edge cases.
- `reading.json`, `edges.json`, `writing.json`: expected `netCDF4` outputs, exact little-endian
  value bytes (hex), dimensions/attributes metadata, and byte-for-byte writer digests (`FNV-1a`
  and `SHA-256`).

# HDF5 (`h5by`) oracle fixtures

These pre-computed HDF5 fixtures and JSON reference manifests were generated on Linux x86-64
using:

- Python `3.12.16`
- `h5py 3.16.0` (linked against `HDF5 2.0.0`)
- `numpy 2.5.5`

CI does not run Python; it runs compiled Baryon programs against these committed fixtures.

## Regenerating

From this directory (`crates/driver/tests/oracle/fixtures/hdf5/`), run:

```sh
uv run --with numpy==2.5.5 --with h5py==3.16.0 python3 generate.py
```

## Files

- `generate.py`: deterministic generator script.
- `dtypes_earliest.h5`, `dtypes_latest.h5`: all 10 numeric dtypes (`i8`..`i64`, `u8`..`u64`,
  `f32`, `f64`) in little-endian and big-endian, with special numeric values (`NaN`, `±inf`,
  `-0.0`, subnormals, integer limits, `u64 > i64::MAX`), across `libver="earliest"` and
  `libver="latest"`.
- `layouts.h5`, `layouts_earliest.h5`: implicit chunk index, custom non-zero fill values on
  unallocated contiguous and chunked datasets, grown/shrunk resized datasets, 4D datasets,
  zero-sized `(0,)` and `(3, 0, 4)` datasets, 1-element 1D/2D/3D, non-divisible `(7, 5, 3)`
  edge chunks, and compact datasets.
- `filters_earliest.h5`, `filters_latest.h5`, `corrupt_fletcher.h5`: `shuffle`, `fletcher32`,
  `gzip` (levels 0, 1, 9), combined pipelines, big-endian filtered chunks, odd-byte 1-byte chunks
  (`(7,)`), >360-word Fletcher-32, `0xFFFF` checksum edge case, incompressible random data, `lzf`
  error case, and a corrupted Fletcher-32 checksum trailer.
- `edges.h5`, `edges_earliest.h5`: negative indices/slices, out-of-range steps, chunk-skipping
  strides, partial axes, ellipsis subscripts, `u64` / fixed-length / vlen / special float /
  big-endian / 2D / dense / unsupported attributes, deeply nested and dense groups, hard links
  and soft links.
- `reading.json`, `edges.json`, `writing.json`: expected `h5py` outputs, exact little-endian
  value bytes (hex), error messages, and `h5py` byte-for-byte file digests (`FNV-1a` and
  `SHA-256`) for `h5by` writing checks.

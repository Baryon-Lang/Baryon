# Data files that claim an enormous dataset

Two whole, valid files whose one dataset has `2**58` values, more bytes than any computer holds,
and stores none of them. `crates/driver/tests/build/damaged_data_files.rs` reads them: a read must
raise `OSError`, not end the program (roadmap 1.9.2196). The test makes its other damaged files
from the fixtures beside this directory, by changing a few bytes.

- `enormous.h5`: `d`, `f8` in chunks of 4, written by h5py 3.16.
- `enormous.nc`: `air`, `f8` over `(t,)` in chunks of 4, NetCDF-4, written by `netCDF4` 1.7.6.

To write them again, run this in this directory:

```text
import h5py
import netCDF4

with h5py.File("enormous.h5", "w") as file:
    file.create_dataset("d", shape=(2**58,), chunks=(4,), dtype="f8")
with netCDF4.Dataset("enormous.nc", "w") as file:
    file.createDimension("t", 2**58)
    file.createVariable("air", "f8", ("t",), chunksizes=(4,))
```

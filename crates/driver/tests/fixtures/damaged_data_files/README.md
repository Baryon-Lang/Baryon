# Data files that claim an enormous dataset, and one that looks damaged

The first two are whole, valid files whose one dataset has `2**58` values, more bytes than any
computer holds, and stores none of them. `crates/driver/tests/build/damaged_data_files.rs` reads
them: a read must raise `OSError`, not end the program (roadmap 1.9.2196). The test makes its other
damaged files from the fixtures beside this directory, by changing a few bytes.

- `enormous.h5`: `d`, `f8` in chunks of 4, written by h5py 3.16.
- `enormous.nc`: `air`, `f8` over `(t,)` in chunks of 4, NetCDF-4, written by `netCDF4` 1.7.6.
- `lossless.fits`: two compressed images of 3 by 5 `f4`s that AstroPy 8.0.3 kept without loss, but
  whose headers name a dither, which means nothing without a `ZSCALE` column. They must read.

To write them again, run this in this directory:

```text
import h5py
import netCDF4
import numpy
from astropy.io import fits

with h5py.File("enormous.h5", "w") as file:
    file.create_dataset("d", shape=(2**58,), chunks=(4,), dtype="f8")
with netCDF4.Dataset("enormous.nc", "w") as file:
    file.createDimension("t", 2**58)
    file.createVariable("air", "f8", ("t",), chunksizes=(4,))
image = numpy.arange(15, dtype="f4").reshape(3, 5) * numpy.float32(1.1)
images = [
    fits.CompImageHDU(
        image,
        compression_type="GZIP_1",
        quantize_level=0.0,
        quantize_method=method,
        dither_seed=7,
    )
    for method in (1, 2)
]
fits.HDUList([fits.PrimaryHDU(), *images]).writeto("lossless.fits")
```

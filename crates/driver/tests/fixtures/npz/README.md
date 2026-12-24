# `.npz` archives written by NumPy and Python

These archives were written by NumPy 2.5.3 and Python 3.13's `zipfile` on Linux x86-64. The build
tests in [`../../build/npz.rs`](../../build/npz.rs) read them with `Array.load(path)["x"]`, and
compare what `Array.savez` writes with `named.npz` byte for byte, so the tests show that Baryon
and NumPy share `.npz` archives (decision 0043) without Python running in the tests.

- `named.npz`: a table given by position and three arrays by name, uncompressed.
- `compressed.npz`: `numpy.savez_compressed` of a table of 400 rows and a short array.
- `lzma.npz`: an array compressed with LZMA, which NumPy never writes and Baryon refuses.
- `bomb.npz`: 16 KB that unpack to three numbers and 16 MB of zeros after them, with a false
  checksum, which only a reader that unpacks everything would notice.
- `wide.npz`: two arrays with the ZIP64 records Python writes for a file past 2 GiB.

To record them again, run this in this directory:

```text
import numpy as np, zipfile, io, struct
grid = np.array([[0.0, 1.0, 2.0], [10.0, 11.0, 12.0]])
small = np.array([1, -2, 300], dtype=np.int16)
flags = np.array([True, False, True])
waves = np.array([1 + 2j, -0.5j])
np.savez("named.npz", grid, small=small, flags=flags, waves=waves)
np.savez_compressed("compressed.npz", grid=np.tile(grid, (200, 1)), small=small)

def npy(array):
    file = io.BytesIO()
    np.save(file, array)
    return file.getvalue()

with zipfile.ZipFile("lzma.npz", "w", zipfile.ZIP_LZMA) as archive:
    archive.writestr("x.npy", npy(grid[0]))
bomb = np.lib.format.magic(1, 0) + struct.pack("<H", 118)
bomb += b"{'descr': '<f8', 'fortran_order': False, 'shape': (3,), }".ljust(117) + b"\n"
with zipfile.ZipFile("bomb.npz", "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
    archive.writestr("x.npy", bomb + grid[0].tobytes() + bytes(16 << 20))
raw = open("bomb.npz", "rb").read()
crc = struct.pack("<I", zipfile.ZipFile("bomb.npz").getinfo("x.npy").CRC)
open("bomb.npz", "wb").write(raw.replace(crc, bytes(4)))
zipfile.ZIP64_LIMIT = 200  # what Python does past 2 GiB, in a small file
np.savez("wide.npz", grid=grid, small=small)
```

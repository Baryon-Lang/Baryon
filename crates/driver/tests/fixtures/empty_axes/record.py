"""Writes files whose arrays have an axis of length 0 beside axes whose product no `i64` holds
(roadmap 1.9.1319): `image.fits`, `variable.nc` and `dataset.h5`. The readers of AstroPy 8.0.3,
netCDF4 1.7 and h5py 3 raise `ValueError: array is too big` for each.

Run it here with h5py installed: `python3 record.py`.
"""

import struct

import h5py


def named(text):
    """`text` as a classic NetCDF file holds a name: its length, then its bytes, padded to 4."""
    data = text.encode()
    return struct.pack(">i", len(data)) + data + b"\0" * (-len(data) % 4)


cards = ["SIMPLE  =                    T", "BITPIX  =                   16"]
cards += ["NAXIS   =                    3", "NAXIS1  =                    0"]
cards += ["NAXIS2  =           4294967296", "NAXIS3  =           4294967296", "END"]
with open("image.fits", "wb") as out:
    out.write("".join(f"{card:<80}" for card in cards).ljust(2880).encode())

lengths = [0, 4294967295, 4294967295]
header = b"CDF\x02" + struct.pack(">i", 0)
header += struct.pack(">ii", 10, 3)
for name, length in zip("xyz", lengths):
    header += named(name) + struct.pack(">I", length)
header += struct.pack(">ii", 0, 0)
header += struct.pack(">ii", 11, 1) + named("v") + struct.pack(">iiii", 3, 0, 1, 2)
header += struct.pack(">ii", 0, 0) + struct.pack(">iI", 3, 0)
header += struct.pack(">q", len(header) + 8)
with open("variable.nc", "wb") as out:
    out.write(header)

with h5py.File("dataset.h5", "w") as out:
    out.create_dataset("d", shape=(0, 2**32, 2**32), dtype="i2")

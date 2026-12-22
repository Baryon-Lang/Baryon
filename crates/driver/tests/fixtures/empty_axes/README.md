# Empty arrays with huge axes

Three small files whose array has an axis of length 0 beside axes whose product no `i64` holds
(roadmap 1.9.1319): a FITS image, a NetCDF variable and an HDF5 dataset. AstroPy, netCDF4 and h5py
open each and raise `ValueError: array is too big` when it is read, and Baryon raises `OSError` with
`ErrorKind.INVALID_DATA`. `record.py` writes them.

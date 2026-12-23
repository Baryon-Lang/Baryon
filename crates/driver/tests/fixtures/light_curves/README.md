# Light curves in the layout of TESS and Kepler

These files were written by AstroPy 8.0.3 with NumPy 2 on Linux x86-64, by
[`generate.py`](generate.py) in this directory. The build tests in
[`../../build/light_curves.rs`](../../build/light_curves.rs) read them with `TimeSeries.read`
(roadmap 4.2.6.10) and compare with what the script prints: AstroPy's times.

- `tess.fits`: six rows, two of them without a time and one without a flux, a second column of 64-bit
  floats, and the units that the
  telescope's files give, `BJD - 2457000, days`, `e-/s` and `pixels`.
- `kepler.fits`: the same columns from Kepler, with the times in a column `T`, as some of its
  files have them.
- `pixels.fits`: a TESS file whose table holds no light curve, by its name.

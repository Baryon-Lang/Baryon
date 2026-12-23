# FITS tables with units AstroPy wrote

These files were written by AstroPy 8.0.3 with NumPy 2 on Linux x86-64, by
[`generate.py`](generate.py) in this directory. The build tests in
[`../../build/table_fits.rs`](../../build/table_fits.rs) read them with `Table.read` and
`Table.info`, and write `units.fits` again with `Table.write` (roadmap 4.2.6.7).

- `units.fits`: eighteen columns of floats, each in a unit of its own: some that FITS has, some
  that it writes in others, such as `bar` as `10**5 Pa`, and one that is a plain number's. Baryon
  must write these bytes when it writes the table it read.
- `stars.fits`: a column of each kind, with missing values, notes, a name that is not a Baryon
  name, two values in one row, and, added by hand as archives have them, a unit that is not one
  and a unit on a column of texts.
- `parts.fits`: a distance with a description, a `SkyCoord` in FK5 and a `Time` in TDB. Cards other
  than the columns' own hold the frame and the scale, so the columns of these two cannot be read
  as plain ones.
- `image.fits`: an image and no table.

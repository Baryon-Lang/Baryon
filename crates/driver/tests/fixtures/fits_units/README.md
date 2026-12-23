# FITS tables with units AstroPy wrote

These files were written by AstroPy 8.0.3 with NumPy 2 on Linux x86-64, by
[`generate.py`](generate.py) in this directory. The build tests in
[`../../build/table_fits.rs`](../../build/table_fits.rs) and
[`table_fits_times.rs`](../../build/table_fits_times.rs) read them with `Table.read` and
`Table.info`, and write `units.fits` again with `Table.write` (roadmap 4.2.6.7 and 4.2.6.11).

- `units.fits`: eighteen columns of floats, each in a unit of its own: some that FITS has, some
  that it writes in others, such as `bar` as `10**5 Pa`, and one that is a plain number's. Baryon
  must write these bytes when it writes the table it read.
- `stars.fits`: a column of each kind, with missing values, notes, a name that is not a Baryon
  name, two values in one row, and, added by hand as archives have them, a unit that is not one
  and a unit on a column of texts.
- `parts.fits`: a distance with a description, a `SkyCoord` in FK5 and a `Time` in TDB. Cards other
  than the columns' own hold the frame and the scale, so the columns of these two cannot be read
  as plain ones.
- `times.fits`: a column of random times in each of the seven scales, beside numbers, and a leap second
  in the last. Baryon must write these bytes when it writes the table it read.
- `dates.fits`: times as archives have them: in one number, as text, with a scale by an older name or by
  the table's own; with a missing one; and columns that say what a `Time` does not hold. The build test
  compares the first five with the times that the script prints, AstroPy's.
- `elapsed.fits`: the same table, whose numbers count from a date in its header.
- `image.fits`: an image and no table.

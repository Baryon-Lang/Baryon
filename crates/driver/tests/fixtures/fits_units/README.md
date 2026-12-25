# FITS tables with units AstroPy wrote

These files were written by AstroPy 8.0.3 with NumPy 2 on Linux x86-64, by
[`generate.py`](generate.py) in this directory. The build tests in
[`../../build/table_fits.rs`](../../build/table_fits.rs),
[`table_fits_times.rs`](../../build/table_fits_times.rs) and
[`table_fits_positions.rs`](../../build/table_fits_positions.rs) read them with `Table.read` and
`Table.info`, and write `units.fits` again with `Table.write` (roadmap 4.2.6.7, 4.2.6.11 and
4.2.6.14).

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
- `counted.fits`: eight tables of times that count from a date in the header, in the forms of Chandra's and
  NICER's events, a series of dates in days, a table of good time intervals, one with an offset in two
  parts, and three that a `Time` is not made of: a column with a scale of its own, one in the scale GPS
  and one in milliseconds.
- `far.fits`: five tables of times that count from a date in the header to a day that no date can name,
  by a row, by the header's date or by the seconds added to each row, and one with a missing time.
- `positions.fits`: the positions of [`../ecsv_tables/positions.ecsv`](../ecsv_tables/README.md), in
  fifteen forms. Baryon must write these bytes when it writes the table it read.
- `positions-far.fits`: positions with parts in other units, one of 32-bit floats and one of scaled whole
  numbers. `positions-far-expected.txt` holds what AstroPy reads from it.
- `positions-lost.fits`: positions that say more than a `SkyCoord` or the file's reader holds.
- `image.fits`: an image and no table.
- `several.fits`: an image named `FLUX` and two tables, `STARS` and `GALAXIES`, whose widths are in
  different units. `several.fits.gz` is the same file gzipped.

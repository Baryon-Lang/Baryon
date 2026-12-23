# ECSV tables AstroPy wrote

These files were written by AstroPy 8.0.3 with NumPy 2 on Linux x86-64, by
[`generate.py`](generate.py) in this directory. The build tests in
[`../../build/astronomy_tables.rs`](../../build/astronomy_tables.rs) read them with `Table.read`
and write them again with `Table.write` (roadmap 4.2.6.2 and 4.2.6.3).

- `types.ecsv`: 24 rows of a column of each kind a frame reads, separated by commas. Texts hold
  quotes, commas, spaces, `#`, line ends and letters outside ASCII; floats hold NaN, infinities,
  -0.0 and the smallest `f64`; five columns have missing values; two have a unit, and one is
  named `B-V`, which is not a Baryon name.
- `types-written.ecsv`: the same table as AstroPy writes it without `delimiter=`. Baryon must
  write these bytes.
- `empty.ecsv`: the same columns and no rows.
- `units.ecsv`: twelve columns of floats, each in one unit, read into fields of another unit of the
  same kind.
- `units-expected.txt`: the values AstroPy converts those columns to, with `Quantity.to_value`.
- `gap.ecsv`: a column with a unit and a missing value in its second row.
- `objects.ecsv`: a `Time` in the TDB scale, a `SkyCoord` in FK5, an `Angle` and a quantity. The
  header alone holds the scale and the frame, so the columns of the first two cannot be read as
  plain ones.
- `times.ecsv`: sixteen columns of times, one in each format a Baryon `Time` has, over six scales
  and every precision. Baryon must write these bytes when it writes the table it read.
- `times-expected.txt`: for each of those columns its scale and precision, then the two parts of each
  Julian date, as AstroPy reads the file.
- `times-lost.ecsv`: times that say more than a `Time` holds: one missing, some taken at a place on
  Earth, some in the format `plot_date`, and some with their own UT1 offsets; and plain numbers.
- `catalog.ecsv`: a table for `Table.info`, with notes, two descriptions, five column names that
  are not Baryon names, two of which give one field name, and units that `astrobaryon.units` spells
  another way or that have a number in front.
- `unitless.ecsv`: three columns of quantities without a unit, `u.dimensionless_unscaled`, one of
  them of `f32`s and one with a missing value, whose own lines in the header do not say so; one in
  percent; and plain numbers.
- `mask.ecsv`: a column whose missing values are marked in a second column, AstroPy's `data_mask`.
- `positions.ecsv`: a column of positions in each of eleven frames, with distances, motions and times
  of observation. Baryon must write these bytes when it writes the table it read.
- `positions-far.ecsv`: Galactic positions with distances in kiloparsecs, one of them unknown, proper
  motions and velocities; `positions-far-expected.txt` holds the distances in parsecs, the second
  motions and the velocities.
- `positions-lost.ecsv`: positions that say more than `Table.read` reads: a frame of a place on
  Earth, one centred on the Galaxy, x, y and z, a time with a place, an equinox in UTC, and one that is
  missing; and plain numbers.

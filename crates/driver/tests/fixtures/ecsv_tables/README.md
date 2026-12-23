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
- `catalog.ecsv`: a table for `Table.info`, with notes, two descriptions, five column names that
  are not Baryon names, two of which give one field name, and units that `astrobaryon.units` spells
  another way or that have a number in front.
- `mask.ecsv`: a column whose missing values are marked in a second column, AstroPy's `data_mask`.

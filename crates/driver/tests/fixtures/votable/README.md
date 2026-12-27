# VOTable files

These files were written by AstroPy 8.0.3 with NumPy 2 on Linux x86-64, by
[`generate.py`](generate.py) in this directory. The build tests in
[`../../build/table_votable.rs`](../../build/table_votable.rs) read them with `Table.read` and
`Table.info`, and write `units.vot` again with `Table.write` (roadmap 4.2.6.6).

- `units.vot`: eighteen columns of floats, each in a unit of its own: some that the VOUnits standard
  has, and some that it writes in others, such as `bar` as `100000Pa`. Baryon must write these bytes
  when it writes the table it read, but for the comment that names the program.
- `tabledata.vot`, `binary.vot`, `binary2.vot`: one table with a column of each type, the largest and
  smallest numbers of each, missing values and texts with markup and letters beyond ASCII, its rows
  as text and in the format's two binary forms.
- `archive.vot`: a table as an archive serves it, whose text stands in `generate.py`: elements with a
  prefix, comments, notes, a frame and a time scale, numbers that stand for missing ones, units of
  older versions, references, a `CDATA` section and a number in hexadecimal. The names and values are
  made up.
- `archive.vot.gz`: the same file, compressed.
- `several.vot`: three tables in two `RESOURCE`s, which `table_id=` chooses among: `stars` with three
  rows in arcminutes, one with no `ID` and the name `middle` with two rows in degrees, in `BINARY2`,
  and `far` with four rows in arcseconds.

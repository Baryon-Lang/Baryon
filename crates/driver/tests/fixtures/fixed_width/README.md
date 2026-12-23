# Tables of text at fixed places

AstroPy 8.0.3 with NumPy 2 on Linux x86-64 wrote these files, by [`generate.py`](generate.py) in this
directory, but for `archive.tbl`, whose text stands in that script. The build tests in
[`../../build/table_ipac.rs`](../../build/table_ipac.rs) read them with `Table.read` and `Table.info`
(roadmap 4.2.6.15).

- `stars.tbl`, `stars.bars`, `stars.dashes`, `stars.plain`: one table in the formats `ascii.ipac`,
  `ascii.fixed_width`, `ascii.fixed_width_two_line` and `ascii.fixed_width_no_header`, with columns of
  floats, whole numbers, `bool`s and texts, missing values, NaN and infinity, the largest and smallest
  `i64`, and letters beyond ASCII. Baryon must write these bytes when it writes the table it read.
- `empty.tbl`: the IPAC header of a table of no rows.
- `archive.tbl`: an IPAC table as an archive serves it: types cut short, dashes in the header, a text
  of its own for missing values in each column, notes, and a value that goes on over two lines. The
  names and values are made up.

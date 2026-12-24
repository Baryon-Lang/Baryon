# Tables of the CDS and the AAS journals

[`generate.py`](generate.py) in this directory made these files. The build tests in
[`../../build/table_mrt.rs`](../../build/table_mrt.rs) read them with `Table.read` and `Table.info`
(roadmap 4.2.6.16 and 4.2.6.17).

- `stars.mrt`: a table AstroPy 8.0.3 wrote with NumPy 2 on Linux x86-64, with units, floats with and
  without an exponent, the largest and smallest `i64`, missing values and letters beyond ASCII.
  Baryon must write these bytes when it writes the table it read.
- `archive.dat`: a ReadMe of the CDS with its table below, whose text stands in `generate.py`: missing
  values that are blank, a number or dashes, limits, a description over two lines, colons between
  columns, notes, and units such as `10-3W/m2`. The names and values are made up.
- `ReadMe`, `bright.dat`, `field_1.dat.gz`: a catalog of the CDS, made up too, whose `ReadMe` describes
  the files of its tables, one of them by the pattern `field_*.dat`.

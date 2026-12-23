# Columns of plain numbers with AstroPy's unit `''`

These files were written by AstroPy 8.0.3 with NumPy 2 on Linux x86-64, by
[`generate.py`](generate.py) in this directory. The build test in
[`../../build/table_dimensionless.rs`](../../build/table_dimensionless.rs) reads them (roadmap
1.9.1440).

`ratios.ecsv`, `ratios.fits` and `ratios.vot` hold one `QTable`: `ratio` and `single`, an `f64` and
an `f32` column in `u.dimensionless_unscaled`, `share` in percent, `bright` in magnitudes, and
`number`, a column of floats with no unit. Each format says `''` in its own way. An ECSV file and a
FITS table leave the unit out of the list of columns and hold it in AstroPy's notes on them, whose
second mention is a YAML alias, and a VOTable writes `unit=""`.

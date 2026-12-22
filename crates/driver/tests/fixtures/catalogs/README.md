# Star catalogs written by AstroPy

These files were written by AstroPy 8.0.2 with NumPy 2.5.5 and PyArrow 26 on Linux x86-64, by
[`generate.py`](generate.py) in this directory, which also prints the positions AstroPy's
`Angle` reads from the sexagesimal text. The build test in
[`../../build/catalogs.rs`](../../build/catalogs.rs) looks names up in them (decision 0080,
roadmap 4.2.4.3) and expects those positions.

Each holds the same five bright stars: Sirius, Canopus, Arcturus, Vega and Capella.

- `bright.csv`, `bright.ecsv`, `bright.parquet` and `bright.fits`: the columns `HIP` (whole
  numbers), `Name`, `Bayer` (such as `alf CMa`), `RAdeg` and `DEdeg` (degrees), `pmRA` and
  `pmDE` (mas/yr), `Plx` (mas) and `B-V`, a column whose name is not a Baryon name.
- `bright.tsv`: `name`, `ra` and `dec` as sexagesimal text, hours and degrees, and `epoch`.
- `bright.dat`: fixed-width text with no header, as the CDS writes it: the Hipparcos number in
  characters 0 to 5, the right ascension in 7 to 18, the declination in 20 to 31, and the name
  and Bayer name, separated by a comma, from 33 on.

`hdus.fits` holds two tables after an image: Sirius and Canopus in HDU 2, Vega and Capella in HDU
3, each with the columns `Name`, `RAdeg` and `DEdeg`. `image.fits` holds no table.

To record them again, run `python3 generate.py` in this directory.

`cells.byn` is a program that reads 25 right ascension cells written in different ways, wrong ones
among them (roadmap 1.9.1327). `cells.txt` holds what AstroPy 8.0.3's `Angle` reads from each;
run `python3 cells.py` in this directory to record it again.

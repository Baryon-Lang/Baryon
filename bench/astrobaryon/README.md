# AstroBaryon against AstroPy

The AstroBaryon prototype's benchmark (roadmap 4.2.14.1): each piece of the prototype that builds
today, timed in Baryon and in AstroPy 8 on the same inputs, with both answers checked against each
other. Performance work on AstroBaryon starts from these numbers and is measured against them. The
three cases of the sky and of time, `icrs_galactic`, `icrs_altaz` and `utc_tdb`, go through the
public `SkyCoord` and `Time`, as a user's program does. A driver test, `build/sky_benchmark.rs`,
builds the program and compares its checksums at 100 inputs with AstroPy's.

## Run it

You need a built `baryon` and Python 3 with AstroPy 8 and NumPy.

```sh
cargo build --release --package driver --package runtime
python3 bench/astrobaryon/run.py --baryon target/release/baryon
```

| Option | Effect | Default |
| --- | --- | --- |
| `--runs <n>` | Runs of each case on each side; the fastest counts | 3 |
| `--only <a,b,...>` | Run only the named cases | every case |
| `--scale <x>` | Multiply every case's size, `0.01` for a quick check | 1 |
| `--baryon <path>` | The compiler to build `main.byn` with | `baryon` on the `PATH` |

The run fails if a case's two checksums differ by more than one part in 10⁹, which leaves room
only for the order of a sum's rounding. It writes a 10-million-row FITS table and a
million-row CSV catalog, about 300 MB, in a temporary directory.

## How it is timed

- **Baryon**: `main.byn`, built with `baryon build --release`, runs one case in one process and
  times the work alone with `time.perf_counter`, after its inputs are built.
- **AstroPy**: `astropy_cases.py` runs the same case, in a fresh Python process for each run,
  timed the same way. Each case is written as an AstroPy user writes it, on NumPy arrays where
  AstroPy takes them, so AstroPy's side is vectorized and Baryon's is a loop of scalar calls.
- **Start-up** is reported apart, under the table: a Baryon program that does almost nothing,
  `python3 -c pass`, and Python importing what the AstroPy cases import.
- Both sides run on one core. `SkyCoord`, `Time` and the array functions run `prange` loops, which
  run on every core the process may use, so on Linux `run.py` starts the Baryon program under
  `taskset -c 0`. On macOS, which has no `taskset`, those cases use every core.

| Case | Baryon | AstroPy | Checksum |
| --- | --- | --- | --- |
| `angle_parse` | `Angle(text)` of each of n texts such as `"07h13m48.13s"` | `Angle(texts)` of the list | sum of degrees |
| `angle_format` | `to_string(precision=2)` of each of n angles | `to_string(precision=2)` of one array | total length |
| `earth` | `earth_geocentric_many` then `earth_geodetic_many` of arrays of n places | `EarthLocation.from_geodetic` then `to_geodetic` on arrays | sum of `z` and heights |
| `fits_read` | `getdata` of a 3-column table of n rows into a `DataFrame` | `fits.getdata`, then the three columns as arrays in the machine's byte order | sum of `ra`, rows |
| `catalog_lookup` | `Catalogs.lookup` of 1000 names in an n-row CSV catalog, its read included | `Table.read`, a name dictionary, the same 1000 names | sum of `ra` found |
| `icrs_galactic` | `SkyCoord.galactic` of one array | `SkyCoord.galactic` of one array | sum of `l` and `b` |
| `icrs_altaz` | `SkyCoord.transform_to(AltAz(...))` of one array, from Paranal at one time | `SkyCoord.transform_to(AltAz(...))` of one array | sum of azimuths and altitudes |
| `utc_tdb` | `Time(jd1, jd2, format="jd", scale="utc").tdb` of one array | `Time(jd1, jd2, scale="utc").tdb` of one array | sum of TDB − UTC in seconds |
| `erfa_era00`, `erfa_nut00a`, `erfa_dtdb`, `erfa_epv00` | the `erfa` routine on each of n dates | `pyerfa` on one array | sum of a result |

## Results

Linux x86-64, a shared cloud machine with 4 cores (Intel Xeon, 2.1 GHz) and 15 GB of memory,
2026-12-23: AstroPy 8.0.3, NumPy 2.5.5, pyerfa 2.0.1.5, Python 3.13.18, `baryon build --release`.
Seconds, fastest of 3; a ratio above 1 means Baryon is slower. Your numbers will differ.

```text
case                     n     Baryon    AstroPy   ratio  checksum
angle_parse         100000     0.0548     4.1597    0.01  agree
angle_format        100000     0.2663     0.9861    0.27  agree
earth              1000000     0.1367     0.1579    0.87  agree
fits_read         10000000     0.1538     0.1045    1.47  agree
catalog_lookup     1000000     1.3510     1.3560    1.00  agree
icrs_galactic      1000000     0.2439     0.1914    1.27  agree
icrs_altaz         1000000     0.4220     0.6975    0.61  agree
utc_tdb            1000000     6.5947    11.3487    0.58  agree
erfa_era00         1000000     0.0223     0.0201    1.11  agree
erfa_nut00a          10000     0.4258     0.5585    0.76  agree
erfa_dtdb           100000     0.5293     0.8056    0.66  agree
erfa_epv00           10000     0.3166     0.4168    0.76  agree

start-up: Baryon program 0.0014 s, python3 -c pass 0.0130 s,
  Python with the AstroPy imports 0.3923 s
```

The machine is shared, so a case moves by 10 to 20% from run to run.

What they say:

- **Text is where Baryon is ahead**: AstroPy parses angle text with a general grammar in
  Python, one string at a time, so reading text is about 75 times faster in Baryon, which reads
  the text's bytes once. Writing it is 3.7 times faster.
- **Of the sky transforms on one core, ICRS to `AltAz` is 1.7 times faster and ICRS to Galactic
  1.3 times slower**. On this machine's 4 cores, with no `taskset`, they take 0.133 s and
  0.083 s.
- **UTC to TDB is 1.7 times faster**. Nearly all of it is `dtdb`'s 787-term series, one call per
  date. On 4 cores it takes 1.66 s, 6.8 times faster than AstroPy on one.
- **ERFA's big routines are 1.3 to 1.5 times faster than `pyerfa`**, and a small one, `era00`,
  is about level.
- **`earth` is 1.2 times faster**, through the array functions, which settle the ellipsoid and
  the units once for all the places. `EarthLocation.from_geodetic` takes one place; arrays of
  places go through `earth_geocentric_many` and `earth_geodetic_many`.
- **`fits_read` is 1.5 times slower**, down from 11. `fits.getdata` maps the file into memory
  and reads nothing; the case then copies the three columns into native arrays, which is where
  AstroPy reads. Baryon reads the table's rows once, in chunks that stay in the processor's
  cache, and the strided `Array.frombuffer` (roadmap 1.14.26) copies a float column out of a
  chunk with its bytes swapped in one pass. What is left is one more copy per value than NumPy
  makes.
- **`catalog_lookup` is level**; it was 2.7 times slower. The CSV reader was 9% of
  the time then; the rest was the lookup's own code, which built each name's key a character at a
  time and copied the columns it had read. This benchmark also found a lookup that rebuilt a
  whole column for each name, 20 times slower at 10,000 rows; it is fixed.
- **Start-up**: a Baryon program starts in about 1 ms. Python with the AstroPy imports takes
  0.39 s before its first line of work, which the in-process times above leave out.

## Waiting cases

| Case | Waits for |
| --- | --- |
| `cosmology_distances` | the cosmology core (roadmap 4.2.8.1) |

A new case is a function in `main.byn`, its twin in `astropy_cases.py`, and a size in
`run.py`'s `SIZES`, with its checksum printed the same way on both sides.

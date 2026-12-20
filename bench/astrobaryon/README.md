# AstroBaryon against AstroPy

The AstroBaryon prototype's benchmark (roadmap 4.2.14.1): each piece of the prototype that
builds today, timed in Baryon and in AstroPy 8 on the same inputs, with both answers checked
against each other. Performance work on AstroBaryon starts from these numbers and is measured
against them. The cases the roadmap row names, a million positions from ICRS to Galactic and to
`AltAz` and a million times from UTC to TDB, time the sky and time engines' array forms, which
the public `SkyCoord` and an array `Time` will wrap; they are measured again when those land.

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
- **The engines**: the sky and time engines are standard-library files no program may import
  until the public classes wrap them, so `run.py` builds `main.byn` in a temporary package
  that holds copies of them, as their own tests do.
- **AstroPy**: `astropy_cases.py` runs the same case, in a fresh Python process for each run,
  timed the same way. Each case is written as an AstroPy user writes it, on NumPy arrays where
  AstroPy takes them, so AstroPy's side is vectorized and Baryon's is a loop of scalar calls.
- **Start-up** is reported apart, under the table: a Baryon program that does almost nothing,
  `python3 -c pass`, and Python importing what the AstroPy cases import.
- Both sides run on one core. The engines' array forms are `prange` loops, which run on every
  core the process may use, so on Linux `run.py` starts the Baryon program under
  `taskset -c 0`. On macOS, which has no `taskset`, those three cases use every core.

| Case | Baryon | AstroPy | Checksum |
| --- | --- | --- | --- |
| `angle_parse` | `Angle(text)` of each of n texts such as `"07h13m48.13s"` | `Angle(texts)` of the list | sum of degrees |
| `angle_format` | `to_string(precision=2)` of each of n angles | `to_string(precision=2)` of one array | total length |
| `earth` | `earth_geocentric_many` then `earth_geodetic_many` of arrays of n places | `EarthLocation.from_geodetic` then `to_geodetic` on arrays | sum of `z` and heights |
| `fits_read` | `getdata` of a 3-column table of n rows into a `DataFrame` | `fits.getdata`, then the three columns as arrays in the machine's byte order | sum of `ra`, rows |
| `catalog_lookup` | `Catalogs.lookup` of 1000 names in an n-row CSV catalog, its read included | `Table.read`, a name dictionary, the same 1000 names | sum of `ra` found |
| `icrs_galactic` | `rotate_degrees_many` through FK5 J2000 to Galactic of n directions | `SkyCoord.galactic` of one array | sum of `l` and `b` |
| `icrs_altaz` | `icrs_to_altaz_many` of n directions from Paranal at one time, the `Astrom` made once | `SkyCoord.transform_to(AltAz(...))` of one array | sum of azimuths and altitudes |
| `utc_tdb` | `convert_many` of n UTC dates to TDB at the geocentre | `Time(jd1, jd2, scale="utc").tdb` of one array | sum of TDB − UTC in seconds |
| `bls_fast` | `BoxLeastSquares.power` of a TESS sector's light curve (18,863 points) at n periods and 7 durations | the same | sum of power and transit times |
| `erfa_era00`, `erfa_nut00a`, `erfa_dtdb`, `erfa_epv00` | the `erfa` routine on each of n dates | `pyerfa` on one array | sum of a result |

## Results

Linux x86-64, a shared cloud machine with 4 cores (Intel Xeon, 2.3 GHz) and 15 GB of memory,
2026-12-14: AstroPy 8.0.2, NumPy 2.5.5, pyerfa 2.0.1.5, Python 3.13.18, `baryon build --release`.
Seconds, fastest of 3; a ratio above 1 means Baryon is slower. Your numbers will differ.

```text
case                     n     Baryon    AstroPy   ratio  checksum
angle_parse         100000     0.1648     2.9104    0.06  agree
angle_format        100000     0.1904     0.7053    0.27  agree
earth              1000000     0.0925     0.1259    0.73  agree
fits_read         10000000     0.1484     0.0950    1.56  agree
catalog_lookup     1000000     1.2504     1.0348    1.21  agree
icrs_galactic      1000000     0.1312     0.1545    0.85  agree
icrs_altaz         1000000     0.2038     0.5481    0.37  agree
utc_tdb            1000000    10.0445     8.5113    1.18  agree
erfa_era00         1000000     0.0160     0.0162    0.99  agree
erfa_nut00a          10000     0.6029     0.4102    1.47  agree
erfa_dtdb           100000     0.7301     0.5811    1.26  agree
erfa_epv00           10000     0.3357     0.3079    1.09  agree

start-up: Baryon program 0.0012 s, python3 -c pass 0.0104 s,
  Python with the AstroPy imports 0.3605 s
```

The machine is shared, so a case moves by 10 to 20% from run to run.

`bls_fast` was added 2026-12-20 (roadmap 4.2.14.9), on the same machine with AstroPy 8.0.3:

```text
case                     n     Baryon    AstroPy   ratio  checksum
bls_fast             36092     2.0135     2.8546    0.71  agree
```

What they say:

- **Text is where Baryon is ahead**: AstroPy parses angle text with a general grammar in
  Python, one string at a time, so reading text is 18 times faster in Baryon and writing it 3.7
  times faster.
- **The sky transforms are faster on one core**: ICRS to Galactic 1.2 times, ICRS to `AltAz` 2.7
  times. The engine runs each direction's whole path before the next, with the rotation
  matrices and the observer's `Astrom` made once, where AstroPy builds intermediate arrays at
  each step and its frame machinery around them.
- **UTC to TDB is 1.18 times slower**. Nearly all of it is `dtdb`'s 787-term series, one call
  per date; the engine reads its table once for all the dates, so the series itself is what
  costs. On this machine's 4 cores, with no `taskset`, it takes 2.83 s, 3.0 times faster than
  AstroPy on one; ICRS to `AltAz` takes 0.062 s and ICRS to Galactic 0.041 s.
- **ERFA's big routines are 1.1 to 1.5 times slower than `pyerfa`**, down from 4 to 8, and a
  small one, `era00`, is level. `nut00a`, `epv00` and `dtdb` hold large tables of coefficients,
  which the library stored as text and decoded on every call; they are now list displays of
  ERFA's C literals, which the compiler keeps as constant data, so a call copies its table and
  decodes nothing (roadmap 3.31.4). The copy is what is left: `nut00a` copies 17 000 numbers
  for 1365 terms.
- **`earth` is 1.4 times faster**, through the array functions, which settle the ellipsoid and
  the units once for all the places. `EarthLocation.from_geodetic` takes one place; arrays of
  places go through `earth_geocentric_many` and `earth_geodetic_many`.
- **`fits_read` is 1.6 times slower**, down from 11. `fits.getdata` maps the file into memory
  and reads nothing; the case then copies the three columns into native arrays, which is where
  AstroPy reads. Baryon reads the table's rows once, in chunks that stay in the processor's
  cache, and the strided `Array.frombuffer` (roadmap 1.14.26) copies a float column out of a
  chunk with its bytes swapped in one pass. What is left is one more copy per value than NumPy
  makes.
- **`catalog_lookup` is about level**, 1.2 times slower, down from 2.7. The CSV reader was 9% of
  the time; the rest was the lookup's own code, which built each name's key a character at a
  time and copied the columns it had read. This benchmark also found a lookup that rebuilt a
  whole column for each name, 20 times slower at 10,000 rows; it is fixed.
- **The box least-squares search is 1.4 times faster than AstroPy's C**, with its answers to
  the bit; it was up to 1.3 times slower. Nearly all of it is binning: C divides twice for
  each point at each period. The library finds the same cycle and bin by multiplying, as a
  light curve's next point usually falls in the cycle and often the bin of the one before,
  and divides only where a point lies within a rounding of an edge.
- **Start-up**: a Baryon program starts in about 1 ms. Python with the AstroPy imports takes
  0.36 s before its first line of work, which the in-process times above leave out.

## Waiting cases

| Case | Waits for |
| --- | --- |
| `cosmology_distances` | the cosmology core (roadmap 4.2.8.1) |

A new case is a function in `main.byn`, its twin in `astropy_cases.py`, and a size in
`run.py`'s `SIZES`, with its checksum printed the same way on both sides.

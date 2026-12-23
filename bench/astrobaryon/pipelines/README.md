# AstroBaryon pipelines against AstroPy

The end-to-end benchmark of roadmap 4.2.14.2: the three pipelines of the
[performance target](../../../docs/design/astrobaryon-performance-target.md), each written once
in Baryon and once in AstroPy 8 the way an astronomer writes it, timed stage by stage on the
same inputs, with each side's checksums compared. The target's verdict and its tables come from
this benchmark.

| Pipeline | Program | What it does |
| --- | --- | --- |
| A, survey catalog | [`catalog/main.byn`](catalog/main.byn) | Reads a million-row FITS table, converts ICRS to Galactic, moves the positions to J2000 by their motions, turns flux into AB magnitude and parallax into distance, writes a FITS table |
| B, cross-match and cosmology | [`crossmatch/main.byn`](crossmatch/main.byn) | Reads a million and two million rows, `match_to_catalog_sky`, keeps pairs within 1 arcsecond, joins them, adds `Planck18` luminosity distance and distance modulus, writes FITS and the first 100,000 rows as CSV |
| C, time series | [`timeseries/main.byn`](timeseries/main.byn) | 2,000 exposures of 500 sources at one site: UTC to TDB, the barycentric light travel time and BJD_TDB, `AltAz` and airmass, one time per row |

## Run it

You need a built `baryon`, `taskset`, and Python 3 with AstroPy 8 and NumPy.

```sh
cargo build --release --package driver --package runtime
python3 bench/astrobaryon/pipelines/run.py --baryon target/release/baryon --dir /tmp/pipelines
```

| Option | Effect | Default |
| --- | --- | --- |
| `--runs <n>` | Runs of each side; each stage's fastest counts | 3 |
| `--only <a,b,...>` | Run only the named pipelines: `catalog`, `crossmatch`, `timeseries` | all three |
| `--dir <path>` | Where the inputs are written once and kept | a temporary directory |
| `--rows <n>` | Rows of the first catalog | 1,000,000 |
| `--exposures <n>` | Exposures of pipeline C | 2,000 |
| `--python <path>` | The Python that has AstroPy | the one running `run.py` |
| `--baryon <path>` | The compiler to build each `main.byn` with | `baryon` on the `PATH` |

The inputs take about 120 MB, and the outputs as much again: `catalog.fits` (a Gaia-like
table), `second.fits` (the same sources moved by about 0.3 arcseconds and shuffled, and as many
unrelated ones) and `sources.fits` (500 sources for pipeline C), all from fixed seeds. The run
fails if a checksum differs between the sides by more than one part in 10⁹.

## How it is timed

- **AstroPy**: [`pipelines.py`](pipelines.py) runs each pipeline in a fresh process pinned to
  one core (`taskset -c 0`) and prints each stage's time with `time.perf_counter`. Pipeline C
  is the expert code, one `Time` per exposure broadcast against the sources; `--per-row` runs
  the obvious code instead, one time per row. AstroPy reads the IERS-A table AstroBaryon
  carries, so both sides use one UT1 and polar motion. Its import is reported apart.
- **Baryon**: each `main.byn`, built with `baryon build --release`, runs pinned to core 0 and
  then to cores 0 to 3, timing its stages the same way.
- **Totals** add the stages, leaving AstroPy's import out.

## Results

Recorded on 2026-12-14, pipeline B on 2026-12-22 and pipeline C on 2026-12-23 with `--runs 5`, on one 4-core
Intel Xeon at 2.3 GHz, AstroPy 8.0.3, NumPy 2.5.5, in seconds; the stage tables are in the
[performance target](../../../docs/design/astrobaryon-performance-target.md#measurements).

| Pipeline | AstroPy | Baryon, 1 core | Baryon, 4 cores |
| --- | --- | --- | --- |
| A, survey catalog | 2.777 | 1.052, 2.6 times | 0.627, 4.4 times |
| B, cross-match and cosmology | 14.619 | 6.187, 2.4 times | 2.908, 5.0 times |
| C, time series, against the expert code | 0.776 | 0.653, 1.2 times | 0.347, 2.2 times |

AstroPy's per-row code for pipeline C takes 131 s.

Every output agrees with AstroPy's: pipeline A bit for bit; pipeline B except the cosmology
integral's last bits, at most 6.5 × 10⁻¹⁶ apart relative to the value, and the CSV, which
writes the 32-bit `kmag` column with the shortest digits that read back as the same 32-bit
number, as pandas does, where AstroPy writes the 64-bit number's digits; pipeline C bit for
bit when AstroPy's `Time` carries no site.

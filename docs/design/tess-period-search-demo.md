# TESS period search demo

The chief designer chose this demo on 2026-12-20 as part of the 1.0.0 release demo: search every
2-minute light curve of one TESS sector for periodic signals and transits, with AstroPy's
`LombScargle` and `BoxLeastSquares` names, on every core of one machine, and show it beside the
same search written in AstroPy.

This document is the plan: the data and its size, the steps of the search, the AstroPy program it
is measured against, how its answers are checked, what has to be measured, and the roadmap rows
that build it. 1.0.0 carries the first 1,000 stars; the program, how to run it and its measured
results are in [`bench/applications/tess`](../../bench/applications/tess/README.md). The rows are
in [`ROADMAP.md`](../../ROADMAP.md), which stays the source of truth: this file cites them and
never copies their status.

A **light curve** is a star's brightness measured again and again over time. A
**periodogram** scores how well each trial period fits the light curve: `LombScargle` fits a
sine wave, which finds pulsating and spotted stars, and `BoxLeastSquares` (BLS) fits a box-shaped
dip, which finds a planet passing in front of its star (a **transit**).

## Verdict

- **The search is built, and its transit results are AstroPy's to the bit** (4.2.14.4). Six known
  planets are among its strongest candidates.
- **Nearly all the time is one step.** The box search is about 97% of the run in both programs,
  and AstroPy's is compiled C, so this demo pits Baryon against C, not against Python. Row
  4.2.14.9 took Baryon's from 1.25 times slower than that C to faster, on the same answers.
- **Baryon takes 61% of the time of AstroPy on 4 processes, and is 6.5 times faster than AstroPy
  as first written, on one core** ([measured](../../bench/applications/tess/README.md#results)). A
  sector is 20,000 independent stars, so an astronomer can split the
  AstroPy program over `multiprocessing` in a few lines. The demo leads with that figure
  and gives the one-core figure the performance target uses beside it (card 208). A larger lead
  needs the GPU (4.2.14.8) or wider vector instructions than every x86-64 processor has.
- **Speed does not buy better answers here.** The plan was to spend it on a finer search. Row
  4.2.14.6 measured that on planted planets: a denser grid of trial periods finds no more of them,
  and neither does ranking dips by signal to noise once false ones are counted
  ([accuracy](../../bench/applications/tess/README.md#accuracy)). It buys more stars in the same
  time.

## The data

TESS, NASA's Transiting Exoplanet Survey Satellite, watches one patch of sky, a **sector**, for
about 27 days, then moves on. In each sector of its first two years it recorded about 20,000
chosen stars every 2 minutes; sector 20, for example, ran from 2019-12-24 to 2020-01-20 with
20,000 such stars ([sector 20](https://tess.mit.edu/observations/sector-20/)). The Science
Processing Operations Center (SPOC) publishes one light curve file per star per sector.

| Fact | Value |
| --- | --- |
| Sector | Sector 20, 2019-12-24 to 2020-01-20 |
| Stars | 19,967, every one with a 2-minute light curve |
| Points per star | About 17,000 after cleaning (27 days at 720 a day, less the gap while the data is sent to Earth and the flagged points) |
| File | FITS: a primary header, a `LIGHTCURVE` binary table, and an `APERTURE` image |
| Columns used | `TIME` (days, barycentric, TESS's BJD − 2457000), `PDCSAP_FLUX` and `PDCSAP_FLUX_ERR` (brightness with the spacecraft's trends taken out), `QUALITY` (bit flags) |
| Size | 1.9 MB a file and 38.5 GB the sector, from the archive's own listing |
| Where | The archive's public copy on Amazon S3, `s3://stpubdata/tess/public/tid/s0020/`, which needs no account; the archive itself has [bulk downloads](https://archive.stsci.edu/tess/bulk_downloads.html) |

The times are already barycentric, so the search needs no time scale conversion. Points whose
`QUALITY` has any bit of `0b0101001010111111` set are dropped, as the TESS archive advises
([data products](https://outerspace.stsci.edu/display/TESS/2.0+-+Data+Product+Overview)), and so
are points whose flux is not a number.

The repository holds none of it. [`fetch.py`](../../bench/applications/tess/fetch.py) downloads a
sample of the sector, or all of it, outside the repository. The driver's test runs the search on
light curves it makes itself, so no third-party data is kept.

## The search

One `prange` loop over the files. Each iteration handles one star from start to end and writes
nothing another iteration reads, which is the case `prange` is built for
([parallel loops](../reference/parallel-loops.md)). A file that fails to read is counted and
skipped, since a `prange` body may not raise.

| Step | What it does | Baryon | AstroPy baseline |
| --- | --- | --- | --- |
| 1. Read | The four columns of the `LIGHTCURVE` table; the star's TIC number from the file name | `fits` binary tables (4.2.5.1) | `astropy.io.fits` |
| 2. Clean | Drop flagged points and points that are not numbers | array masks | NumPy masks |
| 3. Flatten | Divide by a running median one day wide, so slow changes in the star do not hide a transit | `ndimage.median_filter` (3.22.4) | `scipy.ndimage.median_filter` |
| 4. Clip | Drop points more than 5 sigma above the median, such as flares, and keep the dips | `sigma_clip` (4.2.9.1) | `astropy.stats.sigma_clip` |
| 5. Lomb-Scargle | On the cleaned flux, not the flattened: a running median one day wide would erase every star that turns more slowly. Frequencies from 1/15 to 24 a day, the highest peak, and its false-alarm probability by Baluev's method | `LombScargle` (4.2.9.2) | `astropy.timeseries.LombScargle` |
| 6. BLS | On the flattened, clipped flux. `autoperiod` from 0.5 to 13 days for durations 1 to 7 hours (0.04 to 0.3 days, 7 values), the highest peak | `BoxLeastSquares` (4.2.9.2) | `astropy.timeseries.BoxLeastSquares` |
| 7. Statistics | `compute_stats` at the BLS peak: depth, odd and even depths, transit times, harmonic test | `compute_stats` (4.2.9.2) | the same |
| 8. Catalog | One row per star: TIC, both peaks and their scores, the transit's length, time, depth, signal-to-noise, odd and even depths and count | `DataFrame`, FITS table write (4.2.5.2) | `astropy.table` |
| 9. Candidates | The stars whose dip is strong, seen at least three times and could be a planet's, and the light curves of the six strongest folded on their periods | `byplot` (3.15) | none |

Steps 1 to 8 are timed. Step 9 runs after the loop and is shown, not timed.

The **finer run** (4.2.14.6) repeats the search with the trial periods closer together
(`--period-step`), in Baryon alone, to see whether the time Baryon saves buys more planets. An
earlier plan also had it try 14 durations in place of 7, the exact Lomb-Scargle method and
bootstrap false-alarm probabilities; those were left out.

## The AstroPy baseline

The AstroPy program is the expert one, as the
[performance target](astrobaryon-performance-target.md) requires: written the way AstroPy's
documentation writes these calls, with no Python loop over points, and one call per star. AstroPy
cannot do better than one call per star, because every star has its own times. It runs on AstroPy
8.0.3 on a 4-core machine, and is timed two ways:

- **One core**, as the performance target measures AstroPy everywhere, so that the figures are
  comparable with its other pipelines.
- **Four processes** with `multiprocessing.Pool`, because that is what an astronomer would do
  with 20,000 independent stars. This is the figure that says whether Baryon wins, and the
  one the demo leads with (card 208).

Both programs live in `bench/applications/tess/`
([decision 0003](../decisions/0003-benchmark-suite.md), amended by 4.6.2).

## How the answers are checked

1. **Star by star against AstroPy.** Every column of the catalog, for every star: the transit
   columns are equal to the bit, as 4.2.9.2's fixtures have them, and so is the period of the
   Lomb-Scargle peak; its height and false-alarm probability agree within 1e-10. The runner fails
   otherwise.
2. **Known planets and NASA's own search.** Six published planets whose stars are in the sector are
   added to the sample and must come out at their published periods. The other stars are every
   k-th of the sector, so nothing else about the sample was chosen. NASA's pipeline searched the
   same light curves with a method of its own and published a report for each star where it found
   something; its periods, depths and lengths are compared with both programs'. The whole-sector
   run checks the list of TESS Objects of Interest too (4.2.14.5).
3. **Planted planets** (4.2.14.6). Transits of known depth, period and length, rounded as the dark
   edge of a star like the Sun makes them, are planted in the light curves of quiet stars, and
   the share found is counted by the strength of the signal, for both programs and for Baryon's
   finer run.
4. **The same answer on any number of cores.** The catalog written by one core and by four is
   the same file, byte for byte.
5. **Where the two programs differ, which is closer.** Only the height of a wave's peak and its
   probability differ, in the last digits. For the stars where the heights differ most, the exact
   height is worked out in 50-digit arithmetic.

## What must be measured

All in `--release` builds, on one 4-core machine, the programs taking turns:

| Figure | Row |
| --- | --- |
| 1,000 stars: AstroPy on 4 processes, Baryon on 4 cores, and both on one core, with the seconds of each step | 4.2.14.7, [measured](../../bench/applications/tess/README.md#results) |
| The whole sector the same way, from a cold and a warm file cache, with peak memory | 4.2.14.5 |
| The share of planted planets found by both programs, and by Baryon's finer run in the time AstroPy takes | 4.2.14.6, [measured](../../bench/applications/tess/README.md#accuracy) |
| GPU seconds per star for BLS, with copies counted | 4.2.14.8 |

## Rows

| Row | What | Depends on |
| --- | --- | --- |
| 4.2.14.3 | The demo itself, the parent of the rows below | 4.2.14.2 |
| 4.2.14.4 | The program, its AstroPy twin, the download script, the runner and the test | 4.2.14.3, 4.2.9.2, 4.2.5.1, 4.2.5.2, 3.22.4, 4.6.2 |
| 4.2.14.5 | The whole sector, after 1.0.0 | 4.2.14.7 |
| 4.2.14.6 | The study of planted planets behind the accuracy claims | 4.2.14.4 |
| 4.2.14.7 | The 1.0.0 slice of 1,000 stars | 4.2.14.4, 4.2.14.9, 4.2.14.11 |
| 4.2.14.8 | BLS on the GPU, a stretch for 1.0.0 | 4.2.14.4, 4.5.2 |
| 4.2.14.9 | Faster BLS with the same answers | 4.2.14.3, 4.2.9.2 |
| 4.2.14.11 | Faster Lomb-Scargle, and BLS faster again, with the same answers | 4.2.14.9 |
| 4.2.14.13 | Measuring the planets found, after 1.0.0 | 4.2.14.6 |

## The headline figure

The chief designer decided on 2026-12-20 (card 208) that the demo leads with the comparison
against AstroPy on four processes, the figure an astronomer in the audience would check, and
reports the one-core figure beside it, as the performance target measures.

# TESS period search demo

The chief designer chose this demo on 2026-12-20 as part of the 1.0.0 release demo: search every
2-minute light curve of one TESS sector for periodic signals and transits, with AstroPy's
`LombScargle` and `BoxLeastSquares` names, on every core of one machine, and show it beside the
same search written in AstroPy.

This document is the plan. It covers the data and its size, the steps of the search, the
AstroPy program it is measured against, how its answers are checked, what has to be measured,
where it stands today, and the roadmap rows that build it. The rows are in
[`ROADMAP.md`](../../ROADMAP.md), which stays the source of truth: this file cites them and never
copies their status.

A **light curve** is a star's brightness measured again and again over time. A
**periodogram** scores how well each trial period fits the light curve: `LombScargle` fits a
sine wave, which finds pulsating and spotted stars, and `BoxLeastSquares` (BLS) fits a box-shaped
dip, which finds a planet passing in front of its star (a **transit**).

## Verdict

- **The demo can be built from 1.0.0's planned rows.** Every step has a row, built or planned.
  The periodograms (4.2.9.2) are built and match AstroPy, and are on their way to `main`.
- **On one core Baryon is not faster yet.** One measured star takes 3.51 s in Baryon's BLS
  against 2.82 s in AstroPy's, whose BLS is compiled C. The two do the same arithmetic in the
  same order, which is why they agree bit for bit, so neither can skip work the other does.
  Row 4.2.14.9 brings Baryon's BLS to C's speed or better without changing an answer.
- **On 4 cores Baryon is about 3 times faster than AstroPy on one core today**, an estimate:
  3.51 s per star split over 4 cores at the 3.8 to 4.2 times scaling Baryon's `prange` measured
  in the [performance target](astrobaryon-performance-target.md). With 4.2.14.9 at C's speed it
  is about 4 times. The 5 times target needs more than 4 cores, or the GPU (4.2.14.8).
- **Against AstroPy run on 4 processes, Baryon has no lead until 4.2.14.9 and 4.2.14.8 land.**
  A sector is 20,000 independent stars, so an astronomer can split the AstroPy program over
  `multiprocessing` in a few lines. The demo reports that figure as well as the one-core figure
  the performance target uses, so that nobody can say it hides it.
- **"Better quality" here means a finer search in the same time, not different answers.**
  Baryon gives AstroPy's answers. What speed buys is a denser grid of trial periods and
  durations, the exact Lomb-Scargle method in place of the fast approximation, and bootstrap
  false-alarm probabilities, for every star, in the time AstroPy needs for the coarse search.
  Row 4.2.14.6 measures what that buys: how many more injected planets are found.

## The data

TESS, NASA's Transiting Exoplanet Survey Satellite, watches one patch of sky, a **sector**, for
about 27 days, then moves on. In each sector of its first two years it recorded about 20,000
chosen stars every 2 minutes; sector 20, for example, ran from 2019-12-24 to 2020-01-20 with
20,000 such stars ([sector 20](https://tess.mit.edu/observations/sector-20/)). The Science
Processing Operations Center (SPOC) publishes one light curve file per star per sector.

| Fact | Value |
| --- | --- |
| Sector | A first-mission sector, 1 to 26, picked in 4.2.14.4 for its count of known planet candidates; sector 20 until then |
| Stars | About 20,000, every one with a 2-minute light curve |
| Points per star | About 19,000 (27 days at 720 a day, less the gap while the data is sent to Earth) |
| File | FITS: a primary header, a `LIGHTCURVE` binary table, and an `APERTURE` image |
| Columns used | `TIME` (days, barycentric, TESS's BJD − 2457000), `PDCSAP_FLUX` and `PDCSAP_FLUX_ERR` (brightness with the spacecraft's trends taken out), `QUALITY` (bit flags) |
| Size | About 2 MB a file and 40 GB a sector, an estimate: the data script of 4.2.14.4 records the real figure |
| Where | MAST's per-sector bulk download scripts ([bulk downloads](https://archive.stsci.edu/tess/bulk_downloads.html)), or the same files on Amazon S3 |

The times are already barycentric, so the search needs no time scale conversion. Points whose
`QUALITY` has any bit of `0b0101001010111111` set are dropped, as the TESS archive advises
([data products](https://outerspace.stsci.edu/display/TESS/2.0+-+Data+Product+Overview)), and so
are points whose flux is not a number.

The repository never holds a sector. The data script downloads one outside it, as the orbit
benchmark does with its references. The tests use a few light curves cut down to the four
columns and a few thousand points, small enough to keep in `tests/fixtures/`, with their source
listed in [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md) once 4.2.14.4 confirms MAST's
terms of use for them.

## The search

One `prange` loop over the files. Each iteration handles one star from start to end and writes
nothing another iteration reads, which is the case `prange` is built for
([parallel loops](../reference/parallel-loops.md)). A file that fails to read is counted and
skipped, since a `prange` body may not raise.

| Step | What it does | Baryon | AstroPy baseline |
| --- | --- | --- | --- |
| 1. Read | The four columns of the `LIGHTCURVE` table; the star's TIC number from the file name | `fits` binary tables (4.2.5.1) | `astropy.io.fits` |
| 2. Clean | Drop flagged points and points that are not numbers | array masks | NumPy masks |
| 3. Flatten | Divide by a running median one day wide, so slow changes in the star do not hide a transit | 1-D `median_filter` (row 3.22.3) | `scipy.ndimage.median_filter` |
| 4. Clip | Drop points more than 5 sigma above the median, such as flares, and keep the dips | `sigma_clip` (4.2.9.1) | `astropy.stats.sigma_clip` |
| 5. Lomb-Scargle | Frequencies from 1/15 to 24 a day, the highest peak, and its false-alarm probability by Baluev's method | `LombScargle` (4.2.9.2) | `astropy.timeseries.LombScargle` |
| 6. BLS | `autoperiod` from 0.5 to 13 days for durations 1 to 7 hours (0.04 to 0.3 days, 7 values), the highest peak | `BoxLeastSquares` (4.2.9.2) | `astropy.timeseries.BoxLeastSquares` |
| 7. Statistics | `compute_stats` at the BLS peak: depth, odd and even depths, transit times, harmonic test | `compute_stats` (4.2.9.2) | the same |
| 8. Catalog | One row per star: TIC, both peaks and their scores, BLS depth and signal-to-noise; candidates are rows above a signal-to-noise cut | `DataFrame`, FITS table write (4.2.5.2) | `astropy.table` |
| 9. Plots | For the strongest candidates, the periodogram and the light curve folded on the period | `byplot` (3.15) | matplotlib |

Steps 1 to 8 are timed. Step 9 runs on a handful of stars after the loop and is shown, not timed.

The **quality run** repeats steps 5 to 7 with a finer search: periods four times as dense
(`frequency_factor=0.25`), 14 durations in place of 7, the exact Lomb-Scargle method
(`method="cython"` in AstroPy's name), and bootstrap false-alarm probabilities with 1,000
resamples. It is timed in both languages too.

## The AstroPy baseline

The AstroPy program is the expert one, as the [performance target](astrobaryon-performance-target.md)
requires: written the way AstroPy's documentation writes these calls, with no Python loop over
points, and one call per star. AstroPy cannot do better than one call per star, because every
star has its own times. It runs on AstroPy 8.0.3 with NumPy 2.5.5 and SciPy 1.18.1 on the
4-core machine of the performance target, and is timed two ways:

- **One core**, as the performance target measures AstroPy everywhere, so that the figures are
  comparable with its other pipelines.
- **Four processes** with `multiprocessing.Pool`, because that is what an astronomer would do
  with 20,000 independent stars. This is the figure that says whether Baryon wins.

Both programs live in `bench/applications/` once decision 0003 allows that folder (4.6.2).

## How the answers are checked

1. **Star by star against AstroPy.** For 500 stars picked at random, every array and number of
   steps 1 to 7 matches the AstroPy program within the bounds 4.2.9.2's fixtures already hold:
   BLS bit for bit, Lomb-Scargle within 1e-14 times the condition number of its fit,
   probabilities within 1e-13. The candidate list for the whole sector is the same list.
2. **Known planets.** Every TESS Object of Interest (TOI) in the sector with at least three
   transits is found at its catalogued period, within one step of the period grid. The TOI list
   for the sector is recorded with the date it was fetched.
3. **Injected planets.** Box transits of known depth, period and duration are added to the light
   curves of quiet stars, and the share found is counted for each depth and period. The coarse
   and the fine search are compared at equal time: AstroPy's coarse search against Baryon's fine
   search on the same machine in the same seconds. This is the quality claim, and 4.2.14.6
   measures it before the demo states it.
4. **The same answer on any number of cores.** The catalog written by one core and by four is
   the same file, byte for byte.

## What must be measured

All in `--release` builds, on the machine named above, each figure the best of three runs:

| Figure | Why |
| --- | --- |
| Seconds per star for each of steps 1 to 8, Baryon and AstroPy, one core | Where the time goes, and which step a row should speed up |
| Whole sector on 4 cores, Baryon; AstroPy on one core and on 4 processes | The headline figures |
| The same for the quality run | The price of the finer search |
| Reading a sector from a cold and a warm file cache | Whether 40 GB of reads, not arithmetic, set the pace |
| Peak memory per core | Whether a sector fits in a laptop |
| Share of injected planets found, coarse against fine at equal time | The quality claim |
| GPU seconds per star for BLS, with copies counted (4.2.14.8) | Whether the GPU pays off |

## Where it stands

Measured on 2026-12-20 on the 4-core cloud machine (Intel Xeon, 2.3 GHz), one core, one
synthetic star shaped like a TESS light curve: 18,863 points over 27.4 days with a 1.2-day gap,
3,280 Lomb-Scargle frequencies, 36,092 BLS periods by 7 durations. Baryon is `main` at
`afedc16` with 4.2.9.2's library files added, built with `--release`; AstroPy is 8.0.3 on
NumPy 2.5.5. Both found the same best period, 3.69927 days.

| Step | AstroPy, ms | Baryon, ms |
| --- | --- | --- |
| Lomb-Scargle, fast method | 72 to 102 | 81 to 86 |
| Lomb-Scargle, exact method | 1,607 | 1,540 |
| BLS `power` | 2,813 to 2,821 | 3,484 to 3,513 |
| Lomb-Scargle bootstrap probability, 100 resamples | 9,239 | not measured |

BLS is 96% of the coarse search's time in both. A sector of 20,000 such stars is therefore about
15.7 hours of AstroPy on one core (20,000 × 2.82 s), about 4 hours on 4 processes, and about 4.6
hours of Baryon on 4 cores today (20,000 × 3.51 s / 3.8). Those three are estimates from the
one-star figures; 4.2.14.5 replaces them with measured ones. A release demo shows a recorded
run of the whole sector and runs a slice of it live.

The scripts are in the project files under `tess-demo/`: `bench.py` and `same.py` (AstroPy) and
`main.byn` (Baryon).

## At 0.5.0

0.5.0 can show a slice of the demo (4.2.14.7): 1,000 stars of the chosen sector, steps 1, 2 and
4 to 8, on 4 cores, beside the AstroPy program, with the star-by-star check of point 1. It needs
4.2.9.2 on `main` and nothing else that is not already there, so it waits only for that merge.
It leaves out the flattening, whose median filter is not built yet, so it searches the
light curves as SPOC delivers them, and it states the one-core loss on BLS plainly.

## Rows

| Row | What | Depends on |
| --- | --- | --- |
| 4.2.14.3 | The demo itself, the parent of the rows below | 4.2.14.2 |
| 4.2.14.4 | The demo program, its AstroPy twin, the data script and the test fixtures | 4.2.14.3, 4.2.9 (its slice 4.2.9.2), 4.2.5.1, 4.2.5.2, 3.22.3, 4.6.2 |
| 4.2.14.5 | The recorded AstroPy reference and the one-core and 4-core benchmark | 4.2.14.4 |
| 4.2.14.6 | The injection and recovery study behind the quality claim | 4.2.14.5 |
| 4.2.14.7 | The 0.5.0 slice of 1,000 stars | 4.2.14.3, 4.2.9 (its slice 4.2.9.2) |
| 4.2.14.8 | BLS on the GPU, a stretch for 1.0.0 | 4.2.14.4, 4.5.2 |
| 4.2.14.9 | BLS at C's speed or better on one core, with the same answers | 4.2.14.3, 4.2.9 (its slice 4.2.9.2) |
| 3.22.3 | A 1-D `median_filter` as `scipy.ndimage` has it, with SciPy's results and modes | 3.22.1 |

## Open question

Which AstroPy figure the demo leads with is the chief designer's choice. The performance target
measures AstroPy on one core, and by that rule Baryon leads about 3 times today. An astronomer
with a sector would run AstroPy on every core, and by that measure Baryon leads only once
4.2.14.9 and 4.2.14.8 land. This plan reports both and recommends leading with the four-process
figure, since it is the one an astronomer in the audience would check.

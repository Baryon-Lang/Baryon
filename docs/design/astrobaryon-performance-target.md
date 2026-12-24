# AstroBaryon performance target

The chief designer set the target on 2026-12-09: AstroBaryon at least 5 times faster than AstroPy
"on the whole, the way an astronomer would use it to process large amounts of telescope data",
on several cores, as the primary goal; 3 times faster on one core as a secondary baseline; and
more accurate than AstroPy, and asked to be told if that is not feasible.

This document is the answer: three end-to-end pipelines that stand for that use, what AstroPy
and Baryon measure for each, stage by stage, a verdict on each target, the work that closes the
gap ordered by what each adds on 4 cores, and what "more accurate" can mean. Rows are in
[`ROADMAP.md`](../../ROADMAP.md), which stays the source of truth; this file cites them and
never copies their status.

## Verdict

Measured on 2026-12-14 (row 4.2.14.2), and pipeline B again on 2026-12-22 once writing numbers
as text was faster (row 1.13.23) and pipeline C on 2026-12-23 (rows 4.2.17.1 and 4.2.17.2), every figure from a release build on one 4-core machine,
against the expert AstroPy code, AstroPy's import left out:

| Pipeline | AstroPy | Baryon, 1 core | Baryon, 4 cores |
| --- | --- | --- | --- |
| A, survey catalog | 2.78 s | 1.05 s, **2.6 times** | 0.63 s, **4.4 times** |
| B, cross-match and cosmology | 14.62 s | 6.19 s, **2.4 times** | 2.91 s, **5.0 times** |
| C, time series | 0.78 s | 0.65 s, **1.2 times** | 0.35 s, **2.2 times** |

- **5 times on 4 cores: met by B, by no margin, and not yet by A and C.** B's 5.0 rests on
  AstroPy's own total, which moved between 13.8 and 15.1 s from run to run. The estimates of
  2026-12-09 said 6.2, 8.7 and 6.7 times. The stages that scale reached them (ICRS to Galactic
  16 times, the distances 12 times); the stages that do not, which the estimates took to be
  small, hold the totals down: the k-d tree build (0.55 s, one core), reading the files and
  building `SkyCoord` (slower than AstroPy by 0.01 to 0.06 s each), and in C the per-exposure
  frame values.
- **3 times on one core: not met**, as forecast: A 2.6, B 2.4, and C 1.2 times, where C's
  million rows each pay for `AltAz` arithmetic that AstroPy's C code does as fast.
- **Against the obvious per-row AstroPy code**, which pipeline C's Baryon program is, Baryon is
  200 times faster on one core and 380 times on 4 (AstroPy 131 s).
- **Every number agrees with AstroPy**: pipeline A bit for bit, pipeline B except the
  cosmology integral's last bits (1,529 of 997,794 distances and 9,554 distance moduli, at most
  6.5 × 10⁻¹⁶ apart relative to the value), and
  pipeline C bit for bit when AstroPy's `Time` carries no site (below).

The work that closes the gap, in the order it adds on 4 cores, is under
[The work](#the-work-that-is-left-in-order-of-what-it-adds-on-4-cores).

## The pipelines

Each is a common way astronomers use AstroPy on large data, written the way the AstroPy
documentation and the Learn Astropy tutorials write it:

| Pipeline | What it does | Basis |
| --- | --- | --- |
| **A, survey catalog** | Read a FITS table of 1,000,000 sources (8 columns), convert ICRS to Galactic, move positions to J2000 with proper motions and parallaxes, convert flux to AB magnitude and parallax to distance, write a FITS table | Gaia-style catalog reduction; AstroPy's "Working with Gaia data" and space motion tutorials, `SkyCoord.apply_space_motion`, `u.ABmag`, `u.parallax()` |
| **B, cross-match and cosmology** | Read two FITS catalogs (1,000,000 and 2,000,000 rows), `match_to_catalog_sky`, keep matches within 1 arcsecond, join, compute `Planck18` luminosity distance and distance modulus for the matched galaxies, write FITS | AstroPy's "Matching catalogs" page and cosmology tutorial; the standard first step of any multi-survey analysis |
| **C, time series** | 2,000 exposures of 500 sources (1,000,000 rows) at one site: UTC to TDB, barycentric light travel time to each source (BJD_TDB), `AltAz` and airmass | Transit and variable-star photometry; AstroPy's light travel time and `AltAz` examples; BJD_TDB as Eastman et al. (2010) define it |
| **C-events, event list** | 1,000,000 events, each with its own time, at one site: UTC to TDB and the barycentric light travel time | X-ray and gamma-ray event lists, pulsar timing |

**Machine**: one Linux x86-64 cloud container, 4 cores (Intel Xeon, 2.3 GHz), 15 GB memory,
shared, so a figure moves 10 to 20% between runs. Python 3.13.18, AstroPy 8.0.3, NumPy 2.5.5,
pyerfa 2.0.1.5, SciPy 1.18.1; Baryon built with `--release`. AstroPy runs on one core, as it
does, pinned with `taskset -c 0`; Baryon runs pinned to core 0, then to cores 0 to 3. A stage's
fastest of three runs counts.

**Two AstroPy baselines**. For pipeline C an astronomer can write the obvious code, one time per
row, or the expert code, one time per exposure broadcast against the sources. The expert code is
214 times faster (0.80 s against 171 s). This document measures against the **expert** code, so
that no gain comes from a poor AstroPy program; question 2 asks the chief designer to confirm that.

The benchmark is [`bench/astrobaryon/pipelines/`](../../bench/astrobaryon/pipelines/README.md):
`pipelines.py` writes the inputs and runs AstroPy stage by stage, each pipeline's `main.byn`
runs Baryon, and `run.py` runs both and prints the tables below. The earlier probes of
2026-12-09 (`extras.py`, `interp.py`, ERFA in C) stay in the project files under
`astrobaryon-performance/`.

## Measurements

Seconds for 1,000,000 rows, measured with `run.py --runs 3`, and pipeline B with
`--runs 5`. Pipeline B matches the 1,000,000 sources against 2,000,000 and keeps 997,794 pairs
within 1 arcsecond.

### A, survey catalog

| Stage | AstroPy | Baryon, 1 core | Baryon, 4 cores |
| --- | --- | --- | --- |
| FITS read | 0.049 | 0.061 | 0.062 |
| Build `SkyCoord` with motions | 0.070 | 0.110 | 0.104 |
| ICRS to Galactic | 1.265 | 0.215 | 0.080 |
| Proper motion to J2000 | 0.682 | 0.435 | 0.170 |
| Units: flux to AB magnitude, parallax to distance | 0.021 | 0.008 | 0.008 |
| FITS write | 0.690 | 0.223 | 0.204 |
| **Total** | **2.777** | **1.052**, 2.6 times | **0.627**, 4.4 times |

AstroPy's ICRS to Galactic includes 1.0 s of building its transform graph on the first call;
its import takes another 0.55 s. A Baryon program starts in about a millisecond. Counting the
import, A is 3.1 times on one core and 5.3 times on 4.

### B, cross-match and cosmology

| Stage | AstroPy | Baryon, 1 core | Baryon, 4 cores |
| --- | --- | --- | --- |
| FITS read, both | 0.085 | 0.147 | 0.142 |
| Build `SkyCoord`, both | 0.102 | 0.149 | 0.141 |
| `match_to_catalog_sky` | 2.996 | 2.328 | 1.280 |
| Cut at 1 arcsecond and join | 0.122 | 0.041 | 0.051 |
| `Planck18` luminosity distance | 4.839 | 1.502 | 0.391 |
| Distance modulus | 4.885 | 1.514 | 0.396 |
| FITS write | 0.761 | 0.194 | 0.184 |
| CSV write, first 100,000 rows | 0.828 | 0.312 | 0.321 |
| **Total** | **14.619** | **6.187**, 2.4 times | **2.908**, 5.0 times |

The match is the k-d tree build, 0.55 s on one core in either run, then a query that splits
across the cores. `Planck18.distances`, one integral for both values, would take the two
distance stages to 0.74 s on 4 cores (row 4.2.8.2); the benchmark calls AstroPy's two
functions, as an AstroPy user's code does.

### C, time series

2,000 exposures of 500 sources at one site, one row per source and exposure. Baryon's program
is the obvious code, one time per row; AstroPy's is the expert code, one time per exposure
broadcast against the sources.

| Stage | AstroPy expert | Baryon, 1 core | Baryon, 4 cores |
| --- | --- | --- | --- |
| Build `Time` | 0.000 | 0.034 | 0.013 |
| UTC to TDB | 0.013 | 0.026 | 0.017 |
| Build `SkyCoord` | 0.000 | 0.029 | 0.029 |
| Barycentric light travel time | 0.379 | 0.211 | 0.094 |
| BJD_TDB, TDB plus the light travel time | 0.030 | 0.039 | 0.014 |
| `AltAz` | 0.337 | 0.304 | 0.175 |
| Airmass | 0.016 | 0.011 | 0.005 |
| **Total** | **0.776** | **0.653**, 1.2 times | **0.347**, 2.2 times |

Rows 4.2.17.1 and 4.2.17.2 took the total on one core from 1.094 s to this, measured the same day on the same
machine, with every output the same to the last bit:

| Cause | Fix | One core, before | After |
| --- | --- | --- | --- |
| `Time` compared the names of the format and the scale as texts for every number | The names are looked up once for the array | `Time` 0.109 s | 0.036 s |
| The light travel time worked out the Earth's place twice for each exposure | Only the time scales are worked out beside the site's own place | light travel time 0.288 s | 0.215 s, with the last line |
| `AltAz` looked up UT1 − UTC and the pole on the Earth for every row, and worked out the hour angle, declination and right ascension, which it does not return | Once for a run of equal times, and only azimuth and zenith distance | `AltAz` 0.589 s | 0.463 s, with the last line |
| `epv00` and `nut00a` took the sine and the cosine of one term at a time | 64 terms at a time, sines and cosines in loops of their own, which run eight at a time, added in ERFA's order | in both stages above | in both stages above |
| `AltAz` took every step for one position before the next position (row 4.2.17.2) | Up to 64 directions that share a frame take each step together, eight at a time but for the arctangents | `AltAz` 0.463 s | 0.304 s |

AstroPy's per-row code takes 131 s (UTC to TDB 6.0, light travel time 75.6, `AltAz` 49.1).

AstroPy's broadcast holds 2,000 values per stage where Baryon holds a million, so building the
arrays costs Baryon what it saves AstroPy. About 0.11 s of Baryon's `AltAz` goes to the
2,000 frames and the rest to the million rows, 0.2 µs each, part of it the four
arctangents of a row, which still run one at a time. Positions with a distance, and rows whose
neighbours are at other times, take every step alone, as before.

**Site and TDB**. AstroPy's `Time` can carry a site, and then its TDB includes the site's
term, up to about 2 µs. AstroBaryon's `Time` holds no site yet, so its TDB is the geocentre's:
with the site set on AstroPy's side, 3% of the BJD values and 0.05% of the `AltAz` values differ
in the last bit. With no site on either side, both agree bit for bit.

**C-events**, a million rows each with its own time, is not in the benchmark: it is pipeline C
with one source per exposure. Its estimate of 2026-12-09, 1.2 times on one core and 4.7 on 4,
was made before ERFA's tables became constant data. Reading a JPL file (row 4.2.4.7, built)
takes the Earth's position from 23 µs to 1.2 µs a time.

### What the measurements say about the optimizations

| Optimization | Measured effect |
| --- | --- |
| Arrays under `prange` | 2.3 to 3.9 times on 4 cores per stage that splits: Galactic 2.7, proper motion 2.6, distances 3.9, light travel time 2.8, `AltAz` 2.3 |
| ERFA's tables as constant data (row 3.31.4, built) | `epv00` 188 to 23 µs, `nut00a` 174 to 44 µs; the frames 6 times faster |
| The nutation series in 8 and 32-bit whole numbers (row 4.2.4.13) | `nut00a` 44 to 26 µs, pyerfa's 25; its tables 150 to 40 KB |
| Each long series over every time before the next (row 4.2.4.13) | `AltAz` at a time per row 76 to 64 µs a row on one core, AstroPy's 56: the processor learns the branches of one series' sines and forgets them when three take turns |
| The pole worked out once for a `CIRS` or `ITRS` frame (row 4.2.4.13) | With the line above, 103 to 66 µs a row on one core |
| A fused pass for fixed frames | ICRS to Galactic 0.215 s against AstroPy's 0.25 s warm, 16 times on 4 cores against its first call |
| Per-time values once per distinct time (row 4.2.17) | C written per row: 131 s in AstroPy, 0.65 s in Baryon |
| ERFA's series 64 terms at a time, and no value of a time worked out twice (row 4.2.17.1) | C 1.09 to 0.82 s on one core, 0.48 to 0.41 on 4 |
| Directions into `AltAz` in blocks of 64 (row 4.2.17.2) | C 0.82 to 0.65 s on one core, 0.41 to 0.35 on 4; a million directions at one time 0.28 to 0.12 s on one core, 0.077 to 0.049 on 4 |
| Writing FITS (row 4.2.5.2) | 3.1 times AstroPy's speed on one core; the write does not split |
| Shortest digits of a float in one pass, CSV cells written straight to the file (row 1.13.23) | B's CSV 1.40 to 0.31 s on one core, 2.7 times AstroPy's speed; a million rows of six numbers 5.4 to 1.3 s. The write does not split |

Found and fixed while building the benchmark, in the same pull request: the IERS table read
joined strings in a loop (0.13 s to 0.010 s); `match_to_catalog_sky` now queries the tree in
grid order with a nearest-neighbour search written for one point in three dimensions (one-core
query 3.05 s to 1.16 s, same results); converting a `Time` array between scales converts each
run of equal times once; and moving positions to a new epoch converts the start times to TDB
once when they are all equal (7.2 s to 0.44 s).

## Why the estimates missed

The estimates of 2026-12-09 took each stage that splits across cores as 3.8 to 4.2 times
faster on 4 cores, and the stages that do not split as small. Both were off:

- Whole stages split 2.3 to 3.9 times, not 3.8 to 4.2: a stage also allocates its result,
  converts units and checks for failures, on one core.
- The stages that do not split are not small once the rest has split. On 4 cores they are
  60% of A (reading, building `SkyCoord`, writing), just under half of B, and in C
  the building of a million-element `Time` and `SkyCoord` that AstroPy's broadcast avoids.

## The work that is left, in order of what it adds on 4 cores

| Work | Row | Moves |
| --- | --- | --- |
| Building the k-d tree on several cores | none yet | B's match: 0.55 s of the tree build, one core today; B then passes 5 times with room to spare |
| Writing FITS and building `SkyCoord` on several cores | none yet | A: 0.37 s that do not split; 0.07 s less takes A past 5 times |
| Broadcast forms for pipeline C (one `Time` per exposure against the sources) and frame values shared by the light travel time and `AltAz` | none yet | C: removes the million-element builds and half the 2,000 frames; 4 cores still about 3 times the expert code, the frames' ERFA series at C speed being the floor |

Pipeline C against the expert code is the one that 5 times on 4 cores may not reach while the
answers match AstroPy's: AstroPy's expert code is ERFA's C on 2,000 values per stage, and the
million rows cost Baryon 0.23 µs each for `AltAz` and about as much for the light travel time.
A JPL file (row 4.2.4.7) takes the Earth's position out of the frames' cost, at the price of
answers that differ from AstroPy's default.

Left out: skipping zero-fill (under 1%); vectorizing ERFA's series across rows with SIMD, which
needs a sine and cosine that give the same bits in every lane as the scalar ones (row 1.13.24);
the exact neutrino integral in place of AstroPy's fitting formula (a change of about 10⁻⁵ in a
distance, below what any survey measures).

## More accurate than AstroPy

AstroBaryon is validated to match AstroPy and pyerfa bit for bit on Linux. So "more accurate"
can only come from three places.

**Already, without changing the rule**:

- Units are checked when the program compiles
  ([decision 0078](../decisions/0078-units-syntax.md)), so a wrong unit is an error before any
  data is read, not a wrong number after.
- Parallel sums give the same bits whatever the number of threads (the `prange` reduction's
  reproducible combine), so a 4-core and a 64-core run agree.
- A date past the Earth orientation table is an error unless the user accepts reduced accuracy
  (the chief designer, card 120), and tables refresh only when asked (card 146), so a run can be
  repeated exactly.

**By choosing a better reference, with the rule kept against that reference**:

- **JPL ephemerides** (question 3). ERFA's built-in `epv00`, AstroPy's default, places the Earth
  to within 4.6 km (ERFA's own notes, 1900 to 2100), which is 15 µs in a barycentric time. A JPL
  DE file is accurate to metres and is evaluated as a few Chebyshev polynomials, in place of
  `epv00`'s 40 µs series. AstroPy reads the same files through `jplephem`, so AstroBaryon can be
  validated bit for bit against AstroPy set to the same file.
  Measured once the reader was built (row 4.2.4.7, release build, the 4-core container): the
  Earth's values for ERFA from DE421 cost 1.2 µs a time on one core and 0.3 to 0.5 µs on 4,
  where pyerfa's `epv00` costs 31 µs and AstroPy set to the same file 2.0 µs, and every value
  has `jplephem`'s and AstroPy's bits.

**By changing the rule**:

- **Correctly rounded mathematics** (question 4). glibc's `sin`, `cos` and `atan2` are accurate
  to about one unit in the last place, and Apple's give different bits: the ERFA port already
  differs by up to 2 units on macOS. A correctly rounded library gives the exactly nearest number
  on every platform. The rule would become "bit for bit against a correctly rounded reference,
  within one unit of AstroPy". It is also the only route to SIMD across rows for ERFA's series.

## Questions for the chief designer

The chief designer answered all five on 2026-12-09, each with the recommended option (cards 153
to 157): the target is measured on 4 cores against expert AstroPy code; JPL ephemeris files are
read opt-in from a named file (row 4.2.4.7); correctly rounded mathematics is studied first (row
1.13.24), with the validation rule unchanged until then; and the combined distances function
joins row 4.2.8.2. The questions stay below as they were asked.

1. **Which machine is the 5 times measured on?**
   - **A 4-core machine, like the CI runner** (recommended). Why I recommend: it is the machine
     every result here was measured on, and a laptop has at least that many cores; C-events lands
     at 4.7 times there, which this document reports as it is.
   - An 8-core machine. Why I don't recommend: every pipeline passes, but no machine of the
     project's has 8 cores to check it on.
2. **Which AstroPy code is the target measured against?**
   - **The faster code an experienced AstroPy user writes** (recommended). Why I recommend: a
     gain measured against slow AstroPy code is a claim an AstroPy user can refute in a line.
   - The obvious code, one time per row. Why I don't recommend: it makes pipeline C 340 times
     faster, but only because AstroPy was used badly.
3. **Should AstroBaryon read JPL ephemeris files for the Earth and Sun?**
   - **Yes, opt-in, from a file the user names; ERFA's series stays the default** (recommended).
     Why I recommend: metres instead of kilometres and about 100 times faster per row on event
     lists, validated against AstroPy set to the same file, and the default still matches
     AstroPy's.
   - Yes, as the default. Why I don't recommend: the default answers would differ from AstroPy's
     defaults by up to 15 µs in a barycentric time, and the file (32 MB or more) must reach every
     user, who may never download it implicitly (card 146).
   - No. Why I don't recommend: C-events stays at 1.2 times on one core and below 5 times on 4.
4. **Should Baryon use correctly rounded mathematics functions?**
   - **Study it first: measure how often glibc differs and what it costs** (recommended). Why I
     recommend: it changes the validation rule for every library, so it should be decided with
     numbers.
   - Adopt it now. Why I don't recommend: the bit-for-bit match with AstroPy would turn into a
     one-unit tolerance before anyone has measured how often that matters.
   - Keep glibc and the current rule. Why I don't recommend: macOS keeps giving different bits,
     and SIMD across rows stays closed.
5. **May AstroBaryon add a function that returns several cosmological distances from one
   integral?**
   - **Yes, beside AstroPy's functions, with the same bits as calling each** (recommended). Why I
     recommend: it is the only change that takes pipeline B past 3 times on one core, and it adds
     a name without changing one.
   - No, AstroPy's functions only. Why I don't recommend: the distance modulus repeats the
     distance's integral, 1.8 s per million rows.

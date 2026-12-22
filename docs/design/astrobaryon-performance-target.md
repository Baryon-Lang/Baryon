# AstroBaryon performance target

The chief designer set the target on 2026-12-09: AstroBaryon at least 5 times faster than AstroPy
"on the whole, the way an astronomer would use it to process large amounts of telescope data",
on several cores, as the primary goal; 3 times faster on one core as a secondary baseline; and
more accurate than AstroPy, and asked to be told if that is not feasible.

This document is the answer: three end-to-end pipelines that stand for that use, where AstroPy
spends its time in each, what Baryon measures today, a verdict on each target with the
arithmetic, the work that closes the gap as roadmap rows ordered by what each adds to the
several-core figure, and what "more accurate" can mean. Rows are in
[`ROADMAP.md`](../../ROADMAP.md), which stays the source of truth; this file cites them and
never copies their status.

## Verdict

- **5 times on several cores: feasible**, on 4 cores, for the catalog, cross-match and time
  series pipelines (6.2, 8.7 and 6.7 times, mostly estimates from measured parts). One common
  case falls just short on 4 cores: a list of photons or events with a different time on every
  row, put on the barycentric time scale, reaches about 4.7 times on 4 cores and 5 times from 5
  cores up. On 8 cores every pipeline passes.
- **3 times on one core: not reachable for every pipeline** while AstroBaryon matches AstroPy
  bit for bit. Where AstroPy's time goes into ERFA's C code, one Baryon core does the same
  arithmetic at the same speed. The figures are 2.5 times for the catalog pipeline (3.5 times
  counting AstroPy's import), 2.7 times for cross-match (3.6 times with one optional function),
  1.6 times for the time series and 1.2 times for an event list. Only the catalog and cross-match
  pipelines come near 3 times. The rest reach it only through choices that change the answers
  (an ephemeris file in place of ERFA's built-in series, interpolation across rows); those are
  questions 3 and 4 below.
- **Nothing is faster yet where ERFA's large series run.** Until the compiler keeps large
  constant tables as constant data (rows 2.8 and 2.9, built and held for the 0.4.0 tag) and ERFA's
  tables go back to literals, Baryon is 5 to 6 times *slower* than C on `epv00`, `pnm06a` and
  `apco13`. That row comes first.

The rest of this document shows where these numbers come from.

## The pipelines

Each is a common way astronomers use AstroPy on large data, written the way the AstroPy
documentation and the Learn Astropy tutorials write it:

| Pipeline | What it does | Basis |
| --- | --- | --- |
| **A, survey catalog** | Read a FITS table of 1,000,000 sources (8 columns), convert ICRS to Galactic, move positions to J2000 with proper motions and parallaxes, convert flux to AB magnitude and parallax to distance, write a FITS table | Gaia-style catalog reduction; AstroPy's "Working with Gaia data" and space motion tutorials, `SkyCoord.apply_space_motion`, `u.ABmag`, `u.parallax()` |
| **B, cross-match and cosmology** | Read two FITS catalogs (1,000,000 and 2,000,000 rows), `match_to_catalog_sky`, keep matches within 1 arcsecond, join, compute `Planck18` luminosity distance and distance modulus for the matched galaxies, write FITS | AstroPy's "Matching catalogs" page and cosmology tutorial; the standard first step of any multi-survey analysis |
| **C, time series** | 2,000 exposures of 500 sources (1,000,000 rows) at one site: UTC to TDB, barycentric light travel time to each source (BJD_TDB), `AltAz` and airmass | Transit and variable-star photometry; AstroPy's light travel time and `AltAz` examples; BJD_TDB as Eastman et al. (2010) define it |
| **C-events, event list** | 1,000,000 events, each with its own time, at one site: UTC to TDB and the barycentric light travel time | X-ray and gamma-ray event lists, pulsar timing |

**Machine**: one Linux x86-64 cloud container, 4 cores (Intel Xeon, 2.1 GHz), 15 GB memory,
shared, so a figure moves 10 to 20% between runs. Python 3.13.18, AstroPy 8.0.3, NumPy 2.5.5,
pyerfa 2.0.1.5, SciPy 1.18.1; Baryon `main` plus the held AstroBaryon pull requests, built with
`--release`; ERFA 2.0.1 C built with `clang -O2`. AstroPy runs on one core, as it does.

**Two AstroPy baselines**. For pipeline C an astronomer can write the obvious code, one time per
row, or the expert code, one time per exposure broadcast against the sources. The expert code is
214 times faster (0.80 s against 171 s). This document measures against the **expert** code, so
that no gain comes from a poor AstroPy program; question 2 asks the chief designer to confirm that.

The scripts are in the project files under `astrobaryon-performance/`: `pipelines.py` (AstroPy,
stage by stage), `extras.py` (warm repeats, the C share of each stage, the expert idiom),
`interp.py`, `erfa_c.c` and `apco.c` (ERFA in C), and the Baryon programs under `baryon/`.

## Measurements

Seconds for 1,000,000 rows. AstroPy figures are measured; a Baryon figure is **measured** when it
says so, otherwise an **estimate** with its basis. "C" means ERFA 2.0.1 compiled with clang, the
speed a Baryon port reaches once its tables are constant data, the basis being that `era00`,
which has no table, already runs level with pyerfa (0.92) in the AstroBaryon benchmark of row
4.2.14.1 (held with the prototype's pull requests), and both are compiled by LLVM.

### A, survey catalog

| Stage | AstroPy | Of which C | Baryon, 1 core | Baryon, 4 cores |
| --- | --- | --- | --- | --- |
| FITS read | 0.050 | — | 0.050, estimate: the benchmark's one-copy read at the same speed | 0.020, estimate |
| Build `SkyCoord` | 0.074 | — | 0.005, estimate: no objects, the arrays are used as they are | 0.002 |
| ICRS to Galactic | 0.247 (1.55 on the first call) | 0.103 | **0.055 measured**, one fused pass | **0.021 measured** |
| Proper motion to J2000 | 0.480 | 0.373 (`pmsafe`) | 0.373, estimate: C | 0.095, estimate: measured scaling |
| Units | 0.022 | — | 0.003, estimate | 0.001 |
| FITS write | 0.732 | — | 0.150, estimate: NumPy's swap-and-write floor measured 0.108 | 0.120 |
| **Total** | **1.605** | | **0.636, 2.5 times** | **0.259, 6.2 times** |

AstroPy's import takes 0.62 to 0.71 s warm and 2.1 s cold, and the first frame transform pays
1.3 s to build its graph; a Baryon program starts in 0.0014 s. Counting the warm import, the
one-core figure is 3.5 times; for a script run once per file, cold, it is 7.9 times.

### B, cross-match and cosmology

| Stage | AstroPy | Baryon, 1 core | Baryon, 4 cores |
| --- | --- | --- | --- |
| FITS read, both | 0.085 | 0.085, estimate | 0.040, estimate |
| Build `SkyCoord`, both | 0.094 | 0.010, estimate | 0.003 |
| `match_to_catalog_sky` | 3.281 | 2.750, estimate: SciPy's tree build 1.08 plus a query bounded at 1 arcsecond, 1.67, both measured | 0.930, estimate: SciPy's query with 4 workers measured 3.9 times faster; build 2 times |
| Cut and join | 0.133 | 0.050, estimate | 0.020 |
| `Planck18` luminosity distance | 5.843 | **1.774 measured** (cosmology core, PR #1001), same checksum to 10 digits | **0.452 measured** |
| Distance modulus | 7.096 | 1.774, estimate: the same integral again | 0.452 |
| FITS write | 1.033 | 0.150, estimate | 0.120 |
| **Total** | **17.565** | **6.593, 2.7 times** | **2.017, 8.7 times** |

AstroPy computes the distance integral again for the distance modulus. A Baryon function that
returns both from one integral, with the same bits as calling each, makes the totals 4.83 s on one
core (3.6 times) and 1.57 s on 4 (11 times); question 5.

Measured for row 4.2.8.2 on the same 4-core machine, a million `Planck18` redshifts from 0.01 to
3, release build: AstroPy's two calls take 12.99 s together. Baryon's two array functions take
5.34 s on one core and 1.39 s on 4; its `distances_array`, one integral per redshift for both
values, takes 2.69 s on one core (4.8 times) and 0.74 s on 4 (17.6 times). Every value has the
bits of the scalar functions, and the checksums agree with AstroPy's to 10 digits.

### C, time series, and C-events

AstroPy (measured): the per-row code takes 171 s (TDB 9.1, light travel time 100.4, `AltAz`
61.4); the expert code takes **0.80 s** in all. In AstroPy's per-row light travel time, 83% is
ERFA's C (`epv00` and `c2i06a`); in its per-row `AltAz`, 98% is (`pnm06a` and `epv00`).

Baryon (measured): `apco13` once per exposure, then `atciqz` and `atioq` per row, gives the
`AltAz` stage in 1.156 s on one core and **0.274 s on 4 cores (4.2 times)**; the rows alone cost
0.23 µs each. The per-exposure part is slow today because `apco13` takes 461 µs against C's 81
µs. At C speed:

| | AstroPy expert | Baryon, 1 core | Baryon, 4 cores |
| --- | --- | --- | --- |
| C, time series | 0.80 | 0.50, estimate: 2,000 × (81 + 7 + 43) µs plus 1,000,000 × 0.24 µs; 1.6 times | 0.12, estimate: measured 4.2 times scaling; 6.7 times |
| C-events, unique times | 109.5 | 90, estimate: `dtdb` 7.2 + `epv00` 40 + `c2i06a` 43 µs per row in C; 1.2 times | 23, estimate: 4.7 times |

With unique times there is nothing to share between rows. AstroPy offers an interpolator for the
`AltAz` part (`ErfaAstromInterpolator`): it measured 13.25 s down to 0.25 s for 200,000 rows,
with a largest difference of 0.03 microarcseconds. It has none for the light travel time.

### What the measurements say about the proposed optimizations

| Proposal | Measured effect | Kept? |
| --- | --- | --- |
| Run arrays of times and coordinates under `prange` | 3.8 to 4.2 times on 4 cores, for every ERFA series and the cosmology integral | Yes: it is the several-core target |
| Fuse transform chains into one pass per element | ICRS to Galactic 0.055 s against 0.103 s for the same ERFA calls as separate NumPy passes, and 0.247 s for AstroPy | Yes, but the stage is small in every pipeline |
| Compute shared per-epoch values once | The per-row code goes from 171 s to 0.5 s; the expert AstroPy code already does it | Yes, so that the obvious code is fast; no gain against the expert baseline |
| Skip zero-filling arrays that are overwritten | `Array.zeros` costs 0.36 ms a megabyte: 3 ms per million-row column, under 1% of any pipeline | **No**: too small |
| One-copy FITS reads (`Array.frombuffer` stride and byte order) | Reads are 3% of pipeline A and 0.5% of B | Already approved; adds nothing to the target |
| ERFA's tables as constant data | `epv00`, `pnm06a`, `apco13` 5 to 6 times slower than C today | Yes, first |

ERFA's per-call arithmetic matches C rather than beating it, as the coordinator told the chief
designer; the measurements above agree. One new finding: Baryon's `to_csv` takes 6.30 s for a
million rows of six numbers, where AstroPy's CSV writer takes 3.68 s and its ECSV writer 6.60 s.
Turning numbers into text is a gap a pipeline that writes text would lose on.

## The arithmetic

The several-core figure is the one-core figure times the parallel speed-up: 3.8 to 4.2 measured
on 4 cores, and about 7.5 on 8 cores (an estimate). Stages that do not split (reading and
writing files, building the k-d tree) cap it.

| Pipeline | 1 core | 4 cores | 8 cores, estimate |
| --- | --- | --- | --- |
| A, catalog | 2.5 | 6.2 | 8 |
| B, cross-match | 2.7 (3.6 with question 5) | 8.7 (11) | 15 |
| C, time series against the expert code | 1.6 | 6.7 | 12 |
| C-events | 1.2 | 4.7 | 9 |

- **One core**: where AstroPy already runs C, a Baryon core can only remove the Python and
  object overhead around it: 17% of the light travel time, 2% of `AltAz`. So 3 times on one core
  is out of reach for C and C-events without changing the answers. A and B are capped by
  `pmsafe` (58% of A's one-core time) and by the k-d tree (42% of B's).
- **Several cores**: 5 times needs `one-core figure × cores' speed-up ≥ 5`. With 4 cores giving
  about 3.9, a pipeline needs 1.3 times on one core; every pipeline but C-events has it.
  C-events needs 5 cores, or question 3's ephemeris.
- **What would make it infeasible**: leaving ERFA's tables as text (then C and C-events are
  slower than AstroPy on any core count up to 4); measuring on 2 cores; or a pipeline that is
  mostly reading and writing files, which runs at the speed of the disk in both.

## The work, in order of what it adds on several cores

Weeks are estimates. Each row is tied to the stage it moves.

| Row | Work | Weeks | Moves |
| --- | --- | --- | --- |
| 2.10 | ERFA's coefficient tables back to constant literals once 2.8 and 2.9 merge | 1 | Every ERFA-series stage: 5 to 6 times, from slower than AstroPy to level |
| 4.2.16 | Array forms of the ERFA-backed operations (`Time` scales, `SkyCoord` transforms, `light_travel_time`, `apply_space_motion`, `EarthLocation`) under `prange` | 3 | C, C-events, A's proper motion and Galactic: 3.8 to 4.2 times |
| 4.2.8.2 | Cosmology distances on arrays under `prange`, and several distances from one integral (question 5) | 1.5 | B's distances, 74% of B in AstroPy: 13 times measured |
| 4.2.4.5 | `match_to_catalog_sky` and `search_around_sky` on the k-d tree of 3.22.2, with a parallel build and query bounded by the match radius | 2 | B's match: 3.3 s to about 0.9 s |
| 4.2.5.2 | Writing FITS binary tables, fixed-size columns, byte-swapped in one pass | 2 | A's and B's write: 0.73 and 1.03 s to about 0.15 s; needed to finish either pipeline at all |
| 4.2.17 | Per-epoch values once per distinct time, for repeated or broadcast times | 2 | C written per row: 171 s to 0.5 s; nothing against the expert code |
| 4.2.4.6 | An interpolator for per-row `AltAz`, as AstroPy's `ErfaAstromInterpolator`, opt-in as in AstroPy | 1.5 | Unique-time `AltAz`: 53 times in AstroPy; Baryon's rows cost 0.23 µs each |
| 1.13.23 | Shortest round-trip number-to-text for `to_csv`, ECSV and f-strings | 1.5 | Text output, today 1.7 times slower than AstroPy |
| 4.2.14.2 | These pipelines as benchmarks, with one-core and 4-core figures, replacing the estimates | 2 | Measures the target |

Rows 2.10 and 4.2.16 together decide the several-core verdict; the next three settle pipeline
B and the writes. Question 3's answer adds row 4.2.4.7, reading JPL ephemeris files, 3 weeks;
question 4's adds the study row 1.13.24; question 5's adds the combined distances function to
row 4.2.8.2.

Left out: skipping zero-fill (under 1%); vectorizing ERFA's series across rows with SIMD, which
needs a sine and cosine that give the same bits in every lane as the scalar ones (question 4);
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

# AstroBaryon in 0.5.0: the prototype plan

AstroBaryon is the focus of release 0.5.0: "a usable prototype in that release, with 75%
AstroBaryon capability in v1.0.0" (the chief designer, 2026-12-08). This file says what the
prototype is, the rows that build it in order, the data it ships and how a user points it at
their own, and the questions still open for the chief designer. The
[AstroBaryon roadmap](astrobaryon-roadmap.md) stays the plan for the whole library, and
[`ROADMAP.md`](../../ROADMAP.md) holds every row's status; this file cites rows and never copies
their status.

Work on 0.4.0's bugs comes first. Nothing here starts while a 0.4.0 bug is open in the same
area.

## What is settled and what is proposed

**Settled by the chief designer (2026-12-08):**

- **No networking in 0.5.0.** The HTTP client and download cache (3.30) wait for a later release.
- **Earth orientation data ships with the release** and can be replaced by a file the user
  names, by path or in a configuration file.
- **Name lookup works offline**, from a star catalog file, not from an online service.
- **A small catalog is a separate download in the repository**, not built into the release: an
  OpenNGC extract under its own licence
  ([question 3](#q3-which-small-catalog-and-under-which-licence)).
- **Large catalogs are linked, not hosted**: the documentation links each to its official
  download page, and the user reads their own copy.
- **The lookup is catalog-agnostic.** Any table file works: the user names the columns that hold
  the name, the position and, optionally, proper motion, distance and epoch. No code path is
  written for one catalog.
- **The documentation for pointing at a catalog is very thorough, yet clear and concise.**
- **0.5.0 waits for the prototype**, with 0.4.x releases every two weeks until then.
- **The scope is the list below**, and the parts it leaves for later wait until after 0.5.0.
- **Photutils-Baryon's first slice ships in 0.5.0 too** (2026-12-13): the `photutils` package
  skeleton and reference data (4.7.2) and aperture photometry (4.7.4), about 20 weeks, as the
  [Photutils-Baryon plan](photutils-roadmap.md) describes them. Neither needs an AstroBaryon row.
- **The first GPU work ships in 0.5.0 too** (2026-12-13): the GPU study (4.5.1) and the first
  backend (4.5.2), about 15 weeks, beside AstroBaryon rather than after it. The backend waits for
  decision D.28, which the study proposes.

**Decided by the chief designer's answers on 2026-12-08:** every question under
[Open questions](#open-questions), each marked there. The row order is this plan's proposal.

## The usable prototype, as a list of things a user can do

The prototype is narrow, never sloppy ([CONTRIBUTING](../../CONTRIBUTING.md)): each task below
works end to end, with AstroPy's names
([decision 0039](../decisions/0039-astrobaryon-keeps-astropy-names.md)),
reference documentation, transition guide entries, a worked example beside its AstroPy version,
and validation against data recorded from AstroPy, as the
[five documentation rules](astrobaryon-roadmap.md#documentation-is-a-deliverable) require.

1. **Units and constants.** Write `5.0 * u.km / u.s`, convert with `.to(u.pc / u.Myr)`, and get a
   compile error for `distance + velocity`. Use the physical and astronomical constants AstroPy
   8 uses by default (CODATA 2022 and IAU 2015), such as `const.c`, `const.G` and `const.M_sun`.
2. **Time.** Make a `Time` from an ISO string, a Julian date or a modified Julian date, one value
   or an array; convert between UTC, TAI, TT, TDB, TCG, TCB and UT1; print it as ISO, JD or MJD;
   add a `TimeDelta`. Leap seconds and UT1 come from the bundled tables, offline.
3. **Sky positions.** Make a `SkyCoord` in ICRS, FK5, Galactic or an ecliptic frame from numbers
   or sexagesimal text; transform it to any other of these frames; take separations and position
   angles; move it with proper motion to another epoch. Arrays of a million positions transform
   in one call.
4. **Where something is in the sky from a place on Earth.** Make an `EarthLocation` from
   coordinates or from a built-in list of observatories, and transform a `SkyCoord` to `AltAz`
   for a time there, with or without refraction, and its airmass. Get the Sun's and the Moon's
   positions from the built-in ephemeris (ERFA's, as AstroPy's `"builtin"` uses).
5. **Find an object by name, offline.** `SkyCoord.from_name("M31")` reads the small catalog, or
   any catalog the user has pointed Baryon at, such as their own copy of Hipparcos or a Gaia
   download.
6. **Cosmology.** Use `FlatLambdaCDM`, `LambdaCDM`, the `w` models and the built-in parameter
   sets such as `Planck18`, for comoving, luminosity and angular diameter distances, the distance
   modulus, ages, lookback times and `z_at_value`.

Left for after 0.5.0, in the roadmap's milestone order: world coordinate systems (3.32), the
rest of 4.2.5 (FITS compression, writing tables, memory mapping), tables (4.2.6), models and
fitting (4.2.7), statistics and periodograms (4.2.9), visualization (4.2.10), data
containers (4.2.15), JPL ephemeris files, catalog cross-matching (it needs the spatial search
of 3.22), and online lookup (3.30).

## Prerequisites and where they stand

| Row | What the prototype needs from it | Plan |
| --- | --- | --- |
| 3.31 ERFA | Time scales, Earth rotation, precession and nutation, astrometry, frame conversions, geodetic conversions, the built-in Sun and Moon ephemerides | Built in two tranches; the first holds only what the prototype calls |
| 3.34 Operators on user types | `5.0 * u.km`, `t + dt`, `a - b` on angles | Built before units; its record settles reflected and in-place forms ([decision 0058](../decisions/0058-operators-are-dunder-methods.md)) |
| 3.35 Units at compile time | Every argument and result with a unit | Built after 3.34, once its syntax record is decided ([decision 0059](../decisions/0059-units-compile-time-first.md)) |
| 3.5 `Dyn[Trait]` | Not needed if frames are a closed set ([question 6](#q6-frames-as-a-closed-set-until-dynamic-dispatch)) | Waits |
| 3.25 Record and date arrays | Not needed: a `Time` array holds two arrays of `f64`, as ERFA's two-part dates do | Waits |
| 3.13, 3.14 DataFrame and file formats | Reading a user's catalog | Built: CSV and Parquet readers exist |
| 3.18, 3.19, 3.20 Special functions, integration, optimization | Cosmology's integrals, `hyp2f1`, elliptic integrals, `z_at_value`'s root finder | Built |

## The rows, in build order

Each row is done only with the five documentation rules met.

| Step | Row | Depends on |
| --- | --- | --- |
| 1 | 3.31.1 ERFA tranche 1: the functions the prototype calls, ported from ERFA 2.0.1 with its own test file `t_erfa_c.c` as the oracle, and checked on arrays against `pyerfa` | — |
| 1 | 3.34 Operators on user types | D.19 (decided) |
| 1 | 4.2.1.1 Reference data for the prototype: AstroPy 8.0.2 recordings for every task in the list above | — |
| 1 | 4.2.13 and 4.2.11 Package skeleton, documentation site and transition guide frame, for `units`, `constants`, `time`, `coordinates` and `cosmology` first | — |
| 2 | D.36 Units syntax decision record, then 3.35 compile-time units | 3.34 |
| 2 | 4.2.5.1 Reading FITS binary tables, the slice of 4.2.5 the name lookup needs | 3.14.3 (built) |
| 3 | 4.2.3.1 Units and constants | 3.35 |
| 3 | 4.2.2.1 Earth orientation data: the bundled IERS file, its reader and interpolation, the override by path or configuration, and the release step that refreshes the file | 3.31.1 |
| 4 | 4.2.2.2 `Time` and `TimeDelta` | 4.2.3.1, 4.2.2.1 |
| 4 | 4.2.8.1 Cosmology | 4.2.3.1 |
| 5 | 4.2.4.1 Angles, `EarthLocation` and the observatory list | 4.2.3.1, 3.31.1 |
| 6 | 4.2.4.2 `SkyCoord` with the core frames, transforms, separations, space motion, `AltAz`, and the Sun and Moon | 4.2.2.2, 4.2.4.1 |
| 7 | 4.2.4.3 Catalog-agnostic name lookup | 4.2.4.2, 4.2.5.1 |
| 7 | 4.2.4.4 The small catalog: an OpenNGC extract (NGC, IC and Messier, with cross-names) in a data folder outside the release archive, under CC-BY-SA-4.0, and the script that builds it | 4.2.4.3 |
| 7 | 4.2.13.1 User configuration file for data paths | [question 5](#q5-how-a-user-points-baryon-at-their-files) |
| 8 | 4.2.12.1 Worked examples and tutorials: plan a night's observation, convert times, compute distances | every row above |
| 8 | 4.2.14.1 Benchmarks against AstroPy: a million positions from ICRS to Galactic and to `AltAz`, a million times from UTC to TDB (slice of 4.2.14) | every row above |
| 9 | 3.31.2 ERFA tranche 2: the remaining functions | 3.31.1 |

Steps run in parallel where their dependencies allow; the three-thread cap sets how many at a
time. ERFA tranche 2 is not needed for the prototype and can follow the release.

## Data the release carries

| Data | Source | Licence | Where it lives |
| --- | --- | --- | --- |
| Leap seconds | ERFA's own table in `eraDat` | ERFA's BSD-3-Clause, with its notice, as the ERFA port carries it | Inside the ERFA port |
| Earth orientation: UT1−UTC and polar motion | IERS Rapid Service `finals2000A`, published by USNO | USNO marks it "Distribution Statement A. Approved for public release: distribution unlimited"; no other terms found | A file in the standard library, refreshed by a release step |
| Small catalog | [OpenNGC](https://github.com/mattiaverga/OpenNGC): NGC, IC and Messier objects with their cross-names | CC-BY-SA-4.0, an exception to rule 6 for its folder ([question 3](#q3-which-small-catalog-and-under-which-licence)) | A data folder in the repository, outside the release archive |
| Observatory list | Each observatory's own published coordinates, with the source per entry | Facts with sources; AstroPy's `sites.json` is not copied, since its repository states no licence that was found | A file in the standard library |

Every file of third-party data is listed in [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md)
in the pull request that adds it.

### What was checked about catalog licences (2026-12-08)

- **OpenNGC** (NGC, IC and Messier objects with their cross-names): CC-BY-SA-4.0, stated in its
  README. Share-alike, with attribution; commercial use allowed.
- **Hipparcos and Tycho-2** (ESA): CC BY-NC 3.0 IGO, with "Credit: ESA"; commercial use needs a
  licence from ESA. Not compatible with Apache-2.0 or MIT, so not hosted.
- **NGC 2000.0** (HEASARC): copyright of Sky Publishing Corporation, for scientific research,
  no commercial use without permission. Not hosted.
- **Yale Bright Star Catalogue, 5th edition**: HEASARC says Yale University Observatory or the
  authors keep the copyright and offers it for scientific research only. No permission to
  redistribute was found. Not hosted.

So no bright-star list with a clean licence was found, and in the prototype a star is found by
name only in a catalog the user points Baryon at.

## Name lookup without a fixed catalog

`SkyCoord.from_name(name)` looks the name up in each catalog the user has registered, in the
order registered, then in the small catalog, and returns the first match. The rules:

- **A catalog is a table file and a column map.** The user names the column of the name, of
  right ascension and of declination, and, optionally, the columns of other names (aliases),
  proper motion in each coordinate, parallax or distance, radial velocity, and the epoch, or one
  epoch for the whole file. Each mapped column says its unit, such as degrees, hours or
  sexagesimal text. Nothing else in the file is read.
- **File formats in the prototype**: CSV and TSV (with `#` comment lines, so ECSV files read
  too), Parquet, fixed-width text described by byte ranges, the layout VizieR and the CDS
  publish catalogs in, and FITS binary tables (4.2.5.1). VOTable follows with 4.2.6
  ([question 8](#q8-catalog-file-formats-in-the-prototype)).
- **Names match as astronomers write them**: case and runs of spaces are ignored, so `m31`,
  `M 31` and `M31` are one name. A catalog prefix such as `HIP` is part of the name as the
  column holds it, or added by the column map.
- **A miss says where it looked**: the error lists the catalogs searched, so a user knows which
  file to add.
- **Cost**: a catalog is read once per program, on its first lookup, and kept as a name index.

The documentation is one how-to page, "Pointing AstroBaryon at a star catalog", and its
reference entries. The page explains the column map once, then gives a short worked example for
each catalog people use most, with a link to the official download page and the exact map for
that download: Hipparcos, Tycho-2, Gaia DR3, 2MASS, SDSS, the Yale Bright Star Catalogue and
OpenNGC. The examples run in CI on small extracts written by the tests, not on the catalogs.

## Earth orientation data

The release carries a recent `finals2000A` file. A user replaces it with a newer file of the same
format, named in code or in the configuration file
([question 5](#q5-how-a-user-points-baryon-at-their-files)).
Only transforms that need UT1 or polar motion read it: UT1 itself, `ITRS`, `AltAz` and the Sun and
Moon seen from Earth. ICRS to Galactic, for example, never does. A date past the end of the
table is [question 4](#q4-a-date-past-the-end-of-the-earth-orientation-table). The release
checklist gains a step that refreshes the file before each tag.

## How "75% by 1.0.0" is measured

By the transition guide's coverage list (4.2.11): the share of the public names in the AstroPy
subpackages in scope that AstroBaryon provides, out of all of them (the chief designer,
2026-12-08, [question 7](#q7-what-75-percent-measures)).

Since 2026-12-23 it is no condition for 1.0.0. By then a third of the names, 246 of 738, was left
out on purpose, so 75% of all of them could not be reached. The goal for a later 1.x release is 75%
of the names meant to be built, that is all but those left out (the chief designer, 2026-12-23).
On 2026-12-25 the chief designer left out 95 more, which took 1.0.0's 69% to 83% with nothing new
built, so the share says less than it did; [the coverage pages](../reference/astropy-coverage.md)
give it both ways.

## Open questions

All eight were answered by the chief designer on 2026-12-08, each with the recommended answer,
and the answer to question 8 was then widened to add FITS binary tables; the answers are
recorded below.

### Q1. When 0.5.0 ships

**Decided (the chief designer, 2026-12-08): 0.5.0 waits for the prototype.** It ships when the
prototype list above is done, and 0.4.x releases go out every two weeks in between.

### Q2. Units before the time and coordinate APIs

**Decided (the chief designer, 2026-12-08): units first.** Operators on user types (3.34) and
compile-time units (3.35) are built before the time and coordinate rows, so every prototype API
takes and returns quantities with units from the start. ERFA, the reference data and the
documentation skeleton are built alongside. The units syntax is its own decision, D.36,
answered on 2026-12-09: AstroPy's spelling, with units of one kind converting on their own
([decision 0078](../decisions/0078-units-syntax.md)).

### Q3. Which small catalog, and under which licence

**Decided (the chief designer, 2026-12-08): OpenNGC, with an exception.** An OpenNGC extract
(NGC, IC and Messier, with cross-names) sits in a data folder outside the release archive, under
its own CC-BY-SA-4.0 licence, with the script that builds it.
[Rule 6](../../CONTRIBUTING.md#rule-6-few-dependencies) gets an exception for that folder,
written into the rule by the pull request that adds the folder. Stars
are found by name only in catalogs the user points Baryon at.

### Q4. A date past the end of the Earth orientation table

**Decided (the chief designer, 2026-12-08): an error, with an opt-out.** A date past the end
of the table stops with an error that gives the table's last date and how to point Baryon at a newer
file. A setting lets the user accept reduced accuracy instead, as AstroPy's
`iers_degraded_accuracy` does.

### Q5. How a user points Baryon at their files

**Decided (the chief designer, 2026-12-08): in code and in a configuration file.** The file is
INI text with AstroPy's section and key names, such as `[utils.iers.iers] iers_file`, plus one
section per catalog with its column map. It is read from Baryon's configuration folder, or from
a path given in an environment variable. As built (row 4.2.13.1), and confirmed by the chief
designer on card 142 (2026-12-09, "Baryon's own settings folder"): `astrobaryon.cfg` in
`~/.config/baryon/` or `$XDG_CONFIG_HOME/baryon/`, or the file `BARYON_ASTROBARYON_CONFIG` names;
one `[coordinates.catalogs.<label>]` section per catalog, searched in file order, and
`[coordinates] openngc` for the OpenNGC extract, searched last
([settings file](../reference/astrobaryon-settings.md)).

### Q6. Frames as a closed set until dynamic dispatch

**Decided (the chief designer, 2026-12-08): a fixed set of frames for now.** The prototype's
frames are a sum type; a user defines a new frame once `Dyn[Trait]` (3.5) is built.

### Q7. What 75 percent measures

**Decided (the chief designer, 2026-12-08): the share of AstroPy's names mapped.** Progress
toward "75% by 1.0.0" is the share of the public names in the AstroPy subpackages in scope that
AstroBaryon provides, shown on the transition guide's coverage list (4.2.11), which CI checks.

### Q8. Catalog file formats in the prototype

**Decided (the chief designer, 2026-12-08): text, Parquet and FITS now; VOTable later.** The
prototype reads CSV, TSV and ECSV, Parquet, fixed-width text described by byte ranges, and FITS
binary tables. The FITS part is row 4.2.5.1, a slice of 4.2.5: read-only `BINTABLE` extensions
with fixed-size columns of every type code and repeat count, `TSCAL`/`TZERO` scaling and
`TNULL` missing values, built on the `fits` module of 3.14.3. Variable-length array columns,
writing tables, tile compression and memory mapping stay in 4.2.5. Its size is an estimate of
3 weeks, against 6 for the lookup itself (4.2.4.3) and 221 for the rows of steps 1 to 8, so
about 1.4 percent more; the whole of 4.2.5 is 115. VOTable follows with 4.2.6.

## Risks

- **Units are compiler work**, and the units syntax needs a decision; every API row waits on
  them (Q2).
- **ERFA tranche 1 is about half of ERFA**: the largest single row of the prototype.
- **Validation at microarcsecond and nanosecond level** is where the time goes, as the AstroPy
  study warned; the reference data row starts first for that reason.

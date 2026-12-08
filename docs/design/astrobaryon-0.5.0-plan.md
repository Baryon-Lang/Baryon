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
- **A small catalog is a separate download in the repository**, not built into the release.
- **Large catalogs are linked, not hosted**: the documentation links each to its official
  download page, and the user reads their own copy.
- **The lookup is catalog-agnostic.** Any table file works: the user names the columns that hold
  the name, the position and, optionally, proper motion, distance and epoch. No code path is
  written for one catalog.
- **The documentation for pointing at a catalog is very thorough, yet clear and concise.**

**Proposed, not yet confirmed:** the prototype's scope below, the row order, the data sources,
and every answer recommended under [Open questions](#open-questions).

## The usable prototype, as a list of things a user can do

The prototype is narrow, never sloppy ([CONTRIBUTING](../../CONTRIBUTING.md)): each task below
works end to end, with AstroPy's names ([decision 0039](../decisions/0039-astrobaryon-keeps-astropy-names.md)),
reference documentation, transition guide entries, a worked example beside its AstroPy version,
and validation against data recorded from AstroPy, as the
[five documentation rules](astrobaryon-roadmap.md#documentation-is-a-deliverable) require.

1. **Units and constants.** Write `5.0 * u.km / u.s`, convert with `.to(u.pc / u.Myr)`, and get a
   compile error for `distance + velocity`. Use the physical and astronomical constants AstroPy
   uses by default (CODATA 2018 and IAU 2015), such as `const.c`, `const.G` and `const.M_sun`.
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

Left for after 0.5.0, in the roadmap's milestone order: world coordinate systems (3.32), FITS
beyond images (4.2.5), tables (4.2.6), models and fitting (4.2.7), statistics and periodograms
(4.2.9), visualization (4.2.10), data containers (4.2.15), JPL ephemeris files, catalog
cross-matching (it needs the spatial search of 3.22), and online lookup (3.30).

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
| 3 | 4.2.3.1 Units and constants | 3.35 |
| 3 | 4.2.2.1 Earth orientation data: the bundled IERS file, its reader and interpolation, the override by path or configuration, and the release step that refreshes the file | 3.31.1 |
| 4 | 4.2.2.2 `Time` and `TimeDelta` | 4.2.3.1, 4.2.2.1 |
| 4 | 4.2.8.1 Cosmology | 4.2.3.1 |
| 5 | 4.2.4.1 Angles, `EarthLocation` and the observatory list | 4.2.3.1, 3.31.1 |
| 6 | 4.2.4.2 `SkyCoord` with the core frames, transforms, separations, space motion, `AltAz`, and the Sun and Moon | 4.2.2.2, 4.2.4.1 |
| 7 | 4.2.4.3 Catalog-agnostic name lookup | 4.2.4.2 |
| 7 | 4.2.4.4 The small catalog: a data folder and the script that builds it | [question 3](#q3-which-small-catalog-and-under-which-licence) |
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
| Observatory list | Each observatory's own published coordinates, with the source per entry | Facts with sources; AstroPy's `sites.json` is not copied, since its repository states no licence that was found | A file in the standard library |
| Small catalog | [Question 3](#q3-which-small-catalog-and-under-which-licence) | See the question | A data folder in the repository, outside the release archive |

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
  too), Parquet, and fixed-width text described by byte ranges, the layout VizieR and the CDS
  publish catalogs in. FITS binary tables and VOTable follow with 4.2.5 and 4.2.6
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
format, named in code or in the configuration file ([question 5](#q5-how-a-user-points-baryon-at-their-files)).
Only transforms that need UT1 or polar motion read it: UT1 itself, `ITRS`, `AltAz` and the Sun and
Moon seen from Earth. ICRS to Galactic, for example, never does. A date past the end of the
table is [question 4](#q4-a-date-past-the-end-of-the-earth-orientation-table). The release
checklist gains a step that refreshes the file before each tag.

## How "75% by 1.0.0" is measured

[Question 7](#q7-what-75-percent-measures) proposes measuring it with the transition guide's
coverage list (4.2.11): the share of the public names in the AstroPy subpackages in scope that
are mapped, out of all of them. The list exists, is checked in CI, and is how a user sees what
is missing.

## Open questions

Each needs the chief designer's answer. The recommended answer is first.

### Q1. When 0.5.0 ships

The planner has put this to the chief designer already; its answer replaces this section.

- **Recommended: 0.5.0 ships when the prototype list above is done**, and fixes in between ship
  as 0.4.x releases on the two-week schedule. *Why I recommend it:* the prototype is many weeks
  of work behind ERFA, operators and units, so a 0.5.0 cut two weeks after 0.4.0 would ship
  without it, and the goal names the release.
- *Not recommended: keep 0.5.0 on the two-week schedule.* It would hold whatever had merged,
  likely no AstroBaryon at all, and the prototype would land in 0.6.0 or later.

### Q2. Units before the time and coordinate APIs

- **Recommended: build operators (3.34) and compile-time units (3.35) first**, so every
  prototype API takes and returns quantities with units from the start. *Why I recommend it:*
  units are decided ([decision 0059](../decisions/0059-units-compile-time-first.md)), the
  prototype's headline is unit errors at compile time, and `Time + TimeDelta` needs operators
  anyway.
- *Not recommended: plain `f64` arguments with the unit in the name now, units later.* Faster
  to a first build, but every signature changes when units arrive, breaking every user's code
  one release later.
- *Not recommended: a run-time `Quantity` first.* It reverses decision 0059's order and costs
  run time on every operation, which is what Baryon is meant to beat.

The units syntax itself comes as its own question with the 3.35 decision record.

### Q3. Which small catalog, and under which licence

- **Recommended: host an OpenNGC extract (NGC, IC and Messier, with cross-names) under its own
  CC-BY-SA-4.0 licence, in a data folder outside the release archive, with its build script.**
  *Why I recommend it:* it is what was asked, a downloadable catalog in the repository; OpenNGC
  is made to be redistributed, and allows commercial use; share-alike binds only the data file,
  not the code that reads it. It needs an exception to
  [rule 6](../../CONTRIBUTING.md#rule-6-few-dependencies), which asks third-party content to be
  compatible with Apache-2.0 and MIT.
- *Not recommended: host only the build script*, which downloads OpenNGC on the user's machine.
  No exception is needed, but `from_name("M31")` fails until the user runs it once, online.
- *Not recommended: Hipparcos, NGC 2000.0 or the Yale Bright Star Catalogue*: non-commercial or
  research-only terms (see [the check above](#what-was-checked-about-catalog-licences-2026-12-08)).

### Q4. A date past the end of the Earth orientation table

- **Recommended: raise an error that names the table's last date and how to point at a newer
  file, with a setting that allows degraded accuracy instead**, as AstroPy's default
  `iers_degraded_accuracy = "error"` does. *Why I recommend it:* a silent error of up to a second
  in UT1 moves a star by up to 15 arcseconds in `AltAz`; the error matches AstroPy.
- *Not recommended: warn and carry on.* Baryon has no warnings mechanism yet, so a warning would
  be a line on standard error that pipelines miss.

### Q5. How a user points Baryon at their files

- **Recommended: in code, and in a configuration file with AstroPy's layout** (an INI file with
  AstroPy's section and key names, such as `[utils.iers.iers] iers_file`, plus a section per
  catalog), read from Baryon's configuration folder or a path in an environment variable. *Why
  I recommend it:* it meets "config/input files", an AstroPy user already knows the keys, and a
  script need not repeat paths.
- *Not recommended: in code only.* Every program repeats the paths.
- *Not recommended: environment variables only.* Clumsy for several catalogs, each with a column
  map.

### Q6. Frames as a closed set until dynamic dispatch

- **Recommended: the prototype's frames are a fixed set (a sum type), and a user cannot define a
  new frame until `Dyn[Trait]` (3.5).** *Why I recommend it:* sum types are built; waiting for
  3.5 and its record delays every coordinate row.
- *Not recommended: build 3.5 first.* User-defined frames are rare in day-to-day astrometry.

### Q7. What 75 percent measures

- **Recommended: the coverage list of the transition guide (4.2.11)**: mapped public names over
  all public names in the subpackages in scope. *Why I recommend it:* it is already planned and
  checked in CI, and it is what a user sees.
- *Not recommended: the share of AstroPy's tests passed against recorded data.* A better measure
  of correctness, but tests are uneven across subpackages and not all can be recorded.

### Q8. Catalog file formats in the prototype

- **Recommended: CSV and TSV (ECSV included), Parquet, and fixed-width text by byte ranges.**
  *Why I recommend it:* VizieR, the Gaia archive and most survey sites offer one of these, and
  the readers exist or are small.
- *Not recommended: add FITS binary tables and VOTable now.* They are rows 4.2.5 and 4.2.6, each
  larger than the whole lookup.

## Risks

- **Units are compiler work**, and the units syntax needs a decision; every API row waits on
  them (Q2).
- **ERFA tranche 1 is about half of ERFA**: the largest single row of the prototype.
- **Validation at microarcsecond and nanosecond level** is where the time goes, as the AstroPy
  study warned; the reference data row starts first for that reason.

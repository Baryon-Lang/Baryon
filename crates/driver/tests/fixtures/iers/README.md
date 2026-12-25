# Earth orientation fixtures and the release's table

The `astrobaryon.utils.iers` module (roadmap 4.2.2.1,
[Earth orientation data](../../../../../docs/reference/earth-orientation.md)) reads the IERS
Rapid Service file `finals2000A`. This folder holds the script that writes the table the release
carries and a slice of the file for the build tests in [`../../build/iers.rs`](../../build/iers.rs).

- [`make_finals.py`](make_finals.py) writes
  [`crates/driver/library/iers_finals.byn`](../../../library/iers_finals.byn) from a
  `finals2000A.all` file. It keeps each day's UT1-UTC and polar motion, Bulletin B's values where
  the file has them and Bulletin A's otherwise, with a letter for each saying which, and drops
  the empty days at the file's end, as AstroPy's `IERS_A` does. Each number is a whole
  number of the file's last digit at one place of its line, which Baryon reads fast and turns into
  the same `f64` AstroPy parses. It needs only Python's standard library. The release checklist
  runs it before each tag
  ([Release checklist](../../../../../docs/releasing.md)):

  ```text
  curl -O https://maia.usno.navy.mil/ser7/finals2000A.all
  python3 -I crates/driver/tests/fixtures/iers/make_finals.py finals2000A.all 2027-01-05
  ```

  The table now in the library was written from the copy in `astropy-iers-data`
  0.2026.12.21.0.35.56, which carries USNO's file, since the machine that wrote it could not reach
  USNO; the third argument of the script records that.
- `finals2000A-slice.all` is 44 lines of the file, unchanged, from package 0.2026.12.7.0.34.41: the
  41 days from MJD 61360 (2026-11-16) to 61400 (2026-12-26), measured values then predictions from
  MJD 61371, and the last three lines of the file, which hold only dates. The tests read it as a
  user's file.

- [`make_eopc04.py`](make_eopc04.py) writes `eopc04-made.txt`, twelve days of invented numbers in the
  format of the IERS's `eopc04.1962-now`, and `eopc04-made.expected`, what AstroPy's `IERS_B` reads
  from it (roadmap 4.2.2.6).

The data of the first two is USNO's, marked "Distribution Statement A: Approved for public release; distribution
unlimited", and listed in [`THIRD-PARTY-NOTICES.md`](../../../../../THIRD-PARTY-NOTICES.md).

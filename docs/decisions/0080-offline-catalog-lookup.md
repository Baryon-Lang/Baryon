# 0080. A program looks a name up offline in catalogs it describes, kept in a `Catalogs` value

Status: Accepted
Date: 2026-12-09
Roadmap: 4.2.4.3

## Context

AstroPy's `SkyCoord.from_name("M31")` asks the CDS Sesame service over the network. The 0.5.0
prototype finds names offline instead, in table files the user points it at, then in a small
bundled catalog, OpenNGC (row 4.2.4.4); the chief designer settled that on 2026-12-08
([0.5.0 plan](../design/astrobaryon-0.5.0-plan.md#name-lookup-without-a-fixed-catalog)): a
catalog is a table file and a column map; the formats are CSV, TSV, ECSV, Parquet, fixed-width
text and FITS binary tables (questions 5 and 8); catalogs are named in code and in a
configuration file (row 4.2.13.1); names match ignoring case and runs of spaces; registered
catalogs are searched in order, then OpenNGC; a miss lists where it looked; a catalog is read
once and kept as a name index.

AstroPy has no call to describe a catalog, so these names are new, and four questions are open:

1. **Where the name index lives.** "Read once per program" needs a place that outlives one
   call. Baryon has no module-level variables and rule 1 forbids global mutable state.
2. **How a column map is written**, including a column whose name is not a Baryon name, such as
   `B-V` or `e_RAdeg`, and the units of each column before compile-time units (3.35) exist.
3. **What a match returns** before `SkyCoord` (4.2.4.2) exists.
4. **How far name matching goes**: OpenNGC writes `NGC0224` and `M` `031`, which a person
   writes `NGC 224` and `M31`.

## Decision

The chief designer accepted this record on 2026-12-09 (card 136).

1. **A `Catalogs` value holds the catalogs and their name indexes.** A program builds it,
   adds each `Catalog` in search order, and keeps it; its first lookup in a catalog reads the
   file and builds that catalog's index, and later lookups use it. Nothing is global.
   `SkyCoord.from_name(name, catalogs=catalogs)` searches it; `SkyCoord.from_name(name)` with no
   `catalogs` reads the configuration file's catalogs, then OpenNGC, on each call, and the
   reference says that one lookup in a loop should pass a `Catalogs` instead.

   ```python
   from astrobaryon.coordinates import Catalog, Catalogs

   catalogs = Catalogs()
   catalogs.add(Catalog("hip_main.fits", names=["HIP"], prefix="HIP",
                        ra="RAICRS", dec="DEICRS", pm_ra_cosdec="pmRA", pm_dec="pmDE",
                        parallax="Plx", epoch=1991.25))
   entry = catalogs.lookup("hip 32349")
   ```

2. **A column map is a `Catalog`, whose columns are named by strings**, so any column name a
   file holds, `B-V` included, can be mapped. Its keywords: the file's path; `format`, with
   AstroPy's `Table.read` names (`"ascii.csv"`, `"ascii.tab"`, `"ascii.ecsv"`,
   `"ascii.fixed_width_no_header"`, `"parquet"`, `"fits"`), found from the file's extension when
   left out; `names`, the columns that hold names, the first being the entry's own name;
   `prefix`, put before each value of the first name column, such as `"HIP"`; `separator`, which
   splits a cell holding several names; `ra` and `dec` with `ra_unit` (`"deg"`, `"hourangle"`,
   `"rad"`) and `dec_unit` (`"deg"`, `"rad"`), a column of text being read as sexagesimal, as
   AstroPy's `Angle` reads `"06 45 08.9"`; the optional `pm_ra_cosdec` and `pm_dec` (mas/yr),
   `parallax` (mas), `distance` (pc) and `radial_velocity` (km/s); `epoch`, one Julian year for
   the file, or `epoch_column`; `hdu`, the FITS HDU; and for fixed-width text, `col_names`,
   `col_starts` and `col_ends`, AstroPy's 0-based byte columns. Until compile-time units exist the
   units are these strings, in the units listed; afterwards the same keywords take units.
3. **A match is a `CatalogEntry`** with the catalog's path, the matched name, right ascension and
   declination in degrees, and the optional motions, parallax, distance, radial velocity and
   epoch, each `f64 | None`, so the lookup is useful and tested before `SkyCoord`; `from_name`
   then builds a `SkyCoord` from it. A miss raises `NameResolveError`, AstroPy's error class,
   whose message lists every catalog searched.
4. **Names match as astronomers write them**: case is ignored, every space is dropped, and
   leading zeros of the last run of digits are dropped, so `M31`, `m 31` and `M031` are one name,
   and `NGC 224` matches OpenNGC's `NGC0224`. The same rule applies to the catalog's names and to
   the name asked for, so two names match only when they read the same to a person.

## Consequences

- Any catalog in a supported format is found with no code for that catalog; the how-to page
  gives the map for each big catalog.
- A program that looks up many names builds its indexes once; one that calls
  `from_name(name)` alone pays a file read per call, as AstroPy pays a network request.
- The column map works before compile-time units and before `SkyCoord`, and both arrive without
  changing it: the unit strings become units, and `from_name` wraps `lookup`.
- Two names that differ only in the leading zeros of their last number are one name; no
  catalog in the how-to page has such a pair.
- The configuration file's catalog sections (row 4.2.13.1) use the same keywords as
  `Catalog`, one section per catalog.

## Amendment, 2026-12-09: the module's name

The chief designer answered card 144 with AstroBaryon's dotted modules: the lookup lives in
`astrobaryon.coordinates`, imported as `from astrobaryon.coordinates import Catalog, Catalogs`,
not in a top-level `coordinates`. Nothing else in this record changes; the configuration
file's sections keep the title `[coordinates.catalogs.<label>]`.

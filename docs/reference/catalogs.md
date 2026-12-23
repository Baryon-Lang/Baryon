# Star catalogs

[What works and what is coming](status.md#data-files) says which parts of this chapter the compiler
builds into programs yet.

AstroPy's `SkyCoord.from_name("Vega")` asks an online service where Vega is. AstroBaryon
answers offline, from star catalogs the program points it at: a Hipparcos file, a Gaia
extract, a survey's source list, or a table of one's own. The `astrobaryon.coordinates`
module, AstroPy's `astropy.coordinates`, describes each catalog with a `Catalog`, a column map,
and keeps them in a `Catalogs` value that looks names up
([decision 0080](../decisions/0080-offline-catalog-lookup.md), roadmap 4.2.4.3). No catalog
needs code of its own: a map of column names is enough. [Column maps for the big
catalogs](catalog-maps.md) is the how-to: writing a map for any catalog, and the maps for
Hipparcos, Tycho-2, Gaia DR3, 2MASS, SDSS, the Yale Bright Star Catalogue and OpenNGC.

## Looking a name up

With `hip_main.fits`, the Hipparcos catalogue as VizieR serves it (I/239), this program finds
Vega by its Hipparcos number and by name in a second, smaller file:

```python
from astrobaryon.coordinates import Catalog, Catalogs, NameResolveError


def main() -> Raises[None, OSError | ValueError]:
    catalogs = Catalogs()
    catalogs.add(
        Catalog(
            "hip_main.fits",
            names=["HIP"],
            prefix="HIP",
            ra="RAICRS",
            dec="DEICRS",
            pm_ra_cosdec="pmRA",
            pm_dec="pmDE",
            parallax="Plx",
            epoch=1991.25,
        )
    )
    catalogs.add(Catalog("bright.csv", names=["Name", "Bayer"], ra="RAdeg", dec="DEdeg"))
    for name in ["HIP 91262", "hip091262", "alf Lyr", "M31"]:
        try:
            star = catalogs.lookup(name)
            print(star.name, star.ra, star.dec, star.parallax)
        except NameResolveError as error:
            print(error.message)
```

- **`Catalogs()` starts empty**, and `catalogs.add(catalog)` adds one, searched after those
  added before it. `catalogs.lookup(name)` gives the `CatalogEntry` of the first catalog that
  holds the name.
- **A file is read once.** The first lookup that reaches a catalog reads its file, only the
  columns its map names, and builds a name index; every later lookup is a dictionary search.
  Keep the `Catalogs` value and look names up through it, rather than building it again.
- **A miss raises `NameResolveError`**, AstroPy's error class, whose `message` names every
  catalog searched: `Unable to find coordinates for name 'M31' in hip_main.fits, bright.csv`.

## Names

Names are matched as astronomers write them:

- case does not matter, and neither do spaces: `HIP 91262`, `hip91262` and `Hip 91262` are one
  name;
- the leading zeros of the name's last number do not matter: `M31`, `M 031` and `M031` are one
  name, and `NGC 224` finds the `NGC0224` OpenNGC writes.

The same rule is applied to every name in a catalog and to the name asked for. A name in two
rows of one catalog is found in the first.

The map's `names` are the columns that hold names; the first is the entry's own `name`.
`prefix` is put before each value of the first one, for a catalog whose names are bare numbers,
as Hipparcos's `HIP` column is: with `prefix="HIP"`, its `91262` is found as `HIP 91262`.
`separator` splits a cell that holds several names, such as `Vega,alf Lyr`.

## The column map

| Keyword | What it names | Default |
| --- | --- | --- |
| `path` | The catalog file, the first argument | required |
| `names` | The columns of names, a `list[str]` | required |
| `ra`, `dec` | The columns of right ascension and declination | required |
| `ra_unit` | `"deg"`, `"hourangle"` or `"rad"` | `"deg"` |
| `dec_unit` | `"deg"` or `"rad"` | `"deg"` |
| `format` | The file's format, by AstroPy's `Table.read` name, below | from the file's name |
| `prefix`, `separator` | See [Names](#names) | none |
| `pm_ra_cosdec`, `pm_dec` | The columns of proper motion, mas/yr, the first times cos(dec) as AstroPy's are | none |
| `parallax` | The column of parallax, mas | none |
| `distance` | The column of distance, pc | none |
| `radial_velocity` | The column of radial velocity, km/s | none |
| `epoch` | The epoch of every position, a Julian year such as `2016.0` | none |
| `epoch_column` | The column of each row's epoch, a Julian year | none |
| `hdu` | The HDU of a FITS table, counted from 0, or from the last, -1, as `fits.getdata`'s `ext` is | the first table, as `Table.read` chooses |
| `col_names`, `col_starts`, `col_ends` | Fixed-width text: each column's name and its first and last character, 0-based | none |

- **Columns are named by strings**, so any name a file holds can be mapped, `B-V` and
  `e_RAdeg` included.
- **A position in text is read as sexagesimal**, as AstroPy's `Angle` reads it: `06 45 08.9`,
  `-16:42:58` or `6h45m08.9s`, in the column's unit, hours for `ra_unit="hourangle"`. Marks
  in the text name its unit instead, so `6h45m` is in hours in a column of degrees, and a part
  may not be skipped: `10d20s` is an error. A number is read in the column's unit. Every
  position comes back in degrees.
- **Units are strings for now.** Once units are checked when compiling (roadmap 4.2.3.1), the
  same keywords take units.

## Formats

| `format` | The file | Told from |
| --- | --- | --- |
| `"ascii.csv"` | Text with a header row, fields separated by commas, as [CSV files](csv-files.md) | `.csv` |
| `"ascii.tab"` | The same, fields separated by tabs | `.tsv`, `.tab` |
| `"ascii.ecsv"` | AstroPy's ECSV: `#` header lines, then text with a header row, fields separated by the `delimiter` the header names, a space by default | `.ecsv` |
| `"ascii.fixed_width_no_header"` | Lines with no header, each column the characters from its `col_starts` to its `col_ends` entry; blank lines and `#` lines are passed over | `col_starts` given |
| `"parquet"` | A [Parquet file](parquet-files.md)'s columns of text, whole numbers or floats | `.parquet`, `.pq` |
| `"fits"` | A [FITS binary table](fits-tables.md) | `.fits`, `.fit`, `.fts` |

The CDS and VizieR describe fixed-width catalogs by byte ranges counted from 1, `Bytes 9-20`:
`col_starts` takes each range's first byte less one, and `col_ends` its last less one.

A column of whole numbers keeps every digit as a name, so a Gaia `source_id` of 19 digits is
found exactly.

## A `SkyCoord` from a name

`SkyCoord.from_name(name, catalogs)` is AstroPy's `SkyCoord.from_name`, answered from the
catalogs instead of the network: the first catalog that holds the name gives its right
ascension and declination, read as ICRS, as AstroPy reads Sesame's answer, and `frame=` puts
the coordinate in another frame:

```python
from astrobaryon.coordinates import Catalogs, SkyCoord

catalogs = Catalogs()
catalogs.add_openngc("data/openngc/openngc.tsv")
m31 = SkyCoord.from_name("M31", catalogs)
print(m31.ra.degree, m31.dec.degree)            # 10.684791666666664 41.26905555555555
crab = SkyCoord.from_name("Crab Nebula", catalogs, frame="galactic")
print(crab.l.degree, crab.b.degree)
```

Every coordinate is AstroPy's to the last bit when Sesame answers with the same position, in
ICRS, Galactic, FK5 and the barycentric mean ecliptic. As in AstroPy, the coordinate holds the
position only: a catalog's motion, parallax and epoch stay on the `CatalogEntry` that
`catalogs.lookup(name)` gives, for a program that wants them.

`SkyCoord.from_name(name)` with no catalogs uses those of the [settings
file](#catalogs-in-the-settings-file), read again on every call; a program that looks up more
than one name builds them once with `Catalogs.from_config()` and passes them.

## Catalogs in the settings file

`Catalogs.from_config()` builds a `Catalogs` from AstroBaryon's [settings
file](astrobaryon-settings.md): one catalog for each `[coordinates.catalogs.<label>]` section,
searched in the order the sections are written, and the OpenNGC extract that `openngc` in
`[coordinates]` names, searched last. A section's keys are the keywords of `Catalog`:

```ini
[coordinates]
openngc = /data/catalogs/openngc.tsv

[coordinates.catalogs.hipparcos]
path = /data/catalogs/hip_main.fits
names = HIP
prefix = HIP
ra = RAICRS
dec = DEICRS
epoch = 1991.25
```

With no settings file it gives no catalogs, and every name is a miss. A catalog section with no
`path` raises `ValueError`, naming the file and the line, as every other mistake in the file
does.

## What a lookup gives

`catalogs.lookup(name)` gives a `CatalogEntry`, all the catalog says about the object:

| Field | Type | Holds |
| --- | --- | --- |
| `catalog` | `str` | the path of the catalog that held the name |
| `name` | `str` | the entry's name, from the first name column, with the prefix |
| `ra`, `dec` | `f64` | the position, degrees |
| `pm_ra_cosdec`, `pm_dec` | `f64 \| None` | proper motion, mas/yr |
| `parallax` | `f64 \| None` | mas |
| `distance` | `f64 \| None` | pc |
| `radial_velocity` | `f64 \| None` | km/s |
| `epoch` | `f64 \| None` | the position's epoch, a Julian year: the row's, else the catalog's |

A field is `None` when the map names no column for it or the row's cell is empty.

The position is taken to be ICRS, the frame AstroPy's `SkyCoord.from_name` gives, so `ra` and
`dec` are an ICRS longitude and latitude. A catalog kept in another frame, such as FK4 at B1950,
is not converted yet.

## Errors

`catalogs.lookup(name)` and `SkyCoord.from_name` raise:

| Error | When |
| --- | --- |
| `NameResolveError` | No catalog holds the name |
| `OSError` | A catalog's file cannot be read, or is a damaged Parquet or FITS file |
| `ValueError` | A map does not fit its file: a column the file lacks, a format that cannot be told, a unit not listed, a position that is not a number or an angle, or a matched row with no position; the message names the file, and the row where one is at fault. Also, from `from_name`, a frame it does not know, and from `Catalogs.from_config()` and `from_name(name)`, a settings file it does not understand |

## The OpenNGC extract

The repository's [`data/openngc`](../../data/openngc/README.md) folder holds `openngc.tsv`, the
NGC, IC and Messier objects of [OpenNGC](https://github.com/mattiaverga/OpenNGC), each with the
other names it goes by: its Messier, NGC and IC numbers, its common names and the names of its
duplicate entries. It is under OpenNGC's own CC-BY-SA-4.0 licence, so it is not in the release
archive ([decision 0085](../decisions/0085-data-folder-outside-the-release.md)): download it,
then name its path.

```python
from astrobaryon.coordinates import Catalog, Catalogs

catalogs = Catalogs()
catalogs.add_openngc("data/openngc/openngc.tsv")
catalogs.add(Catalog("hip.fits", names=["HIP"], prefix="HIP", ra="RAICRS", dec="DEICRS"))
print(catalogs.lookup("M31").name)            # NGC0224, from OpenNGC
print(catalogs.lookup("Andromeda Galaxy").ra) # 10.684792...
print(catalogs.lookup("IC 11").name)          # NGC0281, which IC 11 duplicates
```

`add_openngc(path)` adds the extract with its column map; it is searched after every catalog
added with `add`, whatever the order of the calls, so a catalog of your own always wins. A
second call replaces the path. Its positions are OpenNGC's J2000 right ascension and
declination, with no motion, parallax or epoch.

## Side by side with AstroPy

The worked example is [`observing_list.byn`](../examples/observing_list.byn): five bright
stars read from a FITS table, then names looked up in that table and in the OpenNGC extract.
Its AstroPy counterpart reads the same table, and asks an online service for the rest:

```python
# AstroPy 8.0.2
from astropy.coordinates import SkyCoord
from astropy.table import Table

stars = Table.read("bright.fits")
print(stars["HIP", "Name", "RAdeg", "DEdeg"])
for name in ["Vega", "M57", "Ring Nebula", "m 13"]:
    where = SkyCoord.from_name(name)          # asks CDS Sesame over the network
    print(name, where.ra.degree, where.dec.degree)
vega = SkyCoord.from_name("Vega")
print(vega.separation(SkyCoord.from_name("Ring Nebula")).degree)
```

```python
# AstroBaryon
catalogs = Catalogs()
catalogs.add(Catalog("bright.fits", names=["Name", "HIP"], ra="RAdeg", dec="DEdeg"))
catalogs.add_openngc("openngc.tsv")
for name in ["Vega", "M57", "Ring Nebula", "m 13"]:
    where = SkyCoord.from_name(name, catalogs)  # reads the files, once, on this machine
    print(name, where.ra.degree, where.dec.degree)
vega = SkyCoord.from_name("Vega", catalogs)
print(vega.separation(SkyCoord.from_name("Ring Nebula", catalogs)).degree)
```

The frame and every star position match AstroPy's to the last bit. Sesame's positions for the
deep-sky objects come from other catalogues, so they differ from OpenNGC's by up to a few
arcseconds; the OpenNGC positions themselves are AstroPy's, as [Validation](#validation) shows.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.coordinates import SkyCoord, NameResolveError` | `from astrobaryon.coordinates import Catalog, Catalogs, NameResolveError` | None |
| `SkyCoord.from_name("M31")` | `SkyCoord.from_name("M31", catalogs)` | Offline, from catalogs the program adds; `SkyCoord.from_name("M31")` alone uses the settings file's catalogs |
| `SkyCoord.from_name("M31", frame="galactic")` | `SkyCoord.from_name("M31", catalogs, frame="galactic")` | None |
| Nothing to look a catalog row up with | `catalogs.lookup("M31")`, a `CatalogEntry` | The row's motion, parallax, distance, radial velocity and epoch too |
| `SkyCoord.from_name(name, parse=True)` | Not built | Names that are coordinates, such as `"J1234+5678"`, are not read |
| Sesame's choice of SIMBAD, NED and VizieR | `catalogs.add(catalog)` in the order to search, `add_openngc(path)` last | The program decides which catalogs answer, and in which order |
| `NameResolveError` | The same | Its message lists the catalog files searched, not the services |
| `astropy.utils.data` cache of answers | None needed | Every answer comes from the files; nothing is cached on disk |

## Validation

The build tests check the lookup against AstroPy 8.0.2's own reading of the same files:

- `tests/build/catalogs.rs` looks five stars up in CSV, TSV, ECSV, fixed-width text, Parquet
  and FITS files that AstroPy wrote (`tests/fixtures/catalogs/`), and expects the positions
  AstroPy's `Angle` reads from the sexagesimal text, bit for bit.
- `tests/build/openngc.rs` looks up every tenth row of the OpenNGC extract, 1,338 names, and
  expects each position AstroPy's `Angle` reads from the row's text, written by
  `tests/fixtures/openngc/generate.py`, bit for bit. AstroPy's hour angle is
  14.999999999999998 degrees, not 15, and the lookup multiplies by the same number; with 15,
  three rows in four were one bit off.
- `tests/fixtures/catalogs/cells.byn` reads 25 cells written in different ways, wrong ones among
  them, against AstroPy 8.0.3's `Angle`, bit for bit.

## Cost

A catalog's file is read on the first lookup that reaches it: the mapped columns, each in one
pass, and a dictionary of every name's key to its row, kept with the columns for as long as
the `Catalogs` value lives. Each later lookup costs one dictionary search for each catalog
searched.

Measured on one core of the build machine, release build: the first `from_name` in the OpenNGC
extract, 13,374 rows, takes 17 ms with the program's start, nearly all of it the file's read;
after it, `SkyCoord.from_name(name, catalogs, frame="galactic")` takes 4.7 µs, the search, the
coordinate and its transform together. `from_name(name)` with no catalogs pays the read every
call, as AstroPy pays a network request.

## Not built yet

`from_name(name, parse=True)` for names that are coordinates; VOTable files; catalogs in a
frame other than ICRS; and units in place of the unit strings, now that units are checked when
compiling (roadmap 4.2.3.1).

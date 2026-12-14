# Column maps for the big catalogs

[Star catalogs](catalogs.md) explains the lookup: a `Catalog` names the columns of a file, and
`SkyCoord.from_name(name, catalogs)` finds a name in it, offline. This page is the how-to that
goes with it: how to write the map for any catalog, then the map for each catalog astronomers
look names up in most, Hipparcos, Tycho-2, Gaia DR3, 2MASS, SDSS, the Yale Bright Star
Catalogue and OpenNGC, with where to download it. Baryon carries none of them but OpenNGC
([decision 0085](../decisions/0085-data-folder-outside-the-release.md)): you download the
catalog you want and point the map at your copy.

## Writing a map for any catalog

1. **Find the column names.** A CSV, TSV, ECSV, Parquet or FITS table names its columns in
   its header: open the file, or print its header with AstroPy's `Table.read(path).colnames`.
   A fixed-width text file from the CDS or VizieR has none; its `ReadMe` gives each column's
   bytes in a "Byte-by-byte Description" table instead.
2. **Pick the name columns.** List them in `names`, the one whose value should be the
   entry's own name first. A column of bare numbers, such as `HIP` or `HR`, takes a `prefix`,
   so `91262` is found as `HIP 91262`; only the first name column gets it. A column that holds
   several names in one cell takes a `separator`.
3. **Name the position columns** in `ra` and `dec`, with `ra_unit="hourangle"` when the right
   ascension is in hours. Numbers are read in that unit; text is read as sexagesimal,
   `18 36 56.3`, `18:36:56.3` or `18h36m56.3s`.
4. **Add what else the catalog has**, if you want it on the `CatalogEntry`: proper motions in
   mas/yr, the right ascension one multiplied by cos(dec); parallax in mas; distance in pc;
   radial velocity in km/s; and the positions' epoch, one Julian year for the whole file in
   `epoch` or a column in `epoch_column`. A column in other units needs converting first, as
   the [Yale Bright Star Catalogue](#the-yale-bright-star-catalogue) shows.
5. **Look one name up and check it** against the catalog's own row before relying on it.

The lookup takes every position as ICRS, the frame AstroPy's `from_name` gives. A catalog in
FK5 at J2000, such as the Yale Bright Star Catalogue, is within about 0.1 arcseconds of ICRS for
bright stars; one in an older frame, such as FK4 at B1950, is not converted.

Each map below can go in the [settings file](astrobaryon-settings.md) instead of code, under
`[coordinates.catalogs.<label>]`, with the same keywords
([Catalogs in the settings file](catalogs.md#catalogs-in-the-settings-file)).

## Hipparcos

The Hipparcos main catalogue, 118,218 stars, is
[I/239 at the CDS](https://cdsarc.cds.unistra.fr/viz-bin/cat/I/239), file `hip_main.dat`, and
can be downloaded from VizieR as a FITS or tab-separated table. Its licence, ESA's CC BY-NC 3.0
IGO, does not allow commercial use. Its CDS labels are `HIP` for the number, `RAdeg` and
`DEdeg` for the ICRS position in degrees at epoch J1991.25, `Plx` for the parallax in mas, and
`pmRA` and `pmDE` for the proper motions in mas/yr, the first multiplied by cos(dec):

```python
Catalog(
    "hip_main.fits",
    names=["HIP"],
    prefix="HIP",
    ra="RAdeg",
    dec="DEdeg",
    pm_ra_cosdec="pmRA",
    pm_dec="pmDE",
    parallax="Plx",
    epoch=1991.25,
)
```

A download can rename a column, VizieR's tables for one: use the names your file's header
shows. Hipparcos gives no proper names; add a small catalog of your own, such as the
[Yale Bright Star Catalogue's](#the-yale-bright-star-catalogue) names, before it.

## Tycho-2

Tycho-2, 2,539,913 stars, is [I/259 at the CDS](https://cdsarc.cds.unistra.fr/viz-bin/cat/I/259),
under the same ESA licence as Hipparcos. Its `tyc2.dat` comes as twenty files,
`tyc2.dat.00` to `tyc2.dat.19`; join them into one, `cat tyc2.dat.* > tyc2.dat`. The file is
fixed-width text with no header, so the map gives each column's bytes from the `ReadMe`'s
"Byte-by-byte Description", each counted from 0, one less than the `ReadMe`'s numbers:

```python
Catalog(
    "tyc2.dat",
    names=["TYC"],
    prefix="TYC",
    ra="RAmdeg",
    dec="DEmdeg",
    pm_ra_cosdec="pmRA",
    pm_dec="pmDE",
    epoch=2000.0,
    col_names=["TYC", "RAmdeg", "DEmdeg", "pmRA", "pmDE"],
    col_starts=[0, 15, 28, 41, 49],
    col_ends=[11, 26, 39, 47, 55],
)
```

- **Names are written as the file writes them**, the three parts of the Tycho number with their
  zeros: `TYC 0001 00008 1`. The usual form with hyphens, `TYC 1-8-1`, is not found.
- **To look a star up by its Hipparcos number**, add the same file a second time with the
  `HIP` column, bytes 143 to 148, as its only name column: `names=["HIP"]`, `prefix="HIP"`,
  `col_names` with `"HIP"` and `col_starts` and `col_ends` with `142` and `147`.
- **`RAmdeg` and `DEmdeg` are the mean position at J2000**, moved there by the proper motion.
  A star flagged `X` in byte 14 has none, and looking it up raises `ValueError`, "has no
  position". The observed Tycho-2 position, `RAdeg` and `DEdeg` at bytes
  153 to 164 and 166 to 177, is there for every star, at an epoch between 1990.8 and 1992.2 that
  differs from star to star.
- The joined file is about 526 MB; the first lookup reads only the mapped columns, once.

## Gaia DR3

Gaia DR3, 1.8 billion sources, is queried and downloaded from the
[Gaia archive](https://gea.esac.esa.int/archive/) as CSV or FITS: select the columns below from
`gaiadr3.gaia_source` for the region or the stars you need, rather than the whole catalogue. Its
columns are `source_id`, a 64-bit number; `designation`, `Gaia DR3 ` and the number; `ra` and
`dec`, ICRS in degrees at the epoch `ref_epoch`, a Julian year, 2016.0; `parallax` in mas;
`pmra`, which is multiplied by cos(dec), and `pmdec` in mas/yr; and `radial_velocity` in km/s:

```python
Catalog(
    "gaia_query.csv",
    names=["source_id"],
    prefix="Gaia DR3",
    ra="ra",
    dec="dec",
    pm_ra_cosdec="pmra",
    pm_dec="pmdec",
    parallax="parallax",
    radial_velocity="radial_velocity",
    epoch_column="ref_epoch",
)
```

A `source_id` keeps all its 19 digits as a name, so `Gaia DR3 4472832130942575872` is found
exactly. A source with no parallax or radial velocity gives `None` for it.

## 2MASS

The 2MASS Point Source Catalog, 470,992,970 sources, is searched and downloaded through
[IRSA](https://irsa.ipac.caltech.edu/Missions/2mass.html): save a region's sources as a CSV or
FITS table. Its columns are `designation`, the sexagesimal name without the `2MASS J` in front of
it, and `ra` and `dec`, ICRS in degrees:

```python
Catalog("2mass_region.csv", names=["designation"], prefix="2MASS J", ra="ra", dec="dec")
```

So `2MASS J18365633+3847012` finds the row whose `designation` is `18365633+3847012`. 2MASS has
no proper motions; its positions are at each source's observation date, between 1997 and 2001.

## SDSS

The Sloan Digital Sky Survey's photometric catalogue is queried with SQL in
[CasJobs](https://skyserver.sdss.org/CasJobs/), and the result saved as CSV: for example
`SELECT objID, ra, dec FROM PhotoPrimary WHERE ...` for the region you need. `objID` is the
object's 64-bit number, and `ra` and `dec` are in degrees:

```python
Catalog("sdss_query.csv", names=["objID"], ra="ra", dec="dec")
```

An object is looked up by its `objID`, every digit kept. Add a column of your own names to the
query's result, first in `names`, to look objects up by them.

## The Yale Bright Star Catalogue

The Bright Star Catalogue, 5th edition, 9,110 objects to about magnitude 6.5, is
[V/50 at the CDS](https://cdsarc.cds.unistra.fr/viz-bin/cat/V/50), file `catalog.dat`. Its
licence allows research use only. Its fixed-width file writes each coordinate across three
columns, hours, minutes and seconds, and its proper motions and parallaxes in arcseconds, so it
does not fit a map as it is. This program writes `bsc5.csv`, which does, reading each field at
the bytes the catalogue's `ReadMe` gives:

```python
"""Writes `bsc5.csv` from the Yale Bright Star Catalogue's `catalog.dat`: one column for each
coordinate, every name in one column, proper motions and parallaxes in milliarcseconds."""

from pathlib import Path


def field(line: str, first: int, last: int) -> str:
    """Bytes `first` to `last` of `line`, counted from 1 as the ReadMe counts them; a line
    stops after its last field that is not blank, so the bytes past its end are blank."""
    if len(line) < first:
        return ""
    return line[first - 1 : min(last, len(line))].strip()


def milli(text: str) -> Raises[str, ValueError]:
    """Arcseconds written as text, in milliarcseconds; empty stays empty."""
    if text == "":
        return ""
    return f"{float(text) * 1000.0}"


def main() -> Raises[None, OSError | ValueError]:
    rows = ["HR,names,RA,Dec,pmRA,pmDE,parallax"]
    for line in Path("catalog.dat").read_text().split("\n"):
        if field(line, 76, 77) == "":
            continue  # the end of the file, and the 14 entries with no position
        constellation = field(line, 12, 14)
        names = [f"HD {field(line, 26, 31)}"]
        if field(line, 8, 10) != "":
            names.append(f"{field(line, 8, 11)} {constellation}")
        if field(line, 5, 7) != "":
            names.append(f"{field(line, 5, 7)} {constellation}")
        ra = f"{field(line, 76, 77)} {field(line, 78, 79)} {field(line, 80, 83)}"
        sign = field(line, 84, 84)
        dec = f"{sign}{field(line, 85, 86)} {field(line, 87, 88)} {field(line, 89, 90)}"
        motion = f"{milli(field(line, 149, 154))},{milli(field(line, 155, 160))}"
        parallax = milli(field(line, 162, 166))
        hr = field(line, 1, 4)
        rows.append(f"{hr},{';'.join(names)},{ra},{dec},{motion},{parallax}")
    Path("bsc5.csv").write_text("\n".join(rows) + "\n")
```

It writes 9,096 stars, each named by its HD number, its Bayer letter and its Flamsteed number
where it has them: `HD 172167;Alp Lyr;3 Lyr` for Vega. The map:

```python
Catalog(
    "bsc5.csv",
    names=["HR", "names"],
    prefix="HR",
    separator=";",
    ra="RA",
    dec="Dec",
    ra_unit="hourangle",
    pm_ra_cosdec="pmRA",
    pm_dec="pmDE",
    parallax="parallax",
    epoch=2000.0,
)
```

`HR 7001`, `HD 172167`, `Alp Lyr` and `3 Lyr` then all find Vega. The catalogue writes Greek
letters as three letters, `Alp`, not SIMBAD's `alf`, and holds no proper names such as `Vega`.
Its positions are FK5 at J2000, read as ICRS.

## OpenNGC

[OpenNGC](https://github.com/mattiaverga/OpenNGC), the NGC, IC and Messier objects, is the one
catalog the repository carries, as `data/openngc/openngc.tsv`, with its map built in:
`catalogs.add_openngc(path)` adds it, searched after every other catalog, or `openngc = path`
in the settings file's `[coordinates]` section does. [The OpenNGC
extract](catalogs.md#the-openngc-extract) says what it holds.

## How these maps were checked

- **Tycho-2**: the map above, on the first 20,000 rows of `tyc2.dat`, finds `TYC 0001 00008 1`
  at the position and motion its row writes.
- **The Yale Bright Star Catalogue**: the program above, on the full `catalog.dat`, writes
  9,096 stars, and the map finds each of Vega's four names and Sirius's at the catalogue's
  positions.
- **Gaia DR3**: the map, on a CSV with the archive's column names, finds a source by its
  19-digit `source_id`.
- **Hipparcos, 2MASS and SDSS**: the maps use the column names the CDS `ReadMe`, the 2MASS
  column descriptions and the SDSS schema give; check them against your download's header.

None of these catalogs is in the repository's tests, since their licences do not allow them
there (CONTRIBUTING rule 6); the lookup itself is tested on files in every format in
`tests/build/catalogs.rs`.

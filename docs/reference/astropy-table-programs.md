# Three AstroPy table programs in Baryon

Three whole programs around tables, as astronomers write them with AstroPy, each beside its Baryon
version, which prints the same text. A test builds and runs every one, and the text comes from AstroPy
8.0.3. Each section ends with the lines that had to change and why, so a program of your own can be
moved the same way (roadmap 4.2.6.19).

Three changes hold for all of them. A program's statements go in `def main()`, whose return type names
the errors it can end with, `Raises[None, OSError | ValueError]`: the compiler says which are missing
([errors](errors.md)). The columns a program uses are the fields of a struct, so a wrong name or unit
is found before the program runs; `print(Table.info("vizier.vot").struct("Star"))` writes that struct
for you ([`Table.info`](astrobaryon-table.md#tableinfo)). And a new column makes a new frame, with
`assign`.

The files the programs read are made by
[`make_files.py`](../../crates/driver/tests/fixtures/astropy_table_programs/make_files.py).

## A catalog cleaned and matched

A table from VizieR: the stars without a magnitude or with a poor parallax leave it, the rest are
matched to Gaia's within an arcsecond, and each type of star gets its mean absolute magnitude.

With AstroPy:

```python
import astropy.units as u
import numpy as np
from astropy.coordinates import SkyCoord
from astropy.table import QTable

stars = QTable.read("vizier.vot")
gaia = QTable.read("gaia.fits")

good = ~np.isnan(np.ma.filled(stars["Vmag"].value, np.nan)) & (stars["Plx"] / stars["e_Plx"] > 5)
stars = stars[good & (np.ma.filled(stars["SpType"], "") != "")]
print(len(stars), "good stars")

here = SkyCoord(ra=stars["RAJ2000"], dec=stars["DEJ2000"])
there = SkyCoord(ra=gaia["ra"], dec=gaia["dec"])
index, apart, _ = here.match_to_catalog_sky(there)
close = apart < 1 * u.arcsec
print(close.sum(), "in Gaia, the farthest", f"{apart[close].arcsec.max():.3f} arcsec away")

stars["source_id"] = gaia["source_id"][index]
stars["pmra"] = gaia["pmra"][index]
stars["distance"] = stars["Plx"].to(u.pc, equivalencies=u.parallax())
stars = stars[close]
stars["absolute"] = stars["Vmag"].value - 5 * np.log10(stars["distance"].value / 10)
stars.sort("absolute")
for star in stars[:3]:
    print(star["source_id"], star["SpType"], f"{star['absolute']:.2f} {star['distance']:.1f}")

for group in stars.group_by("SpType").groups:
    print(group["SpType"][0], len(group), f"{group['absolute'].mean():.3f}")

stars["SpType", "distance", "pmra"].write("matched.ecsv", overwrite=True)
moving = QTable.read("matched.ecsv")["pmra"].mean()
print(f"{moving.to_value(u.arcsec / u.yr):.5f} arcsec / yr")
```

With Baryon:

```python
from math import isnan, log10

from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import Table
from astrobaryon.units import UnitConversionError


class Star(Struct):
    ra: Quantity[u.deg]
    dec: Quantity[u.deg]
    bright: Quantity[u.mag]
    kind: str | None
    parallax: Quantity[u.mas]
    error: Quantity[u.mas]


class Gaia(Struct):
    source_id: i64
    ra: Quantity[u.deg]
    dec: Quantity[u.deg]
    pmra: Quantity[u.mas / u.yr]


class Written(Struct):
    kind: str
    distance: Quantity[u.pc]
    pmra: Quantity[u.mas / u.yr]


def main() -> Raises[None, OSError | ValueError | IndexError | UnitConversionError]:
    every: DataFrame[Star] = Table.read("vizier.vot", columns={
        "ra": "RAJ2000", "dec": "DEJ2000", "bright": "Vmag", "kind": "SpType",
        "parallax": "Plx", "error": "e_Plx",
    })
    gaia: DataFrame[Gaia] = Table.read("gaia.fits")

    good = ~isnan(every.bright.value) & (every.parallax / every.error > 5.0)
    stars = every[good].dropna(subset=["kind"])
    print(len(stars), "good stars")

    here = SkyCoord(ra=stars.ra, dec=stars.dec)
    there = SkyCoord(ra=gaia.ra, dec=gaia.dec)
    index, angles, _ = here.match_to_catalog_sky(there)
    apart = (angles.deg * u.deg).to(u.arcsec)
    close = apart < 1.0 * u.arcsec
    print(close.sum(), "in Gaia, the farthest", f"{apart[close].value.max():.3f} arcsec away")

    distance = stars.parallax.to(u.pc, equivalencies=u.parallax())
    matched = stars.assign(
        source_id=gaia.source_id[index], pmra=gaia.pmra[index], distance=distance.copy(),
        absolute=stars.bright.value - 5.0 * log10(distance.value / 10.0),
    )[close].sort_values("absolute")
    for i in range(3):
        far = f"{matched.distance[i].value:.1f} pc"
        print(matched.source_id[i], matched.kind[i], f"{matched.absolute[i]:.2f}", far)

    for kind, group in matched.groupby("kind"):
        print(kind, len(group), f"{group.absolute.mean():.3f}")

    Table.write(matched[["kind", "distance", "pmra"]], "matched.ecsv", overwrite=True)
    again: DataFrame[Written] = Table.read("matched.ecsv")
    print(f"{again.pmra.mean().to_value(u.arcsec / u.yr):.5f} arcsec / yr")
```

Both print:

```text
19 good stars
14 in Gaia, the farthest 0.564 arcsec away
66000000000000024 A0V -1.93 149.5 pc
66000000000000002 A0V -1.54 145.6 pc
66000000000000021 B8V -1.14 137.4 pc
A0V 5 1.164
B8V 5 1.250
G2V 4 1.728
0.01990 arcsec / yr
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `stars["Vmag"]` | `stars.bright`, with `columns={"bright": "Vmag"}` | A field's name is a Baryon name, and need not be the catalog's |
| `np.ma.filled(stars["Vmag"].value, np.nan)` | `every.bright.value` | A missing number with a unit is NaN already |
| `np.ma.filled(stars["SpType"], "") != ""` | `.dropna(subset=["kind"])` | A missing text is `None` |
| `apart < 1 * u.arcsec` | `(angles.deg * u.deg).to(u.arcsec) < 1.0 * u.arcsec` | An `Angle` gives its degrees as numbers, which become a quantity |
| `stars["pmra"] = gaia["pmra"][index]` | `stars.assign(pmra=gaia.pmra[index])` | A new column makes a new frame |
| `stars.group_by("SpType").groups` | `matched.groupby("kind")` | pandas's name, and the key comes with each group |
| `for star in stars[:3]` | `for i in range(3)`, `matched.kind[i]` | A loop over rows, `itertuples`, needs a struct that lists all the columns |
| `f"{star['distance']:.1f}"` | `f"{star.distance.value:.1f} pc"` | A format is of a number |

## An observing log grouped by night

The log a telescope wrote as CSV: what each night was spent on, when it began and ended, and the
longest gap.

With AstroPy:

```python
import astropy.units as u
import numpy as np
from astropy.table import QTable
from astropy.time import Time

log = QTable.read("log.csv")
log["start"] = Time(log["date_obs"])
log["exptime"].unit = u.s
log["night"] = (log["start"].mjd - 0.5).astype(int)
log.sort("start")

for night in log.group_by("night").groups:
    first, last = night["start"].min(), night["start"].max()
    total = night["exptime"].sum()
    print(night["night"][0], len(night), first.iso, last.iso, f"{total.to_value(u.min):.1f} min")

for target in log.group_by("object").groups:
    print(target["object"][0], f"{target['exptime'].sum().value:.0f} s", target["airmass"].min())

end = log["start"] + log["exptime"]
gaps = (log["start"][1:] - end[:-1]).to_value(u.hour)
print(f"longest gap {gaps.max():.2f} h after {end[np.argmax(gaps)].isot}")

late = log[(log["start"] > Time("2024-03-02T12:00:00")) & (log["airmass"] < 1.5)]
print(len(late), "good exposures, the middle one at", late["start"].mean().iso)
late["start", "object", "exptime"].write("late.fits", overwrite=True)
print(QTable.read("late.fits", astropy_native=True)["start"].max() == late["start"].max())
```

With Baryon:

```python
from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Entry(Struct):
    date_obs: str
    object: str
    exptime: f64
    airmass: f64


class Exposure(Struct):
    start: Time
    object: str
    exptime: Quantity[u.s]


def main() -> Raises[None, OSError | ValueError]:
    entries: DataFrame[Entry] = DataFrame.read_csv("log.csv")
    start = Time(entries.date_obs)
    night = (start.mjd - 0.5).astype(i64)
    log = entries.assign(start=start, exptime=entries.exptime * u.s, night=night).sort_values("start")

    for day, group in log.groupby("night"):
        first, last = group.start.min(), group.start.max()
        total = group.exptime.sum()
        print(day, len(group), first.iso, last.iso, f"{total.to_value(u.min):.1f} min")

    for name, target in log.groupby("object"):
        print(name, f"{target.exptime.sum().value:.0f} s", target.airmass.min())

    end = log.start + log.exptime
    gaps = (log.start[1:] - end[:-1]).sec / 3600.0
    print(f"longest gap {gaps.max():.2f} h after {end[gaps.argmax()].isot}")

    late = log[(log.start > Time("2024-03-02T12:00:00")) & (log.airmass < 1.5)]
    print(len(late), "good exposures, the middle one at", late.start.mean().iso)
    Table.write(late[["start", "object", "exptime"]], "late.fits", overwrite=True)
    again: DataFrame[Exposure] = Table.read("late.fits")
    print(again.start.max() == late.start.max())
```

Both print:

```text
60370 6 2024-03-01 21:01:58.048 2024-03-02 04:00:30.792 17.5 min
60371 6 2024-03-02 21:47:54.185 2024-03-03 02:55:22.608 5.0 min
60372 6 2024-03-03 21:23:57.558 2024-03-04 03:30:11.415 8.0 min
M31 810 s 1.421
M45 480 s 1.32
Vega 540 s 1.609
longest gap 18.47 h after 2024-03-03T02:55:52.608
5 good exposures, the middle one at 2024-03-03 00:23:18.788
True
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `QTable.read("log.csv")` | `DataFrame.read_csv("log.csv")`, or `Table.read("log.csv")` | A CSV file has no units, so it is a plain frame until the program adds them |
| `log["exptime"].unit = u.s` | `exptime=entries.exptime * u.s` in `assign` | A column's unit is part of its type |
| `for night in log.group_by("night").groups` | `for day, group in log.groupby("night")` | pandas's name, and the key comes with each group. `log.groupby("night").agg(first=("start", "min"))` gives a frame with a row for each night instead |
| `astropy_native=True` | Not needed | `Table.read` reads a column of times when the field is a `Time` |

## A table kept in three formats

A table with times, positions, units, whole numbers and a flag, written to ECSV, FITS and VOTable and
read back.

With AstroPy:

```python
import astropy.units as u
import numpy as np
from astropy.coordinates import SkyCoord
from astropy.table import QTable
from astropy.time import Time

steps = np.arange(5.0)
shots = QTable({
    "name": ["a", "b", "c", "d", "e"],
    "seen": Time("2024-01-01T00:00:00", scale="tdb") + steps * u.hour,
    "place": SkyCoord(ra=(10 + steps) * u.deg, dec=(2 - steps) * u.deg),
    "flux": (1 + steps / 4) * u.mJy,
    "count": steps.astype("i4"),
    "good": steps > 1,
})
for path in ["shots.ecsv", "shots.fits", "shots.vot"]:
    if path == "shots.vot":
        # AstroPy refuses times and positions in a VOTable, so they go as numbers and texts.
        flat = shots["name", "flux", "count", "good"]
        flat["seen"] = shots["seen"].isot
        flat["ra"], flat["dec"] = shots["place"].ra, shots["place"].dec
        flat.write(path, format="votable", overwrite=True)
        back = QTable.read(path)
        back["seen"] = Time(back["seen"], scale="tdb")
        back["place"] = SkyCoord(ra=back["ra"], dec=back["dec"])
    else:
        shots.write(path, overwrite=True)
        back = QTable.read(path, astropy_native=True) if path == "shots.fits" else QTable.read(path)
    off = back["place"].separation(shots["place"]).deg.max()
    late = np.abs((back["seen"] - shots["seen"]).sec).max()
    print(path, back["seen"].scale, off < 1e-9, late < 1e-3, back["flux"].to(u.Jy).sum())
    print(back["count"][back["good"]].sum(), f"{float(back['place'][4].galactic.l.deg):.6f}")
```

With Baryon:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import Table
from astrobaryon.time import Time


class Shot(Struct):
    name: str
    seen: Time
    place: SkyCoord
    flux: Quantity[u.mJy]
    count: i32
    good: bool


def main() -> Raises[None, OSError | ValueError]:
    steps = Array.arange(5.0)
    shots: DataFrame[Shot] = DataFrame({
        "name": Array(["a", "b", "c", "d", "e"]),
        "seen": Time("2024-01-01T00:00:00", scale="tdb") + steps * u.hour,
        "place": SkyCoord(ra=(10.0 + steps) * u.deg, dec=(2.0 - steps) * u.deg),
        "flux": (1.0 + steps / 4.0) * u.mJy,
        "count": steps.astype(i32),
        "good": steps > 1.0,
    })
    for path in ["shots.ecsv", "shots.fits", "shots.vot"]:
        Table.write(shots, path, overwrite=True)
        back: DataFrame[Shot] = Table.read(path)
        off = back.place.separation(shots.place).deg.max()
        late = abs((back.seen - shots.seen).sec).max()
        print(path, back.seen.scale, off < 1e-9, late < 1e-3, back.flux.to(u.Jy).sum())
        print(back.count[back.good].sum(), f"{back.place[4].galactic.l.deg:.6f}")
```

Both print:

```text
shots.ecsv tdb True True 0.007500000000000001 Jy
9 125.614540
shots.fits tdb True True 0.007500000000000001 Jy
9 125.614540
shots.vot tdb True True 0.007500000000000001 Jy
9 125.614540
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| The branch for `shots.vot` | Not needed | `Table` keeps times and positions in a [VOTable](votable-files.md#times-and-positions) with the scale and the frame |
| `QTable({...})` | `shots: DataFrame[Shot] = DataFrame({...})` | The struct names the columns' types, and any of the three files must match it |
| `np.arange(5.0)` | `Array.arange(5.0)` | The functions NumPy has for arrays belong to `Array`, `math` and `stats` ([arrays](array-functions.md)) |

A time written to ECSV or VOTable as text keeps the milliseconds its `precision` of 3 asks for, in both
libraries; FITS keeps every bit.

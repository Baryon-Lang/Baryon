# AstroBaryon's settings file

[What works and what is coming](status.md#astronomy) says which parts of this page the compiler
builds into programs yet.

AstroBaryon, the astronomy library, needs a few paths that belong to the person running a
program rather than to the program: a newer Earth orientation table, and the star catalogs they
keep on disk. Each can be given in code, and the defaults can be given once in a settings file
instead, so every program on the machine finds them (the chief designer, 2026-12-08; roadmap
4.2.13.1). The file has AstroPy's form and, where AstroPy has the setting, AstroPy's section and
key names.

## Where the file is

The chief designer chose Baryon's own settings folder on card 142 (2026-12-09). The first of
these that applies:

1. The file the environment variable `BARYON_ASTROBARYON_CONFIG` names. It must exist; a path
   that names no file is an `OSError`. Set it per project or per job:
   `BARYON_ASTROBARYON_CONFIG=survey.cfg ./reduce`.
2. `astrobaryon.cfg` in `$XDG_CONFIG_HOME/baryon/`, when `XDG_CONFIG_HOME` is set.
3. `astrobaryon.cfg` in `~/.config/baryon/`.

With none of them, there is no settings file and every setting has its default. Linux and macOS
look in the same places.

## What it holds

INI text, as AstroPy's `astropy.cfg`: a section is a title in brackets, and a setting is
`key = value` below it. Lines starting with `#` or `;` are comments, as is the rest of a line
after ` #`; a value may be quoted, `"..."` or `'...'`, and a list is written with commas.

```ini
# AstroBaryon's settings
[utils.iers.iers]
iers_file = /data/iers/finals2000A.all
iers_degraded_accuracy = error

[coordinates]
openngc = /data/catalogs/openngc.csv
solar_system_ephemeris = /data/jpl/de440s.bsp

[coordinates.catalogs.hipparcos]
path = /data/catalogs/hip_main.fits
names = HIP
prefix = HIP
ra = RAICRS
dec = DEICRS
pm_ra_cosdec = pmRA
pm_dec = pmDE
parallax = Plx
epoch = 1991.25
```

| Section | Key | What it sets |
| --- | --- | --- |
| `[utils.iers.iers]` | `iers_file` | A `finals2000A` file to use instead of the table the release carries ([Earth orientation data](earth-orientation.md)) |
| `[utils.iers.iers]` | `iers_degraded_accuracy` | AstroPy's setting: `error`, the default, raises for a time past the table's end; `ignore` uses the table's end values; `warn` does too, with an `IERSDegradedAccuracyWarning` |
| `[coordinates]` | `openngc` | Where the OpenNGC catalog extract is, searched after every other catalog (roadmap 4.2.4.4) |
| `[coordinates]` | `solar_system_ephemeris` | A JPL ephemeris file every frame and `get_body` take the Earth and the bodies from, or `builtin`, the default, for ERFA's series ([JPL ephemeris files](jpl-ephemeris.md)) |
| `[coordinates.catalogs.<label>]` | The keywords of `Catalog` | One catalog, searched in the order the sections are written; the label is a name for people and is not used (decision 0080) |

A catalog section takes the keywords `Catalog` takes in code, with the same meanings: `path`,
`format`, `names`, `prefix`, `separator`, `ra`, `dec`, `ra_unit`, `dec_unit`, `pm_ra_cosdec`,
`pm_dec`, `parallax`, `distance`, `radial_velocity`, `epoch`, `epoch_column`, `hdu`,
`col_names`, `col_starts` and `col_ends`. `names`, `col_names`, `col_starts` and `col_ends` are
lists; `epoch` is a number and `hdu` a whole number. A key set to nothing, `prefix =`, is left at
its default. A relative path is taken from the folder the program runs in, as in code, so the
file should name paths in full.

## Code first, then the file

A setting given in code always wins, and then the file is not read at all:

- **Earth orientation.** `IERS_A.open()` and `IERS_A.read(path)` give a table that never looks at
  the file; `earth_orientation_table()` gives the one the file describes.
- **Catalogs.** A `Catalogs` value a program builds holds what it adds; the lookup with no
  catalogs given, `SkyCoord.from_name(name)`, reads the file's catalogs, then OpenNGC
  (decision 0080), and `Catalogs.from_config()` gives them to a program that keeps them
  ([Star catalogs](catalogs.md#catalogs-in-the-settings-file)).
- **Solar system ephemeris.** `get_body(..., ephemeris=)` names a file, or `"builtin"`, for one
  call. The frames have no such argument: every `GCRS`, `CIRS`, `ITRS` and `AltAz` frame reads
  the file's `solar_system_ephemeris` when it is made, as AstroPy's frames read the ephemeris
  `solar_system_ephemeris.set` chose, so a frame raises `ValueError` when the line names a file
  that cannot be read ([JPL ephemeris files](jpl-ephemeris.md)).

Nothing is kept between calls: each call that wants the file's settings reads it again, so
nothing in a program is global and two runs with different
`BARYON_ASTROBARYON_CONFIG` never see each other's settings. A program that uses its defaults in
a loop keeps the table or the catalogs it gets once.

## Errors

A file Baryon cannot read raises `OSError`. A file it can read but does not understand raises
`ValueError`, naming the file and the line, so a mistake is never passed over:

- a line that is not a section, a setting or a comment;
- a section Baryon does not read, such as AstroPy's `[astropy]`, or one written twice;
- a key its section does not have, such as AstroPy's `auto_download`, or one set twice;
- a value of the wrong kind, such as `hdu = first`, or an `iers_degraded_accuracy` other than
  `error`, `warn` and `ignore`.

```text
survey.cfg, line 2: [utils.iers.iers] has no setting `auto_download`; its settings are
iers_file, iers_degraded_accuracy
```

## Coming from AstroPy

| AstroPy | Baryon |
| --- | --- |
| `~/.astropy/config/astropy.cfg`, or under `$XDG_CONFIG_HOME/astropy/` | `~/.config/baryon/astrobaryon.cfg`, or under `$XDG_CONFIG_HOME/baryon/`, or the file `BARYON_ASTROBARYON_CONFIG` names |
| `astropy.utils.iers.conf.iers_degraded_accuracy = "warn"` in code | `table.iers_degraded_accuracy = "warn"` on the table |
| Unknown sections and keys are passed over | They are errors that name the line |
| No setting for a local IERS file | `iers_file` in `[utils.iers.iers]` |
| No catalogs; `SkyCoord.from_name` asks an online service | One `[coordinates.catalogs.<label>]` section per catalog |

# Moving from AstroPy

A guide for astronomers who know AstroPy and want to write the same programs with AstroBaryon,
Baryon's astronomy library. AstroBaryon keeps AstroPy's module, class, function and argument
names ([decision 0039](../decisions/0039-astrobaryon-keeps-astropy-names.md)), so most code
reads the same. This guide says where it does not.

The guide has five parts:

- **[Ten changes every AstroPy user meets](#ten-changes-every-astropy-user-meets)**, below: the
  differences that hold across the whole library. Read these first.
- **[One table per subpackage](#the-guide-by-subpackage)**: each reference page has a "For
  AstroPy users" section that sets the AstroPy call beside the AstroBaryon call and says how
  the result or behavior differs.
- **[Five programs in Baryon](astropy-programs.md)**: an observing plan, proper motions, a catalog
  match, a light curve and image cutouts as AstroPy's users write them, with every line that
  changes.
- **[Side-by-side programs](#side-by-side-programs)**: a task astronomers do with AstroPy, as an
  AstroPy program and as an AstroBaryon program that prints the same numbers.
- **[The coverage list](astropy-coverage.md)**: every public name of the AstroPy subpackages
  AstroBaryon has started, each marked mapped, not yet built with its roadmap row, or not
  provided with the reason. A test checks it against AstroPy's source, so no name goes
  unmentioned.

Each AstroBaryon roadmap row adds its own entries as it is built, and flags every way its
behavior differs from AstroPy's ([the AstroBaryon roadmap](../design/astrobaryon-roadmap.md)).

## Ten changes every AstroPy user meets

1. **Units are checked when the program is compiled.** A unit is part of a number's type,
   `Quantity[u.km]`, so adding metres to seconds is a compile error rather than a
   `UnitConversionError` at run time. Only a conversion with `equivalencies=`, such as
   `u.spectral()`, is checked when the program runs, and raises that error. A unit may be
   written as text, `u.Unit("km / s")`, when the text is in the program itself; one read while the
   program runs is not built yet
   ([Units](units.md), [AstroPy's units](astrobaryon-units.md#for-astropy-users)).
2. **The modules keep AstroPy's names under `astrobaryon`.** `from astrobaryon.coordinates import
   SkyCoord`, `from astrobaryon import units as u`; FITS files are the built-in `fits` module,
   `import fits` ([FITS tables](fits-tables.md#for-astropy-users)).
3. **There is no class inheritance.** Each AstroPy class is its own struct, so `isinstance` on a
   frame or a cosmology does not apply: every cosmology is one `FLRW` struct under AstroPy's
   constructor names, and the frames are a closed set that a program cannot add to
   ([Cosmology](astrobaryon-cosmology.md#for-astropy-users),
   [the coverage list](astropy-coverage.md) for each base class).
4. **A frame is made with its brackets**, `frame=ICRS()`, where AstroPy also takes the class,
   `frame=ICRS`. Beside angles that are not quantities it is named by text, with its attributes as
   keywords: `SkyCoord(ra, dec, unit="deg", frame="fk5", equinox="J1975")`
   ([Positions on the sky](sky-coordinates.md#for-astropy-users)). A frame holds no position of its
   own: `ICRS(ra=ra, dec=dec)` is a compile error that writes the `SkyCoord` line to use.
5. **Numbers need their unit or their format.** `SkyCoord(ra=10.68 * u.deg, dec=41.27 * u.deg)` or
   `SkyCoord(ra=10.68, dec=41.27, unit=u.deg)`; `Time(2460690.5, format="jd")`, as a bare number
   raises ([Positions on the sky](sky-coordinates.md#for-astropy-users),
   [Time](astrobaryon-time.md#for-astropy-users)).
6. **A list of numbers is an array only beside a unit.** `[10.0, 20.0] * u.deg` is one, as in
   AstroPy; `[1, 2] * 2` repeats the list, as in Python. `Time([...])`, `SkyCoord([...] * u.deg,
   ...)` and `Angle([...], u.deg)` hold many times, positions or angles, chosen as in AstroPy:
   `stars[2]`, `stars[1:5]`, `stars[mask]` ([Many positions on the sky](sky-coordinate-arrays.md),
   [Many times at once](astrobaryon-time.md#many-times-at-once)).
7. **Distances are held in parsecs.** A `SkyCoord`'s distance is kept and printed in parsecs
   ([What they print](printing-sky-values.md)),
   and an `ITRS` position's `x`, `y` and `z` are parsecs that stop the program for a direction
   with no distance ([Positions on the sky](sky-coordinates.md#for-astropy-users)).
8. **Nothing is downloaded.** The Earth orientation table comes with the release or from the
   file the settings file names, and `SkyCoord.from_name` looks names up in the program's own
   catalogs ([Settings](astrobaryon-settings.md#coming-from-astropy),
   [Star catalogs](catalogs.md#for-astropy-users)).
9. **Warnings have AstroPy's text, but flat categories.** `erfa`, AstroBaryon and
   Photutils-Baryon warn where theirs do, with their words. There is no `AstropyWarning` to filter
   all of them at once, so name each category you mean, `AstropyUserWarning` for most
   ([Warnings of the libraries](warnings.md#warnings-of-the-libraries)). A few cases raise where
   AstroPy warns, as when an integral misses its tolerance or a FITS checksum does not match
   ([Checksums](fits-compressed.md#checksums)).
10. **Some calls take a different shape until the language grows.** A bound method cannot be
    passed, so `z_at_value(cosmo.age, ...)` is `cosmo.z_at_value("age", ...)`; a built-in cosmology
    is a function, `Planck18()`; a unit given as an argument is text, `unit="deg"`, but for the
    `to` and `to_value` of a quantity, an angle or an interval; and an error Baryon has no class
    for yet, such as `TypeError`, is a `ValueError` with AstroPy's message, while an error in one
    of the library's properties stops the program
    ([Cosmology](astrobaryon-cosmology.md#for-astropy-users),
    [Time](astrobaryon-time.md#for-astropy-users)).

One result differs on purpose. **A fit of very faint or very bright data finds the answer.** For a
spectrum near 1e-17 erg/s/cm², `TRFLSQFitter` and `DogBoxLSQFitter` of AstroPy give back the model
they were given and report success, unless `weights` bring the data near 1. AstroBaryon fits the
data in a unit of their own, so a comparison shows a difference there
([Very small and very large data](astrobaryon-fitting.md#very-small-and-very-large-data)).

## The guide by subpackage

| AstroPy subpackage | AstroBaryon | The AstroPy user's table |
| --- | --- | --- |
| `astropy.units` | `astrobaryon.units` | [AstroPy's units](astrobaryon-units.md#for-astropy-users) |
| `astropy.constants` | `astrobaryon.constants` | [AstroPy's constants](astrobaryon-constants.md#for-astropy-users) |
| `astropy.time` | `astrobaryon.time` | [Time](astrobaryon-time.md#for-astropy-users) |
| `astropy.coordinates`: angles and places | `astrobaryon.coordinates` | [Angles and places on Earth](angles-and-locations.md#for-astropy-users) |
| `astropy.coordinates`: positions and frames | `astrobaryon.coordinates` | [Positions on the sky](sky-coordinates.md#for-astropy-users) |
| `astropy.coordinates`: `match_coordinates_sky`, `search_around_sky` | The same, and the methods of `SkyCoord` | [Matching catalogs](sky-matching.md#for-astropy-users) |
| `astropy.coordinates`: functions of angles and points, `get_constellation`, `match_coordinates_3d` | The same | [Angles and points on the sky](sky-functions.md#for-astropy-users) |
| `astropy.coordinates`: `LSRK`, `LSRD`, `LSR`, `GalacticLSR` | The same | [Standards of rest](sky-frames.md#at-rest-among-the-stars) |
| `astropy.coordinates`: velocities in another frame, `radial_velocity_correction` | The same | [Velocities of stars](sky-velocities.md#for-astropy-users) |
| `astropy.coordinates`: `SkyOffsetFrame`, `spherical_offsets_to`, `directional_offset_by` | The same | [Offsets from a target](sky-offsets.md#for-astropy-users) |
| `astropy.coordinates`: `HADec`, `SkyCoord(az=..., alt=..., frame=AltAz(...))` | The same | [Hour angles and pointing directions](sky-pointing.md#for-astropy-users) |
| `astropy.coordinates`: `TETE`, `TEME`, `earth_location`, `SkyCoord(x=..., y=..., z=..., frame=TEME(...))` | The same | [Apparent places and satellites](sky-of-date.md#for-astropy-users) |
| `astropy.coordinates`: `Distance`, `concatenate` | The same | [Distances](angles-and-locations.md#distances), [Joining positions](sky-coordinate-arrays.md#joining-positions) |
| `astropy.coordinates.erfa_astrom` | `astrobaryon.coordinates.erfa_astrom`, given to `transform_to` and not set for a block | [Faster transforms at many times](sky-interpolation.md#for-astropy-users) |
| `astropy.coordinates`: `solar_system_ephemeris` | The settings file, and `get_body`'s `ephemeris=` | [JPL ephemeris files](jpl-ephemeris.md#for-astropy-users) |
| `astropy.coordinates`: names | `astrobaryon.coordinates` | [Star catalogs](catalogs.md#for-astropy-users) |
| `astropy.cosmology` | `astrobaryon.cosmology` | [Cosmology](astrobaryon-cosmology.md#for-astropy-users) |
| `astropy.io.fits`: tables | `fits` | [FITS tables](fits-tables.md#for-astropy-users) |
| `astropy.io.fits`: `open`, `HDUList` | `fits`; one type `fits.HDU` for every kind of HDU | [Opening a file](data-files.md#opening-a-file) |
| `astropy.io.fits`: `PrimaryHDU`, `ImageHDU`, `BinTableHDU`, `hdul.append`, `hdul.writeto` | `fits`, a table made of a `DataFrame` | [Writing a file of several HDUs](data-files.md#writing-a-file-of-several-hdus) |
| `astropy.io.fits`: `fits.open(name, mode="update")` | `fits` | [Changing a FITS file in place](fits-updates.md) |
| `astropy.io.fits`: `FITSDiff`, `HDUDiff`, `HeaderDiff`, `printdiff` | `fits` | [Comparing FITS files](fits-compare.md) |
| `astropy.io.fits`: `GroupsHDU`, `GroupData`, `Group` | `fits` | [Random groups in FITS files](fits-groups.md) |
| `astropy.io.fits`: `StreamingHDU` | `fits` | [Writing an image piece by piece](data-files.md#writing-an-image-piece-by-piece) |
| `astropy.io.fits`: `Column`, `ColDefs`, `BinTableHDU.from_columns`, `hdu.columns` | `fits` | [Tables made of columns](fits-tables.md#tables-made-of-columns) |
| `astropy.io.fits`: `TableHDU.from_columns` | `fits` | [Making an ASCII table](fits-tables.md#making-an-ascii-table) |
| `astropy.io.fits`: `tabledump`, `tableload` | `fits` | [A table as text files to edit](fits-tables.md#a-table-as-text-files-to-edit) |
| `astropy.io.fits`: `getval`, `setval`, `delval`, `info` | `fits` | [Changing and listing a file](data-files.md#changing-and-listing-a-file) |
| `astropy.io.fits`: headers | `fits` | [FITS headers](fits-headers.md#differences-from-astropy) |
| `astropy.table` | `astrobaryon.table` and `DataFrame` | [Tables with units](astrobaryon-table.md#for-astropy-users) |
| `astropy.stats` | `astrobaryon.stats` | [Statistics](astrobaryon-stats.md#for-astropy-users), [Bayesian blocks](astrobaryon-blocks.md#for-astropy-users), [model choice, exposure and clustering](astrobaryon-stats-models.md#what-differs-from-astropy) |
| `astropy.convolution` | `astrobaryon.convolution` | [Convolution](astrobaryon-convolution.md#for-astropy-users) |
| `astropy.modeling` | `astrobaryon.modeling` | [Models](astrobaryon-modeling.md#for-astropy-users) |
| `astropy.wcs` | `astrobaryon.wcs` | [World coordinates](astrobaryon-wcs.md#for-astropy-users) |
| `astropy.visualization` | `astrobaryon.visualization` | [Stretches, colour images and histograms](astrobaryon-visualization.md#for-astropy-users) |
| `astropy.visualization.wcsaxes` | `astrobaryon.visualization.wcsaxes` | [Sky axes](astrobaryon-sky-axes.md#for-astropy-users) |
| `astropy.timeseries` | `astrobaryon.timeseries` | [Time series](astrobaryon-timeseries.md#for-astropy-users), [Lomb-Scargle](astrobaryon-lombscargle.md#for-astropy-users), [Box least squares](astrobaryon-bls.md#for-astropy-users) |
| `astropy.nddata` | `astrobaryon.nddata` | [Cutouts, CCD images and their arithmetic](astrobaryon-nddata.md#for-astropy-users) |
| `astropy.utils.iers` | `astrobaryon.utils.iers` | [Earth orientation data](earth-orientation.md#coming-from-astropy), [Settings](astrobaryon-settings.md#coming-from-astropy) |
| `erfa` | `erfa` | [ERFA](erfa.md#for-astropy-users) |

## Side-by-side programs

[Five AstroPy programs in Baryon](astropy-programs.md) are the place to begin. Each of these
sections also sets an AstroPy program beside the AstroBaryon program that prints the same numbers:

- [Angles and places on Earth](angles-and-locations.md#side-by-side-with-astropy)
- [Positions on the sky](sky-coordinates.md#side-by-side-with-astropy)
- [Star catalogs](catalogs.md#side-by-side-with-astropy)
- [Cosmology](astrobaryon-cosmology.md#side-by-side-with-astropy)
- [Statistics](astrobaryon-stats.md#side-by-side-with-astropy)
- [Bayesian blocks](astrobaryon-blocks.md#side-by-side-with-astropy)

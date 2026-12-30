# Matching catalogs

`found.match_to_catalog_sky(catalog)` finds, for each position of `found`, the nearest position
of the `SkyCoord` array `catalog`, as AstroPy's does; `catalog.search_around_sky(found, limit)`
finds every pair of a position of `found` and one of `catalog` at most `limit` apart. Both put
`found` into the catalog's frame first. The worked example is
[`cross_match.byn`](../examples/cross_match.byn):

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord


def main() -> Raises[None, ValueError | IndexError]:
    catalog = SkyCoord(
        ra=[83.8221, 83.8186, 83.8259, 83.8105, 83.8330, 83.8015] * u.deg,
        dec=[-5.3911, -5.3897, -5.3870, -5.3950, -5.3920, -5.3840] * u.deg,
    )
    found = SkyCoord(
        l=[209.01374, 209.01080, 209.01200, 209.01980, 209.00500] * u.deg,
        b=[-19.38160, -19.38400, -19.37640, -19.37225, -19.39000] * u.deg,
        frame="galactic",
    )
    idx, d2d, d3d = found.match_to_catalog_sky(catalog)
    arcsec = d2d.degree * 3600.0
    for i in range(idx.shape[0]):
        matched = "matched" if arcsec[i] < 1.5 else "no match"
        print(i, idx[i], arcsec[i], matched)
    near, star, apart, length = catalog.search_around_sky(found, 10.0 * u.arcsec)
    for k in range(near.shape[0]):
        print("pair", near[k], star[k], apart.degree[k] * 3600.0)
```

The same program in AstroPy 8.0.3, with `astropy` for `astrobaryon`, plain lists for the
arrays, `len(idx)` for `idx.shape[0]` and no `main()`, prints the same lines, digit for digit:

```text
0 0 0.06701116235373916 matched
1 1 0.2663449258909679 matched
2 2 1.0960179711826825 matched
3 4 0.21798830731073113 matched
4 3 26.834620609000307 no match
pair 0 0 0.06701116231849417
pair 1 1 0.2663449259016638
pair 2 2 1.0960179711882565
pair 3 4 0.21798830731251825
```

The angles of a pair differ in the last digits from the same pair's match because AstroPy
measures them in two ways, and AstroBaryon follows both: a match measures from the catalog
star to the source, put into the catalog's frame three times over as AstroPy's steps put it; a
search measures from the source, put into the catalog's frame once, to the star, put back
into the source's.

- **`match_to_catalog_sky(catalogcoord, nthneighbor=1)`** gives three arrays, one element per
  position: the index of its `nthneighbor`-th nearest catalog position, the angle to it as an
  `Angle`, and the distance to it in space as a `Quantity` of parsecs. `nthneighbor=2` matches
  a catalog against itself, as `catalog.match_to_catalog_sky(catalog, 2)`. One position,
  `SkyCoord[f64]`, gives one index, angle and distance.
- **`search_around_sky(searcharoundcoords, seplimit)`** gives four arrays, one element per
  pair: the index in `searcharoundcoords`, the index in this `SkyCoord`, the angle and the
  distance in space. `seplimit` is one angle, or an array of one per position of
  `searcharoundcoords`.
- **`match_coordinates_sky(matchcoord, catalogcoord, nthneighbor=1)`** and
  **`search_around_sky(coords1, coords2, seplimit)`**, from `astrobaryon.coordinates`, are
  AstroPy's functions of the same names, the methods with AstroPy's argument order.

`match_to_catalog_3d` and `search_around_3d` compare positions in space rather than directions:
[Matching in space](sky-functions.md#matching-in-space).

To join two tables on their positions, `join_skycoord` makes the column to join on:
[Joining on near positions](astrobaryon-table.md#joining-on-near-positions).

## How it matches

Each position becomes a unit vector, and SciPy's k-d tree, the [`spatial`](spatial.md) module's,
finds the nearest vectors: the straight line between two unit vectors grows with the angle
between them, so the nearest is the nearest on the sky. The tree is built as AstroPy builds
it, and the angle and the distance are measured as `separation` and AstroPy's `separation_3d`
measure them, so every index, angle and distance is AstroPy's.

Errors are AstroPy's, with its messages: `ValueError` for an empty catalog, "The catalog for
coordinate matching cannot be a scalar or length-0.", and for a NaN position, "Catalog
coordinates cannot contain NaN entries." or "Matching coordinates cannot contain NaN
entries."; NumPy's `ValueError` for an `nthneighbor` below 1; `IndexError`, "index 3 is out of
bounds for axis 0 with size 3", for a catalog with fewer than `nthneighbor` positions; and
Python's `zip()` message for a `seplimit` array of the wrong length.

## For AstroPy users

| AstroPy | AstroBaryon | Difference |
| --- | --- | --- |
| `idx, d2d, d3d = c.match_to_catalog_sky(catalog)` | The same | `d3d` is in parsecs, and NaN in each row where either side has no distance; the other rows keep theirs: AstroPy gives there the straight line between unit vectors, a dimensionless number, `2 * sin(d2d / 2)`, which a `Quantity` whose unit is fixed when the program is compiled cannot hold beside parsecs |
| `catalog.search_around_sky(c, 1 * u.arcsec)` | The same | `d3d` as above; with a limit per position, each position's pairs come in rising order of the catalog index, where AstroPy gives them in the order SciPy's search meets them |
| `match_coordinates_sky(c, catalog)`, `search_around_sky(c, catalog, limit)` | The same | As the methods |
| `storekdtree=` | Not taken | The tree is built for each call |

## Accuracy

The catalog matching test, [`sky_match.rs`](../../crates/driver/tests/build/sky_match.rs), runs a
program written by its fixture's
[`generate.py`](../../crates/driver/tests/fixtures/sky_match/generate.py): 300 positions matched
to a catalog of 500 in one frame, from the galactic frame, into FK5 at J1975 with and without
distances, into `GCRS` with distances and into `AltAz`, a catalog matched to itself, a catalog in
each of FK4, Supergalactic, the barycentric and geocentric true ecliptics, HCRS and
Galactocentric, one position matched to its first and third neighbours, searches with one limit and
a limit each, with and without distances, with distances missing from some rows, and across frames,
and every error. All 5,859 lines it prints are AstroPy 8.0.3's to the bit, but for the `d3d` of
positions without distances and the order of pairs within one position for a limit each, as the
table above says.

## Cost

Matching 1,000,000 positions to a catalog of 2,000,000 takes 0.8 s on 4 cores and 2.1 s on one,
against AstroPy's 4.2 s: the tree is [built on every core](spatial.md#cost), and then the queries
run, one position per iteration of a `prange` loop. Searching the same sets for pairs within 0.01° takes 0.8
s on 4 cores and 1.4 s on one, against AstroPy's 2.5 s. AstroPy searches two trees against each
other; AstroBaryon searches one tree for each position, neighbours one after another, so that the
parts of the tree they share are still in the processor's cache.

## Coming

- `search_around_sky` for one position, and a k-d tree kept between calls.
- Positions matched to a catalog in FK4 or FK4NoETerms with a different `obstime` for each
  position: the program stops and says so.

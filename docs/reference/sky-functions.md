# Angles and points on the sky

AstroPy's functions that work on angles and points without a frame, and the matching of positions
in space, all from `astrobaryon.coordinates`:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import (
    SkyCoord, angular_separation, cartesian_to_spherical, get_constellation, golden_spiral_grid,
    match_coordinates_3d, offset_by, position_angle, search_around_3d,
)


def main() -> Raises[None, ValueError | IndexError]:
    betelgeuse = SkyCoord(ra=88.7929 * u.deg, dec=7.4071 * u.deg, distance=168.0 * u.pc)
    stars = SkyCoord(
        ra=[78.6345, 81.2828, 83.0017, 84.0534] * u.deg,
        dec=[-8.2016, 6.3497, -0.2991, -1.2019] * u.deg,
        distance=[264.0, 77.0, 380.0, 606.0] * u.pc,
    )
    print(betelgeuse.get_constellation(), get_constellation(stars, short_name=True))

    apart = angular_separation(betelgeuse.ra, betelgeuse.dec, stars.ra, stars.dec)
    print(apart.to(u.deg))
    turn = position_angle(betelgeuse.ra, betelgeuse.dec, stars.ra, stars.dec)
    print(turn.degree)
    lon, lat = offset_by(88.7929 * u.deg, 7.4071 * u.deg, 90.0 * u.deg, 30.0 * u.arcmin)
    print(lon.degree, lat.degree)

    index, angle, length = match_coordinates_3d(betelgeuse, stars)
    print(index, angle.degree, length)
    near, star, _, space = search_around_3d(stars, stars, 0.25 * u.kpc)
    for k in range(near.shape[0]):
        if near[k] < star[k]:
            print("pair", near[k], star[k], space[k])

    distance, up, around = cartesian_to_spherical(3.0 * u.kpc, 4.0 * u.kpc, 12.0 * u.kpc)
    print(distance.to(u.kpc), up.degree, around.degree)
    grid = golden_spiral_grid(4)
    print(grid.lat.degree)
```

It prints

```text
Orion ['Ori' 'Ori' 'Ori' 'Ori']
[18.60591963  7.53046703  9.63034576  9.82188221] deg
[213.1704397  262.39015607 217.09608697 208.96381026]
89.29710729725376 7.406816378613217
1 7.530467027410382 92.21788263919062 pc
pair 0 1 190.5671362605905 pc
pair 0 2 126.24569410227708 pc
pair 2 3 226.29790088075208 pc
13.0 kpc 67.38013505195957 53.13010235415598
[ 48.59037789  14.47751219 -14.47751219 -48.59037789]
```

and the same calls print the same numbers in AstroPy 8.0.3.

## Between two points

- **`angular_separation(lon1, lat1, lon2, lat2)`** is the angle between two points, by Vincenty's
  formula, accurate for points that touch and for points on opposite sides of the sky.
- **`position_angle(lon1, lat1, lon2, lat2)`** is the direction from the first to the second, east
  of north, from 0 to 360°, as an `Angle`.
- **`offset_by(lon, lat, posang, distance)`** is the point `distance` away in the direction
  `posang`: its longitude, from 0 to 360°, and its latitude, as two `Angle`s.

Each takes its angles in one of three forms: quantities, in any unit of angle; a position's own
`Longitude` and `Latitude`, as `star.ra, star.dec` or `star.l, star.b`; or plain numbers, which
are radians, as in AstroPy. `angular_separation` gives a quantity in radians for the first two and
a plain number of radians for the third. Each form takes one point and one point, two arrays of
one length, or one first point and arrays for the rest, which run in parallel. `offset_by` always
takes `posang` and `distance` as quantities or plain numbers. These functions know no frame: two
`SkyCoord`s in different frames want `a.separation(b)` instead.

## Points in space

- **`cartesian_to_spherical(x, y, z)`** gives the distance, the latitude and the longitude, in that
  order, and **`spherical_to_cartesian(r, lat, lon)`** takes them in it. Both take lengths or plain
  numbers, one point or arrays.
- **`rotation_matrix(angle, axis="z")`** is the 3 by 3 matrix of a rotation about `"x"`, `"y"`,
  `"z"` or a direction of three numbers; a plain angle is in degrees. It turns the axes, so a
  vector multiplied by it goes the other way. **`is_rotation_or_reflection(matrix, atol=None)`**
  checks one.
- **`golden_spiral_grid(size)`** spreads `size` points evenly over the sphere, and
  **`uniform_spherical_random_surface(size=1, *, seed=None)`** draws them at random. Both give a
  **`UnitSphericalRepresentation`**, whose `lon` and `lat` go into `SkyCoord(grid.lon, grid.lat)`.

## Constellations

`position.get_constellation(short_name=False)`, or `get_constellation(position, short_name)`, names
the constellation a position is in: `"Orion"`, or `"Ori"` with `short_name=True`. An array of
positions gives an array of names. The position is put into the equinox of 1875, where the
boundaries of the International Astronomical Union run along lines of right ascension and
declination, and looked up in N. G. Roman's table of them, as AstroPy does. Names have AstroPy's
spelling, `"Boötes"` with its accent.

## Stokes parameters

A radio cube often has a plane for each Stokes parameter of the polarization, numbered as the FITS
standard does: 1 to 4 for I, Q, U and V, -1 to -4 for RR, LL, RL and LR, and -5 to -8 for XX, YY,
XY and YX. `StokesCoord` takes the numbers or the letters, one or a list:

```python
from astrobaryon.coordinates import StokesCoord


def main():
    planes = StokesCoord([1, 2, 3, 4])
    cube = Array.arange(8).reshape(4, 2)
    print(planes)
    print(planes.symbol, planes.value)
    print(cube[planes == "Q"])
    print(StokesCoord(-5).symbol)
```

```text
StokesCoord(['I', 'Q', 'U', 'V'])
['I', 'Q', 'U', 'V'] [1 2 3 4]
[[2 3]]
XX
```

`value` holds the numbers and `symbol` the letters, `"?"` for a number that stands for none.
`planes == "Q"` is a mask, `planes[1]` one parameter, and letters that are not known raise
`ValueError`. `StokesSymbol` holds letters and what they stand for.

## Matching in space

`match_coordinates_sky` and `search_around_sky` compare directions ([Matching
catalogs](sky-matching.md)). These compare points, so two stars in one direction at different
distances are far apart:

- **`found.match_to_catalog_3d(catalog, nthneighbor=1)`**, or `match_coordinates_3d(found,
  catalog)`, gives the index of the catalog position nearest in space, the angle to it and the
  distance to it in parsecs, for each position or for one.
- **`catalog.search_around_3d(found, distlimit)`**, or `search_around_3d(found, catalog,
  distlimit)`, gives every pair at most `distlimit` apart, as `search_around_sky` does.

Every position needs a distance; one without raises `ValueError`. The cost is that of
[matching on the sky](sky-matching.md#cost): one k-d tree of the catalog, then the queries in
parallel.

## For AstroPy users

| AstroPy | AstroBaryon |
| --- | --- |
| A quantity of length keeps its unit | Lengths come back in parsecs, the unit `SkyCoord` keeps distances in: `distance.to(u.kpc)` for another |
| `spherical_to_cartesian(1, 2 * u.deg, 3 * u.deg)`, a plain distance with quantities for angles | A length with quantities, or three plain numbers with the angles in radians |
| Any arrays that broadcast | One and one, arrays of one length, or one first point and arrays |
| `match_coordinates_3d` and `search_around_3d` of positions with no distances work on a sphere of radius 1 | `ValueError`: use `match_coordinates_sky` and `search_around_sky` |
| `match_coordinates_3d` keeps the k-d tree in the catalog, `storekdtree` | The tree is built on each call |
| `uniform_spherical_random_surface` draws from NumPy's global generator | It draws from Baryon's `Philox`, with a `seed` of its own, so the points differ |
| `StokesCoord([1.0, 2.0])`, and a parameter changed in place | Whole numbers, and a new `StokesCoord` |
| `StokesCoord(...).symbol` is an array of text, `StokesCoord([])` prints an error | A `str` or a `list[str]`, and `StokesCoord([])` |
| `custom_stokes_symbol_mapping` adds letters for a while | The FITS standard's twelve |
| `golden_spiral_grid(-1)` gives no points | `ValueError` |
| `rotation_matrix` of an array of angles | One angle |
| `get_icrs_coordinates(name)` asks Sesame over the network | It looks the name up offline, in the catalogs given or the settings file's, as [`SkyCoord.from_name`](sky-coordinates.md) does |

## How it is checked

The test in `crates/driver/tests/build/sky_functions.rs` runs a program written by
`crates/driver/tests/fixtures/sky_functions/generate.py`, whose 221 lines hold what AstroPy 8.0.3
gives for the same calls: pairs of points at random, a billionth of a degree apart, equal, opposite
and at the poles, one and many; points and rotations; the constellations of positions over the
whole sky; and matches in space within and across frames. Every number is AstroPy's to the bit.

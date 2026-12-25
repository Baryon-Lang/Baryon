# Representations of a point

AstroPy's representations hold a point in space by numbers of one kind: x, y and z, or two angles
and a distance, or a longitude, a latitude and a height above the Earth's ellipsoid. They know no
frame: a [`SkyCoord`](sky-coordinates.md) is a point in a frame, a representation is the point
alone. All come from `astrobaryon.coordinates`.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import (
    CartesianDifferential, CartesianRepresentation, CylindricalRepresentation, SkyCoord,
    SphericalRepresentation, WGS84GeodeticRepresentation,
)


def main() -> Raises[None, ValueError]:
    p = CartesianRepresentation(1.0 * u.kpc, 200.0 * u.pc, 3.0 * u.kpc)
    print(p.norm(), p.y)

    s = SphericalRepresentation.from_cartesian(p)
    print(s.lon.degree, s.lat.degree, s.distance)

    v = CartesianDifferential(100.0 * u.km / u.s, 0.0 * u.km / u.s, 0.0 * u.km / u.s)
    q = CartesianRepresentation(1.0 * u.km, 2.0 * u.km, 3.0 * u.km)
    print(q + v * (2.0 * u.s))

    stars = SkyCoord(ra=[10.0, 200.0] * u.deg, dec=[-30.0, 60.0] * u.deg, distance=[5.0, 7.0] * u.pc)
    around = CylindricalRepresentation.from_cartesian(stars.galactic.cartesian)
    print(around.rho)

    keck = WGS84GeodeticRepresentation(-155.4783 * u.deg, 19.8283 * u.deg, 4160.0 * u.m)
    print(keck.to_cartesian())
```

```text
3.1685959035509716 kpc 0.2 kpc
11.309932474020215 71.22532394572123 3.168595903550972 kpc
CartesianRepresentation(x=201.0 km, y=2.0 km, z=3.0 km)
[0.33264357 3.83644856] pc
CartesianRepresentation(x=-5464487.506875104 m, y=-2492810.2900319393 m, z=2151236.7209423725 m)
```

## The classes

| Class | Its parts | |
| --- | --- | --- |
| `CartesianRepresentation(x, y, z)` | `x`, `y`, `z`, and `xyz`, all three in one array | lengths, speeds or plain numbers |
| `SphericalRepresentation(lon, lat, distance)` | `lon`, `lat`, `distance` | the latitude from the equator |
| `PhysicsSphericalRepresentation(phi, theta, r)` | `phi`, `theta`, `r` | `theta` from the pole, 0° to 180° |
| `CylindricalRepresentation(rho, phi, z)` | `rho`, `phi`, `z` | `rho` from the third axis |
| `RadialRepresentation(distance)` | `distance` | no direction |
| `UnitSphericalRepresentation(lon, lat)` | `lon`, `lat` | a direction, or a point on a sphere of radius 1 |
| `WGS84GeodeticRepresentation(lon, lat, height)`, `GRS80GeodeticRepresentation`, `WGS72GeodeticRepresentation` | `lon`, `lat`, `height` | a place above one of the Earth's ellipsoids, in metres; `height` is 0 when left out |
| `CartesianDifferential(d_x, d_y, d_z)` | `d_x`, `d_y`, `d_z`, `d_xyz` | a change of place, or a velocity |
| `RadialDifferential(d_distance)` | `d_distance` | a change of distance, or a radial velocity |

Each holds one point, or many when its parts are arrays: `many[3]` is one of them and
`len(many)` says how many there are.

**Units.** A representation keeps the unit its first length was given in, which is part of its
type: a `CartesianRepresentation[f64, u.kpc]`. The other lengths are converted to it. A function
that takes any unit leaves it [open](units.md#a-class-or-function-that-leaves-its-unit-open):

```python
def height_over_plane[U: Unit](p: CartesianRepresentation[f64, U]) -> Quantity[f64, U]:
    return abs(p.z)
```

## From one to another

- **`to_cartesian()`** gives the point by x, y and z.
- **`Class.from_cartesian(p)`** makes any of them from x, y and z.
- **`Class.from_representation(p)`** makes a spherical, physics or cylindrical one, or a direction,
  straight from another of these.
- **`SkyCoord`** has `c.cartesian`, `c.spherical` and `c.cylindrical`, in its own frame and in
  parsecs. A direction without a distance has none of them and stops the program;
  `UnitSphericalRepresentation(c.ra, c.dec)` holds it.

## Calculating

- **`p + q`**, **`p - q`**, **`p * 2.0`**, **`p / 2.0`** and **`-p`** work as on vectors, whatever
  the class: two spherical points are added through x, y and z, and give a spherical one.
- **`p.norm()`** is the distance from the origin, **`p.dot(q)`** and **`p.cross(q)`** the products,
  in the product of the two units, and **`p.transform(matrix)`** turns a point by a 3 by 3 matrix.
- **`many.mean()`** and **`many.sum()`** are those of all points.
- **`p + v * t`**, a `CartesianRepresentation` and a `CartesianDifferential` times a time, or a
  radial pair, is the place after `t`. `v * t` must come out in the unit of `p`.
- **`concatenate_representations([a, b])`** joins the points of a list, all of them many.
- **`uniform_spherical_random_volume(size, max_radius, seed=)`** draws points at random, evenly through
  a ball, `uniform_spherical_random_volume(1000, 3.0 * u.kpc)`. The radius is 1, without a unit, when
  it is left out.

## For AstroPy users

| AstroPy | AstroBaryon |
| --- | --- |
| `p.represent_as(SphericalRepresentation)` | `SphericalRepresentation.from_cartesian(p)`, or `from_representation(p)` for one held by angles |
| `CartesianRepresentation(1 * u.kpc, 200 * u.pc, 3 * u.kpc)` keeps three units | All three in the first one's |
| `print(p)` shows `(1., 0.2, 3.) kpc` | `CartesianRepresentation(x=1.0 kpc, y=0.2 kpc, z=3.0 kpc)` |
| `p + q` of any two lengths, and `p + v * t` of any speed and time | Both in one unit: a kiloparsec point and a parsec one do not add, so build them, and write `v * t`, in the same unit |
| `differentials=`, a velocity inside a representation | Keep the `CartesianDifferential` beside it |
| `SphericalDifferential` and the other changes of angles | Not yet: convert to x, y and z |
| `c.cartesian` of a direction is on a sphere of radius 1, without a unit | The program stops: `UnitSphericalRepresentation(c.ra, c.dec).to_cartesian()` |
| `c.cartesian` in the unit the distance was given in | In parsecs, as [`SkyCoord`](sky-coordinates.md) keeps it: `c.cartesian.x.to(u.kpc)` |
| A geodetic height in the unit it was given in, `from_cartesian` of any length | In metres, both |
| `uniform_spherical_random_volume` draws from NumPy's global generator | It draws from Baryon's `Philox`, with a `seed` of its own, so the points differ |
| Arrays of any shape | Arrays of one dimension |
| `concatenate_representations` also of single points | Points in arrays |
| `CartesianRepresentation(m * u.pc)` of one array, and `unit=` | The three parts, `CartesianRepresentation(x * u.pc, y * u.pc, z * u.pc)` |
| `RepresentationMapping`, for frames of one's own | Not provided: Baryon has AstroPy's frames only |

## How it is checked

The first test in `crates/driver/tests/build/sky_representations.rs` compares 460 lines of numbers
with what AstroPy 8.0.3 gives, recorded by
`crates/driver/tests/fixtures/astrobaryon_representations/record.py`: every class to and from the
others, their sums, products and means, one point and many, and the three ellipsoids. The largest
difference is 1.3e-15 of the point's distance, a few of the last bits, and the test allows 1e-14.
The others run the errors and the program of this page.

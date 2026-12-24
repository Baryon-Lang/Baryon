# Velocities of stars

A `SkyCoord` made with a proper motion, a radial velocity or both carries them into other frames
(roadmap 4.2.18.14 and 4.2.18.17), and `radial_velocity_correction` gives what the
telescope's own motion adds to a velocity read from a spectrum. Names and numbers are AstroPy's.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import EarthLocation, FK4, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    barnard = SkyCoord(ra=269.4520769 * u.deg, dec=4.6933649 * u.deg, distance=1.8282 * u.pc,
                       pm_ra_cosdec=-801.551 * u.mas / u.yr, pm_dec=10362.394 * u.mas / u.yr,
                       radial_velocity=-110.11 * u.km / u.s, obstime=Time("J2016"))
    print(f"{barnard.galactic.pm_l_cosb:.4f}, {barnard.galactic.pm_b:.4f}")
    print(f"{barnard.transform_to(FK4()).pm_dec:.4f}")
    there = barnard.galactocentric
    print(f"{there.v_x:.4f}, {there.v_y:.4f}, {there.v_z:.4f}")
    site = EarthLocation.from_geodetic(-70.4045 * u.deg, -24.6272 * u.deg, 2635.0 * u.m)
    night = Time("2026-07-01 03:00:00")
    correction = barnard.radial_velocity_correction(obstime=night, location=site)
    print(f"{correction.to(u.km / u.s):.5f}")
```

```text
8886.6522 mas / yr, 5389.7222 mas / yr
10366.1736 mas / yr
-128.0020 km / s, 250.7378 km / s, 26.6962 km / s
-4.19334 km / s
```

## In another frame

- **`pm_ra_cosdec` and `pm_dec`, `pm_l_cosb` and `pm_b`, `radial_velocity`** read the velocity in
  the frame the position is in, one or many. It goes between ICRS, FK5, FK4 and FK4NoETerms,
  Galactic, Supergalactic, the barycentric ecliptics, offset frames, the [local standards of
  rest](sky-frames.md#at-rest-among-the-stars) and Galactocentric.
- **`v_x`, `v_y` and `v_z`** are the velocity along the axes of `Galactocentric`, in km/s, one or
  many: x from the Sun toward the Galaxy's centre, y along its rotation, z toward its north pole.
  They need the whole velocity: a distance, a proper motion and a radial velocity. AstroPy's Sun
  moves at 12.9, 245.6 and 7.78 km/s there, and so does this one.
- **Through FK4** the motion of the E-terms of aberration is taken from their exact derivative.
  AstroPy takes two positions a short time apart, which leaves up to 0.05 mas/yr and 4 m/s of
  rounding in its answer. The two agree to 4 parts in 10⁸ where AstroPy's step is set to its best.
- A frame of a time, such as `GCRS` or `AltAz`, or one centred on the Sun or the Earth has no
  velocities yet: reading one there stops the program with a message.

[`apply_space_motion`](sky-coordinates.md#moving-a-position) moves a position to another time by its
velocity.

## Correcting a radial velocity

The Earth carries a telescope around the Sun at 30 km/s and turns it at up to 0.5 km/s.
**`star.radial_velocity_correction(kind="barycentric", obstime=t, location=site)`** is what to add
to a velocity measured then and there to have it as seen from the solar system's barycentre, a
quantity in m/s.

- **`"barycentric"`** follows Wright and Eastman (2014), good to some cm/s: it includes the time
  dilation of the telescope's motion, the gravitational redshift there and, for a star with a
  distance and a velocity, the star's own motion since its `obstime`. To that accuracy the two
  velocities combine as `v + correction + v * correction / c`.
- **`"heliocentric"`** is the telescope's motion from the Sun along the line of sight, as older
  catalogs give it. Another `kind` is a `ValueError`.
- **One star at many times**, many stars at one time, and many stars each at its own `obstime`, when
  none is given, give an array, each value the one that star and time give alone.
- **`obstime`** is the coordinate's own when left out. **`location`** has to be given, as neither a
  `Time` nor a `SkyCoord` holds a place here. Without either it raises AstroPy's `ValueError`.
- It warns as AstroPy does, with `AstropyUserWarning`, of a star that moves but has no `obstime`,
  and of one that moves but has no distance, whose motion is left out.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `c.galactic.pm_l_cosb`, `c.fk4.radial_velocity`, `c.galactocentric.v_x` | The same | FK4's have no finite-difference noise; `v_x` of a position with only part of a velocity stops the program where AstroPy's transform raises `ConvertError` |
| `stars.galactic` where some stars have a proper motion and a NaN radial velocity | The same | Such a star keeps its proper motion, as it does alone; AstroPy gives NaN for all of it |
| `Galactocentric(galcen_v_sun=...)` | Not taken | The Sun's velocity is AstroPy's default |
| `SkyCoord(x=..., v_x=..., frame=Galactocentric())` | Without `v_x`, `v_y` and `v_z` | A position made from x, y and z has no velocity |
| `c.radial_velocity_correction("barycentric", obstime=t, location=site)` | The same | `location` is required; `c.velocity`, `c.proper_motion` and `c.differentials` are not built |

## Validation

`tests/build/sky_programs.rs` compares `tests/fixtures/sky_programs/velocities.byn` and
`light_curve.byn` with the same programs in AstroPy 8.0.3: velocities into and out of FK4 and
Galactocentric within 4 × 10⁻⁸ of each value, which is AstroPy's error, and corrections of both
kinds for six stars at five times within 2 × 10⁻¹⁵.

# Photutils' sky apertures

Sky apertures are Photutils-Baryon's port of the sky apertures of Photutils 3.1.1's
`photutils.aperture` (roadmap 4.7.6): apertures placed on the sky and carried to pixels through
an [`astrobaryon.wcs.WCS`](astrobaryon-wcs.md). The pixel apertures they become, and the
photometry that measures through them, are on [Photutils' aperture
photometry](photutils-aperture.md).


A sky aperture is placed at positions on the sky, [`SkyCoord`](sky-coordinates.md)s,
and sized in angles: `SkyCircularAperture(positions, r)`, `SkyCircularAnnulus(positions, r_in,
r_out)`, `SkyEllipticalAperture(positions, a, b, theta=0.0 * u.deg)`,
`SkyEllipticalAnnulus(positions, a_in, a_out, b_out, b_in=None, theta=0.0 * u.deg)`,
`SkyRectangularAperture(positions, w, h, theta=0.0 * u.deg)` and
`SkyRectangularAnnulus(positions, w_in, w_out, h_out, h_in=None, theta=0.0 * u.deg)`.
[`SkyPillAperture` and `SkyPillAnnulus`](photutils-pill-apertures.md#on-the-sky) are for trails.
`positions` is one `SkyCoord`, which may [hold many positions](sky-coordinate-arrays.md), or a
list of them. Sizes are angles, held in arcseconds, and
`theta` is a position angle, east of north, held in degrees. A list must be in one frame; another
raises `ValueError`. The positions are held as columns of numbers, one `SkyCoord` for all of them,
so making the aperture from a `SkyCoord` costs a copy of those columns: 100,000 circles take 1 ms,
and their `aperture_photometry` 180 ms on one core of a 2.3 GHz Xeon, where Photutils takes 290 ms.
Give many stars as one `SkyCoord` rather than a list, and as one aperture rather than one each.

`sky.to_pixel(wcs)` carries a sky aperture into an image through a
[world coordinate system](astrobaryon-wcs.md), and `aperture.to_sky(wcs)` carries any of the
six pixel shapes back. The positions go through the system one by one, distortion included,
from the system's frame or into it. The size and angle go through the system's Jacobian, its
local stretch and turn, at the first position only, so every position of one aperture shares
one shape, as in Photutils. A circle keeps its shape with its radius scaled by the mean pixel
scale; an ellipse or rectangle becomes the ellipse or rectangle that best matches its image; an
annulus carries its outer shape and keeps the inner one in proportion. A position angle given
in another frame than the system's, such as a Galactic angle through an ICRS system, is turned
by the angle between the two frames' norths. A circle or ring carried with `as_ellipse=True`,
`circle.to_sky(wcs, as_ellipse=True)` or `sky_circle.to_pixel(wcs, as_ellipse=True)`, becomes
instead its image under the Jacobian, an ellipse or elliptical ring whose axes are the
Jacobian's stretches along its principal axes. The result's type is a union of the circle's and
the ellipse's, as Photutils returns either; read it with `match`.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.wcs import WCS
from photutils.aperture import CircularAperture, SkyEllipticalAperture


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([512.5, 512.5])
    w.wcs.crval = Array([150.1163, 2.2055])
    w.wcs.cdelt = Array([-0.0002, 0.0002])
    star = SkyCoord(ra=150.12 * u.deg, dec=2.21 * u.deg)
    sky = SkyEllipticalAperture(star, 3.0 * u.arcsec, 1.5 * u.arcsec, theta=30.0 * u.deg)
    pixels = sky.to_pixel(w)
    x = pixels.positions[0, 0]
    y = pixels.positions[0, 1]
    print(f"({x:.3f}, {y:.3f}) a {pixels.a:.4f} b {pixels.b:.4f} theta {pixels.theta:.6f}")
    back = CircularAperture((x, y), 5.0).to_sky(w)
    print(f"r {back.r.value:.4f} arcsec, RA {back.positions[0].ra.degree:.6f}")
```

It prints what Photutils prints for the same system:

```text
(493.014, 534.000) a 4.1667 b 2.0833 theta 2.094393 rad
r 3.6000 arcsec, RA 150.120000
```

With 0.72 arcseconds a pixel, the 3 by 1.5 arcsecond ellipse is 4.17 by 2.08 pixels, and its
position angle of 30 degrees east of north is 120 degrees from the pixel `x` axis, as east is
to the left. A sky size that is not above zero, or an outer size not above its inner one,
raises Photutils' `ValueError`; so does a position the system cannot place, such as one on the
far side of a `SIN` projection, and a pixel outside the projection.

## Polygons on the sky

`SkyPolygonAperture(positions, vertex_offsets)` is a polygon of one shape at each position on
the sky, its corners `vertex_offsets` an `n` by 2 array of angles, `Array([[d_lon, d_lat],
...]) * u.arcsec`, each a spherical offset from the position: east along the great circle
through it, then north. The corners are held in arcseconds, anticlockwise, and checked as
`PolygonAperture` checks its corners. `n_vertices`, `perimeter` (arcseconds, in the offset
plane) and `vertices`, the corners on the sky about each position, describe it. A polygon
goes to pixels corner by corner, not through the Jacobian: `to_pixel` carries the corners
about the first position through the system and takes their pixel offsets from that
position's pixel as the shape at every position; `PolygonAperture.to_sky` does the reverse.
`aperture_photometry`, `AperturePhotometry` and `ApertureStats` take it with `wcs=` as they take
the other sky apertures.

`SkyPolygonAperture.from_vertices(vertices)` makes one from corners on the sky, a `list[SkyCoord]`
or a `SkyCoord` holding many, all in one frame. Its position is where the corners' offsets average
to, not the centroid of the area. `SkyPolygonAperture.from_regular_polygon(positions, n_vertices,
radius, *, theta=0.0 * u.deg)` makes regular ones, `radius` an angle, the first corner to the north,
turned `theta` toward the east. `to_polygon` of a `SkyCircularAperture`, a `SkyEllipticalAperture`
or a `SkyRectangularAperture` gives its polygon. `is_regular`, `outer_radius`, `inner_radius`,
`side_length`, `interior_angle`, `exterior_angle` and `theta` are [as in
pixels](photutils-polygon-apertures.md#its-measures), the lengths in arcseconds and `theta` a
position angle, from north toward east:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from photutils.aperture import SkyPolygonAperture


def main() -> Raises[None, ValueError]:
    star = SkyCoord(ra=150.1 * u.deg, dec=2.2 * u.deg)
    hexagon = SkyPolygonAperture.from_regular_polygon(star, 6, 1.5 * u.arcsec, theta=30.0 * u.deg)
    print(f"{hexagon.side_length:.3f} {hexagon.inner_radius:.3f} {hexagon.theta:.1f}")
    field = [
        SkyCoord(ra=150.0 * u.deg, dec=2.0 * u.deg), SkyCoord(ra=150.2 * u.deg, dec=2.0 * u.deg),
        SkyCoord(ra=150.2 * u.deg, dec=2.3 * u.deg), SkyCoord(ra=150.0 * u.deg, dec=2.3 * u.deg),
    ]
    detector = SkyPolygonAperture.from_vertices(field)
    middle = detector.positions[0]
    print(f"{middle.ra.degree:.4f} {middle.dec.degree:.4f} {detector.perimeter:.1f}")
```

It prints `1.500 arcsec 1.299 arcsec 30.0 deg`, then `150.1000 2.1500 3599.0 arcsec`.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `SkyCircularAperture(positions, r=1.5 * u.arcsec)` with `positions` one `SkyCoord` holding many | The same, or `positions` a `list[SkyCoord]` | `aperture.positions` is always one `SkyCoord` of many. A list must be in one frame |
| `sky[0]`, `sky[2:5]`, `sky[mask]`, `len(sky)` | The same | As for [pixel apertures](photutils-aperture.md#pixels-and-positions) |
| `sky.r`, `sky.a`, `sky.w` and the other sizes | The same, as a `Quantity` in arcseconds; `sky.theta` in degrees | Photutils keeps the unit given; convert with `.to(...)` |
| `sky.to_pixel(wcs)`, `aperture.to_sky(wcs)` | The same, with an [`astrobaryon.wcs.WCS`](astrobaryon-wcs.md) | The positions within 1e-11 degrees or 1e-8 pixels, sizes within 1e-8 of themselves and angles within 1e-6 degrees of Photutils', but for near-round shapes (see Validation) |
| `to_pixel(wcs, as_ellipse=True)`, `to_sky(wcs, as_ellipse=True)` on circles and rings | The same: a union of the circle's and the ellipse's type, read with `match` | `as_ellipse` is a keyword without a default; the angle of a nearly round image can differ, see Validation |
| `SkyPolygonAperture(positions, offsets)` | The same, `offsets` an `Array` times an angle unit | Offsets held in arcseconds |
| `sky_polygon.vertices` | The same, a list of corners per position | A list with one `SkyCoord` of the corners for each position, where Photutils gives one of two dimensions; reading it can raise `ValueError`, as a call can |
| `SkyPolygonAperture.from_vertices(vertices)`, `from_regular_polygon(positions, 6, 1.5 * u.arcsec, theta=30 * u.deg)` | The same, or `vertices` a `list[SkyCoord]` | None |

## Validation

`crates/driver/tests/build/sky_apertures.rs` checks the sky apertures against 40 random systems that
`tests/fixtures/sky_apertures/record.py` recorded with Photutils 3.1.1: `TAN` with a sheared matrix,
`SIN` in FK5, Galactic `TAN`, `ZEA` with unequal pixel sides and a turn, and `TAN` with a SIP
distortion. At three positions in each, `to_sky` of all six pixel shapes and `to_pixel` of all six
sky shapes, from ICRS positions in half the systems and Galactic ones in the other half, agree
within 1e-11 degrees on the sky (seen 4e-14), 1e-8 pixels (seen 6e-10, from the SIP iteration), 1e-8
of each size (seen 6e-10) and 1e-6 degrees of each angle (seen 3e-7), bounds the chief designer
approved (2026-12-20). They are not bit-exact because [`astrobaryon.wcs`](astrobaryon-wcs.md) is
written from the FITS papers rather than from wcslib, and Photutils finds sizes and angles from
differences over a pixel or an arcsecond, about 1e-4 degrees, which magnify the systems' last-bit
differences ten thousand times; angles of near-round shapes magnify them most.
The 1e-6 degrees hold where an aperture's two axes differ by more than 1%. Where they nearly match,
the angle can differ by more, up to 6.1e-6 degrees in 800 more systems, all past the bound with axes
within 0.7% of each other; an angle says little about such a shape. The tests also check
Photutils' eleven sky aperture error messages. With `wcs=`, `aperture_photometry`,
`AperturePhotometry` and `ApertureStats` measure an image through sky apertures in 20 of the systems
within 1e-8 of each sum, flux and area (seen 3e-10), with the sky centres and centroids within 1e-11
degrees. `SkyPolygonAperture` in 20 systems, pentagons and notched squares with corners in either
order, keeps Photutils' offsets and perimeter within 1e-9 arcseconds (seen 2e-10), its corners on
the sky within 1e-11 degrees, its pixels within 1e-8 (seen 4e-10) and its sums within 1e-8;
`PolygonAperture.to_sky` agrees as closely. With `as_ellipse=True`, circles and rings through all 40
systems keep their sizes within 1e-8 of Photutils' (seen 6e-10). The image of a circle is often
round to within a millionth, where its angle means nothing: the Jacobian's last-bit differences turn
it by up to a quarter of a degree. So the test checks how far the angle moves the ellipse's edge,
within 1e-8 of the major axis (seen 3e-10), and the angle itself, within 1e-6 degrees, only for
ellipses more than 1% from round. An angle 180 degrees from Photutils' is the same ellipse.

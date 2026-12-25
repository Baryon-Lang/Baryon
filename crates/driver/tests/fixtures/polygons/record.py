"""Record Photutils 3.1.1's ways to make a polygon aperture for the tests of
`photutils.aperture` (roadmap 4.7.29).

Usage: python3 -I record.py

Writes `polygons.txt`, one case a line, `kind | arguments | what Photutils gives`, every float
by `repr`:

- `vertices`: corners in the image as `x y` pairs, clockwise in odd cases; the position and the
  stored offsets of `PolygonAperture.from_vertices`;
- `regular`: `x y n radius theta`; the offsets of `from_regular_polygon`, `vertices`, then
  `outer_radius inner_radius side_length interior_angle exterior_angle theta`;
- `circle`, `ellipse`, `rectangle`: `x y`, the sizes and angle, and the corner count for the
  round ones; the offsets of `to_polygon`;
- `overlap`: `x y a b theta`; `area_overlap` of an ellipse with a 40 by 50 image, by each method
  of `METHODS`, then with every seventh pixel masked;
- `box`: `xmin xmax ymin ymax`; `BoundingBox.from_float`;
- `sky_vertices`: corners as `ra dec` pairs in degrees; the position, then the offsets in
  arcseconds;
- `sky_regular`: `ra dec n radius theta`, arcseconds and degrees; the offsets, then the six
  measures;
- `sky_circle`, `sky_ellipse`, `sky_rectangle`: `ra dec`, the sizes in arcseconds, the angle in
  degrees, and the corner count for the round ones; the offsets of `to_polygon`;
- `teeth`: `x y teeth width`; the exact weights of `to_mask` of the polygon of `comb`, whose sides
  cross one pixel many times.

It is recorded with Baryon's correctly rounded functions in place of the C library's:
`../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

from pathlib import Path

import numpy as np
import photutils
from astropy import units as u
from astropy.coordinates import SkyCoord
from photutils.aperture import (
    BoundingBox, CircularAperture, EllipticalAperture, PolygonAperture, RectangularAperture,
    SkyCircularAperture, SkyEllipticalAperture, SkyPolygonAperture, SkyRectangularAperture,
)

METHODS = [("exact", 5), ("center", 5), ("subpixel", 4)]
CASES = 12  # of each kind
# The teeth of each comb and how many pixels wide they are together: from a few in each column of
# pixels to 100 in one.
COMBS = [(3, 6.0), (8, 6.0), (8, 1.0), (20, 1.0), (50, 1.0), (100, 1.0)]


def floats(*values):
    """The floats of `values`, each in C order, by `repr`."""
    return " ".join(repr(float(v)) for value in values for v in np.ravel(value))


def measures(polygon, unit=None):
    """A regular polygon's six measures, lengths in `unit`."""
    lengths = [polygon.outer_radius, polygon.inner_radius, polygon.side_length]
    if unit is not None:
        lengths = [length.to_value(unit) for length in lengths]
    angles = [polygon.interior_angle, polygon.exterior_angle, polygon.theta]
    return lengths + [angle.to_value(u.deg) for angle in angles]


def star(rng, number, size):
    """The corners of a star-shaped polygon about the origin, clockwise in odd cases."""
    count = 3 + number
    turns = 2 * np.pi * np.arange(count) / count + rng.uniform(-0.2, 0.2, count)
    radii = size * rng.uniform(0.4, 1.0, count)
    corners = np.column_stack([radii * np.cos(turns), radii * np.sin(turns)])
    return corners[::-1] if number % 2 else corners


def comb(teeth, width):
    """A comb about the origin, its `teeth` pointing down and `width` wide together."""
    corners = [(-3.0 + width * k / (2 * teeth), 2.3 if k % 2 == 0 else -2.1)
               for k in range(2 * teeth)]
    return np.array(corners + [(3.0, 3.5), (-3.5, 3.5)])


def tooth_cases():
    """The lines of the kind `teeth`."""
    for teeth, width in COMBS:
        x, y = 10.37, 9.81
        mask = PolygonAperture((x, y), comb(teeth, width)).to_mask(method="exact")
        yield "teeth", floats(x, y, teeth, width), floats(mask.data)


def pixel_cases(rng, number):
    """The lines of the kinds in pixels."""
    x, y = (float(v) for v in rng.uniform(5, 45, 2))
    corners = star(rng, number, 12.0) + (x, y)
    drawn = PolygonAperture.from_vertices(corners)
    yield "vertices", floats(corners), floats(drawn.positions, drawn.vertex_offsets)
    n = 3 + number
    radius, turn = float(rng.uniform(1, 20)), float(rng.uniform(-7, 7))
    regular = PolygonAperture.from_regular_polygon((x, y), n, radius, theta=turn)
    yield ("regular", floats(x, y, n, radius, turn),
           floats(regular.vertex_offsets, regular.vertices, measures(regular)))
    a, b = float(rng.uniform(5, 12)), float(rng.uniform(1, 5))
    circle = CircularAperture((x, y), a).to_polygon(n_vertices=n)
    yield "circle", floats(x, y, a, n), floats(circle.vertex_offsets)
    ellipse = EllipticalAperture((x, y), a, b, theta=turn)
    yield ("ellipse", floats(x, y, a, b, turn, n),
           floats(ellipse.to_polygon(n_vertices=n).vertex_offsets))
    rectangle = RectangularAperture((x, y), a, b, theta=turn).to_polygon()
    yield "rectangle", floats(x, y, a, b, turn), floats(rectangle.vertex_offsets)
    data = np.zeros((40, 50))
    mask = np.arange(data.size).reshape(data.shape) % 7 == 0
    areas = [ellipse.area_overlap(data, mask=marked, method=method, subpixels=subpixels)
             for marked in (None, mask) for method, subpixels in METHODS]
    yield "overlap", floats(x, y, a, b, turn), floats(areas)
    low, high = np.sort(rng.uniform(-30, 30, (2, 2)), axis=0)
    if number == 0:
        low, high = np.array([0.5, -0.5]), np.array([1.5, 2.5])
    edges = [float(v) for v in (low[0], high[0], low[1], high[1])]
    box = BoundingBox.from_float(*edges)
    yield "box", floats(edges), floats(box.ixmin, box.ixmax, box.iymin, box.iymax)


def sky_cases(rng, number):
    """The lines of the kinds on the sky."""
    ra, dec = float(rng.uniform(0, 360)), float(rng.uniform(-80, 80))
    where = SkyCoord(ra * u.deg, dec * u.deg)
    shape = star(rng, number, 0.01)
    corners = SkyCoord((ra + shape[:, 0] / np.cos(np.radians(dec))) * u.deg,
                       (dec + shape[:, 1]) * u.deg)
    drawn = SkyPolygonAperture.from_vertices(corners)
    yield ("sky_vertices", floats(np.column_stack([corners.ra.deg, corners.dec.deg])),
           floats(drawn.positions.ra.deg, drawn.positions.dec.deg,
                  drawn.vertex_offsets.to_value(u.arcsec)))
    n = 3 + number
    radius, turn = float(rng.uniform(1, 20)), float(rng.uniform(-400, 400))
    regular = SkyPolygonAperture.from_regular_polygon(
        where, n, radius * u.arcsec, theta=turn * u.deg)
    yield ("sky_regular", floats(ra, dec, n, radius, turn),
           floats(regular.vertex_offsets.to_value(u.arcsec), measures(regular, u.arcsec)))
    a, b = float(rng.uniform(5, 12)), float(rng.uniform(1, 5))
    circle = SkyCircularAperture(where, a * u.arcsec).to_polygon(n_vertices=n)
    yield ("sky_circle", floats(ra, dec, a, n),
           floats(circle.vertex_offsets.to_value(u.arcsec)))
    ellipse = SkyEllipticalAperture(where, a * u.arcsec, b * u.arcsec, theta=turn * u.deg)
    yield ("sky_ellipse", floats(ra, dec, a, b, turn, n),
           floats(ellipse.to_polygon(n_vertices=n).vertex_offsets.to_value(u.arcsec)))
    rectangle = SkyRectangularAperture(where, a * u.arcsec, b * u.arcsec, theta=turn * u.deg)
    yield ("sky_rectangle", floats(ra, dec, a, b, turn),
           floats(rectangle.to_polygon().vertex_offsets.to_value(u.arcsec)))


def main():
    """Writes `polygons.txt`."""
    assert photutils.__version__ == "3.1.1", photutils.__version__
    rng = np.random.default_rng(20261229)
    lines = [" | ".join(case) for number in range(CASES)
             for cases in (pixel_cases, sky_cases) for case in cases(rng, number)]
    lines += [" | ".join(case) for case in tooth_cases()]
    text = "\n".join(lines) + "\n"
    (Path(__file__).parent / "polygons.txt").write_text(text, encoding="ascii")


if __name__ == "__main__":
    main()

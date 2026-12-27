"""Writes `shapes.txt`: the outlines and white boxes AstroPy and matplotlib give `shapes.byn`.

Run with AstroPy 8.0.3 and matplotlib 3.10.8:

    python record_shapes.py > shapes.txt

The first word of a line of an outline is its name, and its two numbers are pixels. A line `box`
has the left edge, top edge, width and height of a box in points from the page's top left.
"""

import warnings

import matplotlib

matplotlib.use("agg")
warnings.simplefilter("ignore")

import astropy.units as u  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
from astropy.coordinates import SkyCoord  # noqa: E402
from astropy.io import fits  # noqa: E402
from astropy.visualization.wcsaxes import (  # noqa: E402
    Quadrangle,
    SphericalCircle,
    add_beam,
    add_scalebar,
)
from astropy.wcs import WCS  # noqa: E402

plt.rcdefaults()
matplotlib.use("agg")
w = WCS(naxis=2)
w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
w.wcs.crval = [266.4, -28.9]
w.wcs.crpix = [150.5, 100.5]
w.wcs.cdelt = [-0.01, 0.01]
w.wcs.pc = [[0.966, -0.259], [0.259, 0.966]]
fig = plt.figure()
ax = fig.add_subplot(projection=w)
ax.imshow(np.zeros((200, 300)), origin="lower")


def show(name, patch):
    """Prints the pixels of the outline of `patch`."""
    for x, y in (patch.get_transform() - ax.transData).transform(patch.get_xy()):
        print(f"{name} {x:.12f} {y:.12f}")


fk5 = ax.get_transform("fk5")
show("fk5", SphericalCircle((266.4 * u.deg, -29.1 * u.deg), 9 * u.arcmin, 12, transform=fk5))
place = SkyCoord(l=0.1 * u.deg, b=-0.2 * u.deg, frame="galactic")
galactic = ax.get_transform("galactic")
show("galactic", SphericalCircle(place, 0.5 * u.deg, 9, transform=galactic))
world = ax.get_transform("world")
show("world", SphericalCircle((266 * u.deg, -29 * u.deg), 0.25 * u.deg, 5, transform=world))
icrs = ax.get_transform("icrs")
show("field", Quadrangle((266.0, -28.9) * u.deg, 0.3 * u.deg, 15 * u.arcmin, 4, transform=icrs))

add_beam(ax, major=0.3 * u.deg, minor=6 * u.arcmin, angle=30 * u.deg, frame=True)
header = fits.Header([("BMAJ", 0.2), ("BMIN", 0.1), ("BPA", 0.0)])
add_beam(ax, header, corner="top right", frame=True)
add_beam(ax, major=0.1, minor=0.1, angle=0.0, corner="right", frame=True, pad=1.0)
add_scalebar(ax, 0.5 * u.deg, label="30'", frame=True)
add_scalebar(ax, 0.3, "18 arcmin", "top", True, size_vertical=3.0, borderpad=2.0)
add_scalebar(ax, 0.2, corner="left", frame=True)
add_scalebar(ax, 0.2, "12", "top left", True, label_top=True)
fig.canvas.draw()
points = 72 / fig.dpi
for held in [artist for artist in ax.artists if hasattr(artist, "patch")]:
    box = held.patch.get_window_extent()
    top = 72 * fig.get_figheight() - box.y1 * points
    print(f"box {box.x0 * points:.4f} {top:.4f} {box.width * points:.4f} {box.height * points:.4f}")

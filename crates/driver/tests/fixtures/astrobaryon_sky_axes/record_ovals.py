"""Writes `ovals.txt`: the ticks and labels AstroPy gives the maps of `ovals.byn`.

Run with AstroPy 8.0.3 and matplotlib 3.10.8:

    python record_ovals.py > ovals.txt

A line `tick` has the map's name and the two ends of a tick, a line `label` the map's name, the
middle of a label and its text, all in points from the page's top left.
"""

import matplotlib

matplotlib.use("agg")

import astropy.units as u  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
from astropy.visualization.wcsaxes.frame import EllipticalFrame  # noqa: E402
from astropy.wcs import WCS  # noqa: E402

plt.rcdefaults()
matplotlib.use("agg")


def sky(kinds, columns, rows, step):
    """The system of a map of `columns` by `rows` pixels, `step` degrees each in its middle."""
    w = WCS(naxis=2)
    w.wcs.ctype = kinds
    w.wcs.crpix = [0.5 * (columns + 1.0), 0.5 * (rows + 1.0)]
    w.wcs.cdelt = [-step, step]
    w.wcs.cunit = ["deg", "deg"]
    return w


def show(name, ax):
    """Prints the ticks and the labels drawn on `ax`."""
    fig = ax.figure
    fig.canvas.draw()
    to_points = 72.0 / fig.dpi
    height = fig.bbox.height
    for coordinate in ax.coords:
        ticks = coordinate.ticks
        for line in ticks.get_visible_axes():
            for at, angle in zip(ticks.pixel[line], ticks.angle[line]):
                x, y = ax.transData.transform(at)
                x, y = x * to_points, (height - y) * to_points
                turn = np.radians(angle + 180.0)
                end = (x + 3.5 * np.cos(turn), y - 3.5 * np.sin(turn))
                print(f"tick {name} {x:.4f} {y:.4f} {end[0]:.4f} {end[1]:.4f}")
        labels = coordinate.ticklabels
        for line in labels.get_visible_axes():
            for k, text in enumerate(labels.text[line]):
                box = labels._get_bb(line, k, fig.canvas.get_renderer())
                if any(box.bounds == drawn.bounds for drawn in labels._axis_bboxes[line]):
                    x = 0.5 * (box.x0 + box.x1) * to_points
                    y = (height - 0.5 * (box.y0 + box.y1)) * to_points
                    text = text.replace("$\\mathregular{^h}$", "ʰ")
                    print(f"label {name} {x:.4f} {y:.4f} {text}")


def drawn(w, shape):
    """An empty image of `shape` on the oval axes of `w`."""
    ax = plt.figure().add_subplot(projection=w, frame_class=EllipticalFrame)
    ax.imshow(np.zeros(shape), origin="lower")
    return ax


show("galactic", drawn(sky(["GLON-MOL", "GLAT-MOL"], 360, 180, 0.9), (180, 360)))
turned = sky(["RA---AIT", "DEC--AIT"], 360, 180, 0.9)
turned.wcs.crval = [180.0, 0.0]
ax = drawn(turned, (180, 360))
ax.coords[0].set_ticks(spacing=45.0 * u.deg)
ax.coords[1].set_ticks(spacing=20.0 * u.deg)
show("radec", ax)
half = sky(["GLON-ZEA", "GLAT-ZEA"], 200, 200, 0.8)
half.wcs.crval = [30.0, 40.0]
show("half", drawn(half, (200, 200)))

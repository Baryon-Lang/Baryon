"""Writes `expected.txt`: the ticks, labels and grid lines AstroPy's `WCSAxes` gives the images
that `ticks.byn` also works out.

Run with AstroPy 8.0.3 and matplotlib 3.10.8:

    NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python record.py > expected.txt

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import warnings

import matplotlib

matplotlib.use("svg")
warnings.simplefilter("ignore")

import astropy.units as u  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
from astropy.wcs import WCS  # noqa: E402
from matplotlib.path import Path  # noqa: E402


def image(names, projection, size, reference, step, turn=0.0):
    """The system of an image of `size` pixels centred on `reference`, `step` degrees a pixel,
    turned by `turn` degrees."""
    w = WCS(naxis=2)
    w.wcs.ctype = [f"{name}-{projection}".replace("*", "-") for name in names]
    w.wcs.crval = reference
    w.wcs.crpix = [size[0] / 2 + 0.5, size[1] / 2 + 0.5]
    w.wcs.cdelt = [-step, step]
    c, s = np.cos(np.radians(turn)), np.sin(np.radians(turn))
    w.wcs.pc = [[c, -s], [s, c]]
    return w


def report(name, w, size, change=lambda ax: None):
    """Prints what AstroPy draws round and over one image."""
    fig = plt.figure()
    ax = fig.add_subplot(projection=w)
    ax.set_xlim(-0.5, size[0] - 0.5)
    ax.set_ylim(-0.5, size[1] - 0.5)
    # byplot has ticks below and at the left only: AstroPy chooses between those two.
    ax.coords.frame._spine_auto_position_order = "bl"
    change(ax)
    ax._update_tick_and_label_positions(keep_coord_range=True)
    print(f"== {name}")
    edges = {helper.get_ticklabel_position()[0]: helper for helper in ax.coords}
    print(edges["b"].get_axislabel(), edges["l"].get_axislabel())
    for edge in "bl":
        labels = edges[edge]._ticklabels
        labels.simplify_labels()
        for (x, y), text in zip(labels.data[edge], labels.text[edge]):
            for mark, plain in (("h", "ʰ"), ("m", "ᵐ"), ("s", "ˢ")):
                text = text.replace(f"$\\mathregular{{^{mark}}}$", plain)
            print(edge, float(x if edge == "b" else y), text)
    for helper in ax.coords:
        helper._update_grid_lines()
        for line in helper._grid_lines:
            print("line", *drawn(line, size))
    plt.close(fig)


def drawn(line, size):
    """How many pieces of the grid line `line` are drawn at the image, and the sum of the places
    they end at, one number that every point moves."""
    x, y = line.vertices.T
    inside = (x >= -0.5) & (x <= size[0] - 0.5) & (y >= -0.5) & (y <= size[1] - 0.5)
    near = inside.copy()
    near[1:] |= inside[:-1]
    near[:-1] |= inside[1:]
    count, total = 0, 0.0
    for k in range(1, len(x)):
        piece = abs(x[k] - x[k - 1]) + abs(y[k] - y[k - 1])
        shown = line.codes[k] == Path.LINETO and near[k] and near[k - 1]
        if shown and piece > 1e-6:  # not the rounding of the one point a pole is
            count += 1
            total += float(x[k]) + float(y[k])
    return count, total


ICRS = ("RA--", "DEC-")
galaxy = image(ICRS, "TAN", (300, 200), [202.47, 47.195], 0.2 / 3600)
report("small field", galaxy, (300, 200))
report("turned", image(ICRS, "TAN", (400, 400), [83.8, -5.4], 0.002, 30.0), (400, 400))
report("near the pole", image(ICRS, "TAN", (200, 200), [40.0, 89.7], 0.005), (200, 200))
report("across zero", image(ICRS, "SIN", (200, 100), [0.02, -10.0], 0.001), (200, 100))
report("tiny", image(ICRS, "TAN", (50, 50), [150.1, 2.2], 1e-6), (50, 50))
report("all sky", image(ICRS, "AIT", (360, 180), [0.0, 0.0], 1.0), (360, 180))
report("all sky plane", image(("GLON", "GLAT"), "CAR", (350, 170), [0.0, 0.0], 1.0), (350, 170))
report("galactic plane", image(("GLON", "GLAT"), "CAR", (400, 100), [30.0, 0.0], 0.01), (400, 100))
report("declination first", image(("DEC-", "RA--"), "TAN", (100, 100), [10.0, 50.0], 0.01),
       (100, 100))


def decimals(ax):
    """Decimal degrees with three digits, and a sign."""
    ax.coords[0].set_major_formatter("d.ddd")
    ax.coords[1].set_major_formatter("+d.ddd")


def fields(ax):
    """Tenths of a second, and arcminutes."""
    ax.coords[0].set_major_formatter("hh:mm:ss.s")
    ax.coords[1].set_major_formatter("dd:mm")


def counts(ax):
    """Three ticks and ten."""
    ax.coords[0].set_ticks(number=3)
    ax.coords[1].set_ticks(number=10)


def spacing_changed(ax):
    """Steps the formats set after them cannot write, which AstroPy changes with a warning."""
    ax.coords[0].set_ticks(spacing=10.0 * u.arcsec)
    ax.coords[0].set_major_formatter("dd:mm")
    ax.coords[1].set_ticks(spacing=14.0 * u.arcsec)
    ax.coords[1].set_major_formatter("m.m")


def arcs(ax):
    """Labels in arcseconds and arcminutes."""
    ax.coords[0].set_major_formatter("s")
    ax.coords[1].set_major_formatter("m.mm")


def spaced(ax):
    """A step for each."""
    ax.coords[0].set_ticks(spacing=1.0 * u.arcmin)
    ax.coords[1].set_ticks(spacing=12.0 * u.arcsec)


report("decimal labels", galaxy, (300, 200), decimals)
report("chosen fields", galaxy, (300, 200), fields)
report("chosen counts", galaxy, (300, 200), counts)
report("chosen steps", galaxy, (300, 200), spaced)
report("changed steps", galaxy, (300, 200), spacing_changed)
report("arcs", galaxy, (300, 200), arcs)

"""Writes `overlays.txt`: the ticks, labels and grid lines AstroPy's `get_coords_overlay` gives the
images that `overlays.byn` also works out.

Run with AstroPy 8.0.3 and matplotlib 3.11.2, and Baryon's correctly rounded functions in place of
the C library's (`../rounded/README.md`):

    python record_overlays.py > overlays.txt
"""

import contextlib
import io

with contextlib.redirect_stdout(io.StringIO()):
    from record import drawn, image, plt


def report(name, w, size, frame, change=lambda overlay: None):
    """Prints what AstroPy draws of the overlay of `frame` round and over one image."""
    fig = plt.figure()
    ax = fig.add_subplot(projection=w)
    ax.set_xlim(-0.5, size[0] - 0.5)
    ax.set_ylim(-0.5, size[1] - 0.5)
    overlay = ax.get_coords_overlay(frame)
    change(overlay)
    ax._update_tick_and_label_positions(keep_coord_range=True)
    print(f"== {name}")
    # An edge without a label has no name: `AxisLabels.draw` leaves it out.
    print(*(helper.get_axislabel() or helper._default_label if helper._ticklabels.text[edge] else ""
            for edge, helper in zip("tr", overlay)))
    for edge, helper in (("t", overlay[0]), ("r", overlay[1])):
        labels = helper._ticklabels
        labels.simplify_labels()
        for (x, y), text in zip(labels.data[edge], labels.text[edge]):
            for mark, plain in (("h", "ʰ"), ("m", "ᵐ"), ("s", "ˢ")):
                text = text.replace(f"$\\mathregular{{^{mark}}}$", plain)
            print(edge, float(x if edge == "t" else y), text)
    for helper in overlay:
        helper._update_grid_lines()
        for line in helper._grid_lines:
            print("line", *drawn(line, size))
    plt.close(fig)


def chosen(overlay):
    """Three longitudes in hours with a name, and decimal latitudes."""
    overlay[0].set_ticks(number=3)
    overlay[0].set_major_formatter("hh:mm:ss")
    overlay[0].set_axislabel("RA")
    overlay[1].set_major_formatter("d.dd")


ICRS = ("RA--", "DEC-")
PLANE = ("GLON", "GLAT")
field = image(ICRS, "TAN", (200, 100), [202.47, 47.2], 0.01)
report("galactic over a field", field, (200, 100), "galactic")
report("fk4 over a field", field, (200, 100), "fk4")
report("ecliptic over a turned field", image(ICRS, "TAN", (400, 400), [83.8, -5.4], 0.002, 30.0),
       (400, 400), "barycentricmeanecliptic")
report("icrs over the galactic plane", image(PLANE, "CAR", (400, 100), [30.0, 0.0], 0.01),
       (400, 100), "icrs")
report("icrs over the galactic plane, chosen",
       image(PLANE, "CAR", (400, 100), [30.0, 0.0], 0.01), (400, 100), "icrs", chosen)
report("supergalactic near the pole", image(ICRS, "TAN", (200, 200), [40.0, 89.7], 0.005),
       (200, 200), "supergalactic")
report("fk5 over the galactic pole", image(PLANE, "TAN", (100, 100), [0.0, 89.9], 0.05),
       (100, 100), "fk5")
report("ecliptic across zero", image(ICRS, "SIN", (200, 100), [0.02, -10.0], 0.001), (200, 100),
       "barycentricmeanecliptic")
report("icrs over itself", field, (200, 100), "icrs")
report("galactic over all the sky", image(ICRS, "AIT", (360, 180), [0.0, 0.0], 1.0), (360, 180),
       "galactic")

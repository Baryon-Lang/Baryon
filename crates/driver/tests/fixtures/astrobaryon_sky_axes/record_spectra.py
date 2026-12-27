"""Writes `spectra.txt`: the names, ticks and labels AstroPy gives the plots of `spectra.byn`.

Run with AstroPy 8.0.3 and matplotlib 3.10.8:

    python record_spectra.py > spectra.txt

It runs `spectra.byn` itself. AstroPy writes a unit in LaTeX, which is turned into plain text.
"""

import __future__
import pathlib
import re

import matplotlib

matplotlib.use("agg")

import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402

UNITS = {
    r"\mathring{A}": "Å", r"\mu m": "um", r"\frac{km}{s}": "km / s", r"\frac{m}{s}": "m / s",
    r"\frac{1}{m}": "1 / m",
}


def axes(wcs, frame_class=None):
    """AstroPy's `WCSAxes(wcs)`."""
    return plt.figure().add_subplot(projection=wcs, frame_class=frame_class)


def show(name, ax, x0, x1):
    """Prints the name and the ticks of `ax` from the pixel `x0` to `x1`."""
    ax.set_xlim(x0, x1)
    ax.set_ylim(-2.0, 3.0)
    ax.grid()
    ax.figure.canvas.draw()
    coordinate = ax.coords[0]
    label = coordinate.get_axislabel()
    found = re.search(r"\[\$\\mathrm\{(.*)\}\$\]", label)
    if found:
        label = label[:found.start()] + f"[{UNITS.get(found[1], found[1])}]"
    print(f"plot {name} {label}")
    labels = coordinate.ticklabels
    for place, text in zip(labels.data.get("b", []), labels.text.get("b", [])):
        print(f"b {place[0]:.9f} {text}")


here = pathlib.Path(__file__).parent
text = (here / "spectra.byn").read_text().replace("astrobaryon", "astropy")
text = text.replace("from astropy.visualization.wcsaxes import WCSAxes\n", "")
text = re.sub(r"-> Raises\[.*\]:", ":", text)
text = re.sub(r"\ndef show\(.*?(?=\ndef main)", "", text, flags=re.DOTALL)
names = {"Array": np.array, "WCSAxes": axes, "show": show}
code = compile(text + "\nmain()\n", "spectra.byn", "exec", __future__.annotations.compiler_flag)
exec(code, names)

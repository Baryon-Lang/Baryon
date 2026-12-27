"""Writes `steps.txt`, what AstroPy prints for the program `steps.byn` (roadmap 4.2.10.7).

    python steps.py  # AstroPy 8.0.3, NumPy 2
"""

import contextlib
import pathlib

here = pathlib.Path(__file__).parent
program = (here / "steps.byn").read_text().replace("astrobaryon", "astropy")
with (here / "steps.txt").open("w") as out, contextlib.redirect_stdout(out):
    exec(program + "\nmain()\n", {})

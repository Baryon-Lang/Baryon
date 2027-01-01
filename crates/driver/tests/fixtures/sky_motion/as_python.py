"""Writes `NAME.txt`, what AstroPy 8.0.3 prints for `NAME.byn` of this directory, which is run as
Python, with `astropy` for `astrobaryon`: `python as_python.py NAME`."""

import contextlib
import io
import pathlib
import re
import sys
import warnings

import numpy as np

warnings.simplefilter("ignore")
here = pathlib.Path(__file__).parent
name = sys.argv[1]
text = (here / f"{name}.byn").read_text()
text = text.replace("astrobaryon", "astropy").replace("error.message", "str(error)")
text = text.replace("except ValueError", "except (ValueError, NotImplementedError)")
text = re.sub(r"-> Raises\[.*\]:", ":", text)


def plainly(*values):
    """Prints `values` as Baryon does, each number as Python's shortest text for it."""
    print(*[float(value) if isinstance(value, np.floating) else value for value in values])


printed = io.StringIO()
with contextlib.redirect_stdout(printed):
    exec(compile(text + "\nmain()\n", name, "exec"), {"print": plainly, "Array": np.array})
(here / f"{name}.txt").write_text(printed.getvalue())

"""Writes `lookups.txt`, what AstroPy prints for `lookups.byn`.

    python lookups.py  # AstroPy 8.0.3, NumPy 2
"""

import __future__
import contextlib
import io
import pathlib
import re

import numpy as np


class Array:
    """Baryon's array constructors that the program uses."""

    def __new__(cls, values):
        """An array of `values`."""
        return np.array(values)

    @staticmethod
    def zeros(shape, dtype):
        """An array of zeros."""
        return np.zeros(shape, dtype)


here = pathlib.Path(__file__).parent
text = (here / "lookups.byn").read_text().replace("astrobaryon", "astropy")
text = re.sub(r"-> Raises\[.*\]:", ":", text)
printed = io.StringIO()
with contextlib.redirect_stdout(printed):
    code = compile(text + "\nmain()\n", "lookups.byn", "exec", __future__.annotations.compiler_flag)
    exec(code, {"Array": Array, "f32": np.float32})
(here / "lookups.txt").write_text(printed.getvalue())

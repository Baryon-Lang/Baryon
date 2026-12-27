"""Writes `near.txt`, what AstroPy 8.0.3 prints for `near.byn`.

Run as `python3 -I record.py` in this folder. The program is the same in both languages but for the
names replaced below; `Array` is NumPy's `array`.
"""

import contextlib
import io
from pathlib import Path

import numpy as np


class Array:
    """`Array(...)` and `Array.zeros(...)` as NumPy's."""

    zeros = staticmethod(np.zeros)

    def __new__(cls, values):
        return np.array(values)

    def __class_getitem__(cls, _):
        return np.ndarray


class Raises:
    """An annotation that says nothing in Python."""

    def __class_getitem__(cls, _):
        return None


here = Path(__file__).parent
source = (here / "near.byn").read_text().replace("astrobaryon", "astropy") + "\n\nmain()\n"
printed = io.StringIO()
with contextlib.redirect_stdout(printed):
    exec(source, {"Array": Array, "Raises": Raises, "f64": float})
(here / "near.txt").write_text(printed.getvalue())

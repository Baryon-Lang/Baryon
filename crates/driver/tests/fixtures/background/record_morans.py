"""Records what Photutils 3.2.0 prints for `morans.byn` (roadmap 4.7.78), whose every line is also
Python but for the changes `python_of` makes, into `morans.txt`.

    python3 -I record_morans.py

Run it with Photutils 3.2.0, AstroPy 8.0.3, NumPy 2.5.5 and SciPy 1.18.1, and with NumPy on
correctly rounded functions, as `../rounded/README.md` says.
"""

import contextlib
import io
import pathlib
import re

import photutils

HERE = pathlib.Path(__file__).resolve().parent

PREAMBLE = """
import numpy as np

f32 = np.float32
f64 = float


class Array:
    zeros = staticmethod(np.zeros)

    def __class_getitem__(cls, key):
        return cls
"""


def python_of(text):
    """The Baryon program `text` in Python."""
    text = text.replace("from random import default_rng", "from numpy.random import default_rng")
    text = re.sub(r" -> Raises\[.*\]:", ":", text)
    text = text.replace("from astrobaryon", "from astropy")
    text = text.replace("Final = ", "int = ")
    return PREAMBLE + text + "\n\nmain()\n"


def main():
    """Runs the program and keeps what it prints."""
    assert photutils.__version__ == "3.2.0", photutils.__version__
    printed = io.StringIO()
    with contextlib.redirect_stdout(printed):
        exec(python_of((HERE / "morans.byn").read_text()), {})  # noqa: S102
    (HERE / "morans.txt").write_text(printed.getvalue())


main()

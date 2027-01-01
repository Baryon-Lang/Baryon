"""Writes `prints.txt`: what Photutils 3.2.0 prints for the values `prints.byn` makes.

    python3 record.py > prints.txt

The program is turned into Python, run there, and its text changed only where Baryon's class has
other arguments: options it does not have are left out, a pair of numbers is a tuple, and a value
given as a whole number is a float.
"""

import contextlib
import io
import re
from pathlib import Path

# What stands for Baryon's own names in the Python program.
PROLOGUE = """
import numpy as np
from astropy.nddata import NDData
from photutils.psf import GriddedPSFModel as Gridded
int = np.int64
f64 = f32 = float

class Array:
    zeros, ones, arange = np.zeros, np.ones, np.arange
    def __new__(cls, values):
        return np.array(values)

def GriddedPSFModel(stack, places, oversampling):
    return Gridded(NDData(stack, meta={"grid_xypos": places, "oversampling": oversampling}))

def SourceGroups(x, y, groups):
    return SourceGrouper(10.0)(x, y, return_groups_object=True)
"""

# The options of Photutils' classes that Baryon's do not have, or do not keep once they are used.
LEFT_OUT = [
    r"n_threads=1", r"n_processes=1", r"progress_bar=\w+",
]
LEFT_OUT_LINES = ["mask", "coverage_mask", "n_threads", "n_processes", "progress_bar"]


def in_python(program):
    """The Baryon `program` as Python."""
    program = re.sub(r"-> Raises\[.*?\]:\n", ":\n", program, flags=re.S)
    program = re.sub(r"^( +\w+): Array\[.*?\] =", r"\1 =", program, flags=re.M)
    program = re.sub(r"Array\[\w+, \d\]", "object", program)
    program = program.replace("from astrobaryon", "from astropy")
    program = re.sub(r"    GriddedPSFModel, |GriddedPSFModel, ", "", program)
    return program.replace("SourceGrouper, SourceGroups", "SourceGrouper") + PROLOGUE + "\nmain()\n"


def in_baryon(text):
    """Photutils' `text` with the changes named at the top."""
    text = re.sub(r"^(%s): .*\n" % "|".join(LEFT_OUT_LINES), "", text, flags=re.M)
    for option in LEFT_OUT:
        text = re.sub(r", " + option, "", text)
    background = (
        r"(filter_threshold(?:=|: )None)\W+sigma_clip.*?bkg_rms_estimator.*?\)(?=\)?\]?$)"
    )
    text = re.sub(background, r"\1", text, flags=re.S | re.M)
    text = text.replace(", mask=None, coverage_mask=None", "")
    text = text.replace("mask_pad: 0\n", "mask_pad: 0.0\n")
    return re.sub(r"position(=|: )\(20, 20\)", r"position\1(20.0, 20.0)", text)


if __name__ == "__main__":
    program = Path(__file__).with_name("prints.byn").read_text()
    printed = io.StringIO()
    with contextlib.redirect_stdout(printed):
        exec(in_python(program), {})
    print(in_baryon(printed.getvalue()), end="")

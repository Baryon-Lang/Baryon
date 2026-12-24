"""Writes what ccdproc prints for the programs of this folder, and for those of the page
`docs/reference/ccd-reduction-guide.md`.

    python3 -I record.py [name ...]

Each `.byn` program is also a Python one but for the changes `python_of` makes. A program's output
is written beside it as a `.txt` file. For the page, the output of its Python versions is compared
with the text the page shows.
"""

import pathlib
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).parent
PAGE = HERE.parents[4] / "docs/reference/ccd-reduction-guide.md"

PREAMBLE = """
import math
import astropy
import numpy as np
from astropy import units as u

astropy.log.setLevel("WARNING")

f64 = float
Uncertainty = object


class Array:
    zeros = staticmethod(np.zeros)

    def __new__(cls, values):
        return np.array(values)

    def __class_getitem__(cls, key):
        return cls
"""


def python_of(text):
    """The Baryon program `text` in Python."""
    text = re.sub(r"^(from|import) astrobaryon", r"\1 astropy", text, flags=re.M)
    text = text.replace("import CCDData, Uncertainty", "import CCDData")
    text = text.replace("from math import exp, sqrt", "from numpy import exp, sqrt")
    text = text.replace("from math import isfinite, nan", "from numpy import isfinite, nan")
    text = text.replace("from math import inf, nan", "from numpy import inf, nan")
    text = text.replace("from stats import median", "from numpy import median")
    text = re.sub(r" -> Raises\[.*\]:", ":", text)
    text = re.sub(r'(exposure_\w+="exposure",)', r"\1 exposure_unit=u.second,", text)
    return PREAMBLE + text + "\n\nmain()\n"


def printed(program):
    """What the Python `program` prints, run in a folder of its own."""
    with tempfile.TemporaryDirectory() as folder:
        path = pathlib.Path(folder) / "program.py"
        path.write_text(program)
        run = subprocess.run(
            [sys.executable, "-I", str(path)], cwd=folder, capture_output=True, text=True
        )
    if run.returncode != 0:
        sys.exit(run.stderr)
    return run.stdout


def check_page():
    """Compares the page's two reductions with ccdproc's output."""
    page = PAGE.read_text()
    for part in page.split("With Python:\n\n```python\n")[1:]:
        program = part.split("```\n")[0]
        shown = part.split("Both print:\n\n```text\n")[1].split("```\n")[0]
        ours = printed(program).replace(", exposure_unit=s", "")
        print("the page's program", "agrees" if ours == shown else "DIFFERS")


names = sys.argv[1:] or [path.stem for path in sorted(HERE.glob("*.byn"))]
for name in names:
    program = python_of((HERE / f"{name}.byn").read_text())
    (HERE / f"{name}.txt").write_text(printed(program))
check_page()

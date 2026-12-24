"""Records what AstroPy 8.0.3 prints for `models.byn` and `values.byn` (roadmap 4.2.19.11), as
`models.txt` and `values.txt`. The programs are Python but for the names of the modules and the
`Raises` of their signatures, which this script supplies. Run: `python record.py`.
"""

import contextlib
import io
import os
import tempfile
import warnings
from pathlib import Path

HERE = Path(__file__).resolve().parent


def shown(source: str) -> str:
    """What the program `source` prints with AstroPy."""
    source = source.replace("astrobaryon.", "astropy.")
    source = source.replace("import fits\n", "from astropy.io import fits\n")
    program = {}
    out = io.StringIO()
    exec("from __future__ import annotations\n" + source, program)
    with contextlib.redirect_stdout(out):
        program["main"]()
    return out.getvalue()


def main() -> None:
    """Writes both files."""
    warnings.simplefilter("ignore")
    os.chdir(tempfile.mkdtemp())
    for name in ["models", "values"]:
        text = shown((HERE / f"{name}.byn").read_text())
        (HERE / f"{name}.txt").write_text(text)


main()

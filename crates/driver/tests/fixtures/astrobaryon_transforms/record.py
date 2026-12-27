"""Records what AstroPy 8.0.3 prints for `transforms.byn` (roadmap 4.2.7.7), as `transforms.txt`.
The program is Python but for the names of the modules, `Array` and the `Raises` of its
signatures, which this script supplies. Run: `python record.py`.
"""

import contextlib
import io
from pathlib import Path

import numpy

HERE = Path(__file__).resolve().parent


def main() -> None:
    """Writes the file."""
    source = (HERE / "transforms.byn").read_text().replace("astrobaryon.", "astropy.")
    program = {"Array": numpy.array}
    exec("from __future__ import annotations\n" + source, program)
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        program["main"]()
    (HERE / "transforms.txt").write_text(out.getvalue())


main()

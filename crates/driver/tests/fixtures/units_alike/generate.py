"""Writes `expected.txt`: what `main.byn` prints as Python, with AstroPy 8.0.3.

    python3 crates/driver/tests/fixtures/units_alike/generate.py

AstroPy's own list holds its units in no fixed order and sorts them where it prints them, so the
loop at the end is sorted here too.
"""

import contextlib
import io
from pathlib import Path

HERE = Path(__file__).parent

program = (HERE / "main.byn").read_text().replace("from astrobaryon", "from astropy")
program = program.replace(
    "in u.J.find_equivalent_units()", "in sorted(u.J.find_equivalent_units(), key=str)"
)
shown = io.StringIO()
with contextlib.redirect_stdout(shown):
    names = {"__name__": "main"}
    exec(program, names)
    names["main"]()
(HERE / "expected.txt").write_text(shown.getvalue())

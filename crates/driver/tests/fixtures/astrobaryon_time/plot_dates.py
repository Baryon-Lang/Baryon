"""Writes `plot_dates.txt`, what AstroPy prints for `plot_dates.byn`.

    python plot_dates.py  # AstroPy 8.0.3, NumPy 2, Matplotlib 3.10
"""

import __future__
import contextlib
import io
import pathlib
import re
import warnings

warnings.simplefilter("ignore")
here = pathlib.Path(__file__).parent
text = (here / "plot_dates.byn").read_text().replace("astrobaryon", "astropy")
text = re.sub(r"-> Raises\[.*\]:", ":", text)
printed = io.StringIO()
with contextlib.redirect_stdout(printed):
    code = compile(text + "\nmain()\n", "plot_dates.byn", "exec", __future__.annotations.compiler_flag)
    exec(code, {})
(here / "plot_dates.txt").write_text(printed.getvalue())

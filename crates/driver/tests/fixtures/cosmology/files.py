"""Writes `files.txt`, what AstroPy prints for `files.byn`, and `planck18.ecsv`, its file of
`Planck18`.

    python files.py  # AstroPy 8.0.3, NumPy 2
"""

import contextlib
import pathlib
import tempfile

from astropy import cosmology
from numpy import array as Array

here = pathlib.Path(__file__).parent
program = "from __future__ import annotations\n" + (here / "files.byn").read_text()
program = program.replace("astrobaryon", "astropy").replace("Planck18()", "Planck18")
program = program.replace("given.copy()", "given")
# AstroPy gives a name when a model is made, and Baryon sets it.
named = "object.__setattr__(cosmo, '_name', name or None)"
program = program.replace("cosmo.name = name.copy()", named)
cosmology.Planck18.write(here / "planck18.ecsv", format="ascii.ecsv", overwrite=True)
with tempfile.TemporaryDirectory() as folder, contextlib.chdir(folder):
    pathlib.Path("planck18.ecsv").write_bytes((here / "planck18.ecsv").read_bytes())
    program = program.split('"""', 2)
    names = {"Array": Array}
    with (here / "files.txt").open("w") as out, contextlib.redirect_stdout(out):
        exec(program[0] + program[2] + "\nmain()\n", names)

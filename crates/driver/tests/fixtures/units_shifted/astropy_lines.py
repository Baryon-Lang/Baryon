"""Prints what AstroPy 8.0.3 prints for `main.byn`, which is the same program (roadmap 3.35.19).

Usage: python3 -I astropy_lines.py main.byn > expected.txt
"""

import sys
from pathlib import Path

import numpy as np

program = Path(sys.argv[1]).read_text().replace("Array.arange", "np.arange")
program = program.replace("astrobaryon", "astropy")
names = {"np": np}
exec(compile(program, "main.byn", "exec"), names)
names["main"]()

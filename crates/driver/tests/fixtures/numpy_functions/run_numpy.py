"""Runs `main.byn` in NumPy: `python3 run_numpy.py > expected.txt`, recorded with NumPy 2.5.5.

`Array(` is `np.array(` and `Array.` is `np.`; every other line is the same in both. `np.roots`
gives floats when every root is real, and Baryon always complex numbers, so its lines are converted.
"""

import re
from pathlib import Path

import numpy as np

text = Path(__file__).with_name("main.byn").read_text()
body = re.sub(r"^    ", "", text.split("def main", 1)[1].split("\n", 1)[1], flags=re.M)
body = re.sub(r"Array\.roots\((.*)\)\)$", r"np.roots(\1) + 0j)", body, flags=re.M)
body = body.replace("Array(", "np.array(").replace("Array.", "np.")


def plain(value):
    """A NumPy number as Python's, which prints without its type."""
    return value.item() if isinstance(value, np.generic) else value


names = {"np": np, "pi": np.pi, "inf": np.inf, "nan": np.nan, "f32": np.float32, "f64": float, "complex128": complex}
names |= {f"{kind}{bits}": getattr(np, f"{name}{bits}")
          for kind, name in (("i", "int"), ("u", "uint")) for bits in (8, 16, 32, 64)}
exec(body, names | {"print": lambda *values: print(*map(plain, values))})

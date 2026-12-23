"""Checks that NumPy and `math` run on the correctly rounded functions (README.md).

Usage, with both variables of the README set: python3 check.py path/to/libm_rounded.so
"""

import ctypes
import math
import sys

import numpy as np

ONE = {"sin": "sin", "cos": "cos", "tan": "tan", "arcsin": "asin", "arccos": "acos",
       "arctan": "atan", "exp": "exp", "log": "log", "log2": "log2", "log10": "log10",
       "sinh": "sinh", "cosh": "cosh", "tanh": "tanh", "cbrt": "cbrt"}
"""NumPy's functions of one number, with the C library's names."""

TWO = {"arctan2": "atan2", "power": "pow", "hypot": "hypot"}
"""The same of two numbers."""


def differing(library, numpy_name, name, arguments, ctype, suffix):
    """How many of the results of NumPy, and for `f64` of `math`, are not the library's."""
    function = getattr(library, name + suffix)
    function.restype = ctype
    function.argtypes = [ctype] * len(arguments)
    rows = list(zip(*(column.tolist() for column in arguments)))
    wanted = [function(*row) for row in rows]
    count = sum(a != b for a, b in zip(getattr(np, numpy_name)(*arguments).tolist(), wanted))
    if suffix == "":
        count += sum(getattr(math, name)(*row) != b for row, b in zip(rows, wanted))
    return count


def main():
    """Prints each function that differs, or `ready`."""
    library = ctypes.CDLL(sys.argv[1])
    random = np.random.default_rng(1)
    x, y = random.uniform(0.01, 0.99, 4001), random.uniform(0.1, 3.0, 4001)
    ready = True
    for dtype, ctype, suffix in [(np.float64, ctypes.c_double, ""), (np.float32, ctypes.c_float, "f")]:
        for names, arguments in [(ONE, [x]), (TWO, [x, y])]:
            for numpy_name, name in names.items():
                columns = [column.astype(dtype) for column in arguments]
                count = differing(library, numpy_name, name, columns, ctype, suffix)
                if count > 0:
                    ready = False
                    print(f"{name}{suffix}: {count} results differ")
    print("ready" if ready else "not ready: see README.md")


if __name__ == "__main__":
    main()

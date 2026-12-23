"""What the recorders of library warnings share (roadmap 1.7.26): a case is a few lines that
Python and Baryon read alike, and each area of cases becomes a program of ours, and the text it
prints when it gives the warnings the Python library gives."""

import re
import textwrap
import typing
import warnings
from math import exp, inf, nan, sin

import numpy as np

HEADER = '''"""Calls that make {library} warn, with the warnings ours give (roadmap 1.7.26): {area}.
Written by `record_warnings.py`, whose {library} {version} gives `warnings_{area}.txt`."""

'''

SHOW = '''

def show(name: str, log: list[warnings.WarningMessage]) -> None:
    """Prints the name of a case, and the category and text of each of its warnings."""
    print(name)
    for warning in log:
        print(f"    {warning.category}: {warning.message}")
'''


class Array:
    """Our `Array`'s ways of making an array, on NumPy's."""

    def __class_getitem__(cls, _):
        return cls

    def __new__(cls, values):
        return np.array(values)

    @staticmethod
    def zeros(shape, dtype=float):
        """An array of zeros."""
        return np.zeros(shape, dtype)

    @staticmethod
    def ones(shape, dtype=float):
        """An array of ones."""
        return np.ones(shape, dtype)


class Raises:
    """Our mark of a function that can fail, which Python has no part in."""

    def __class_getitem__(cls, _):
        return cls


def python_imports(imports):
    """`imports` with the Python library in place of each of ours."""
    out = []
    for line in imports.strip().split("\n"):
        line = line.strip().replace("astrobaryon", "astropy")
        out.append(line.replace("import byplot", "import matplotlib.pyplot"))
    return "\n".join(out)


def expected(imports, shared, cases, shims, once):
    """The text the program of an area prints, from the Python library. A warning the cases named
    in `once` repeat counts once, where ours gives it once a call."""
    space = {
        "Array": Array, "Raises": Raises, "exp": exp, "f64": float, "inf": inf, "nan": nan,
        "sin": sin, "typing": typing, **shims,
    }
    exec("from __future__ import annotations\n" + shared, space)
    exec(python_imports(imports), space)
    out = []
    for name, lines in cases:
        with warnings.catch_warnings(record=True) as log:
            warnings.simplefilter("always")
            try:
                exec("from __future__ import annotations\n" + textwrap.dedent(lines), space)
            except Exception as error:
                raise ValueError(f"case {name}: {error}") from error
        out.append(name)
        for warning in log:
            category = warning.category.__name__
            if category == "RuntimeWarning" or category.endswith("DeprecationWarning"):
                continue  # NumPy's, and arguments that will change, which ours has no part in
            # A shape's numbers are NumPy's there, which writes their type.
            text = re.sub(r"np\.int64\((\d+)\)", r"\1", str(warning.message))
            line = f"    {category}: {text}"
            if name not in once or out[-1] != line:
                out.append(line)
    return "\n".join(out) + "\n"


def program(header, imports, shared, cases, errors):
    """Our program for an area, whose cases can fail with `errors`."""
    lines = {line.strip() for line in imports.strip().split("\n")}
    lines.add("import warnings")
    uses = shared + "".join(lines for _, lines in cases)
    maths = [name for name in ("exp", "inf", "nan", "sin") if re.search(rf"\b{name}\b", uses)]
    if maths:
        lines.add(f"from math import {', '.join(maths)}")
    if "NonFiniteValueError" in errors:
        lines.add("from astrobaryon.modeling.fitting import NonFiniteValueError")
    plain = sorted(line for line in lines if line.startswith("import "))
    named = sorted(line for line in lines if line.startswith("from "))
    parts = [header, "\n".join(plain + named), "\n\n", shared.rstrip(), "\n", SHOW]
    for name, body in cases:
        parts.append(
            f'\n\ndef case_{name}() -> Raises[None, {errors}]:\n'
            + f'    """The case `{name}`."""\n'
            + "    with warnings.catch_warnings(record=True) as log:\n"
            + '        warnings.simplefilter("always")\n'
            + textwrap.indent(textwrap.dedent(body).strip(), " " * 8)
            + f'\n    show("{name}", log.records())\n'
        )
    parts.append(f"\n\ndef main() -> Raises[None, {errors}]:\n")
    parts.append('    """Every case."""\n')
    parts.extend(f"    case_{name}()\n" for name, _ in cases)
    return "".join(parts)


def write(
    folder, area, imports, cases, *, ours="", ours_imports="", shared="", shims=None,
    once=(),
    library="Photutils", version="3.1.1",
    errors="IndexError | RuntimeError | ValueError | NonFiniteValueError",
):
    """Writes the program and the text of `area` into `folder`. Beyond `imports`, the cases use the
    functions of `ours` with `ours_imports` in the program, and those of `shared`, in our words, and
    `shims` in Python."""
    both = imports.strip() + "\n" + ours_imports
    header = HEADER.replace("{library}", library).replace("{area}", area)
    header = header.replace("{version}", version)
    (folder / f"warnings_{area}.byn").write_text(program(header, both, ours, cases, errors))
    (folder / f"warnings_{area}.txt").write_text(expected(imports, shared, cases, shims or {}, once))

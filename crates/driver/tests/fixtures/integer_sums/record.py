"""Records what NumPy 2.5.5 prints for `sums.byn` in `sums.txt`: `python3 record.py`.

The program is turned into Python by its text: annotations and `-> ...` go, and `Array` and the
number types are NumPy's."""

import re
from pathlib import Path

import numpy as np

HERE = Path(__file__).parent


def python_of(program):
    """The text of `program` as Python with NumPy."""
    program = re.sub(r"\) -> (Array\[.*?\]|None):", "):", program)
    return re.sub(r"^( +\w+): Array\[.*?\] = ", r"\1 = ", program, flags=re.MULTILINE)


def main():
    """Runs the program and writes what it prints."""
    names = {"Array": np, "u8": np.uint8, "u16": np.uint16, "i8": np.int8}
    names |= {"i16": np.int16, "i32": np.int32}
    lines = []
    names["print"] = lambda *values: lines.append(" ".join(str(value) for value in values))
    exec(python_of((HERE / "sums.byn").read_text()), names)
    names["main"]()
    (HERE / "sums.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

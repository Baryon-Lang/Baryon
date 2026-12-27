"""Writes `tables.byn`, a program that reads 40 random tables as `Tabular1D` and `Tabular2D` do
(roadmap 4.2.19.12), and `tables.txt`, the values AstroPy 8.0.3 with SciPy 1.18.1 gives for them.
Points rise or fall, one to eight along an axis; calls fall inside, on and outside them, and on
NaN; some tables hold infinities and negative zeros. Run: `python record.py`.

It also writes `joined.txt`, what `joined.byn` prints with AstroPy (roadmap 4.2.7.15).
"""

import contextlib
import io
import warnings
from pathlib import Path

import numpy as np
from astropy.modeling.models import Tabular1D, Tabular2D

HERE = Path(__file__).resolve().parent
FILLS = {"nan": np.nan, "None": None, "-1.5": -1.5}

HEAD = '''"""Written by `record.py`: 40 random tables, read as AstroPy reads them."""

from astrobaryon.modeling.models import Tabular1D, Tabular2D
from math import inf, nan


def show(values: Array[f64, 1]):
    """Prints every digit of `values`."""
    print(" ".join([f"{value}" for value in values]))


def line(table: Tabular1D, x: Array[f64, 1]):
    """Prints the table at `x`, its limits and its inverse."""
    try:
        show(table(x))
    except ValueError as error:
        print(error.message)
    low, high = table.bounding_box
    print(low, high)
    try:
        back = table.inverse
        show(back.points[0])
        show(back.lookup_table)
        values = table.lookup_table.copy()
        show(back(Array([values[0], values[len(values) - 1], values.mean()])))
    except RuntimeError:
        print("no inverse")
    except ValueError as error:
        print(error.message)


def grid(table: Tabular2D, x: Array[f64, 1], y: Array[f64, 1]):
    """Prints the table at `(x, y)` and its limits."""
    try:
        show(table(x, y))
    except ValueError as error:
        print(error.message)
    across, down = table.bounding_box
    print(across[0], across[1], down[0], down[1])


def main() -> Raises[None, ValueError]:
'''


def literal(array: np.ndarray) -> str:
    """`array` as Baryon source."""
    if array.ndim == 2:
        return "Array([" + ", ".join(literal(row)[6:-1] for row in array) + "])"
    return "Array([" + ", ".join(repr(float(value)) for value in array) + "])"


def digits(values: np.ndarray) -> str:
    """Every digit of `values`."""
    return " ".join(repr(float(value)) for value in values)


def axis(random: np.random.Generator) -> np.ndarray:
    """The points of an axis."""
    count = int(random.integers(1, 9))
    points = np.arange(count) * 1.0
    if random.random() < 0.7:
        points = np.sort(random.normal(size=count) * 10.0 ** random.integers(-3, 4))
    return points[::-1].copy() if random.random() < 0.4 else points


def calls(random: np.random.Generator, points: np.ndarray, outside: bool) -> np.ndarray:
    """Where to read an axis of `points`."""
    low, high = points.min(), points.max()
    out = [*random.uniform(low, high, 5), *random.choice(points, 3)]
    out.append((points[0] + points[min(1, len(points) - 1)]) / 2)
    out += [low - 1.3, high + 0.7, np.nan, low] if outside else [low, high]
    random.shuffle(out)
    return np.array(out)


def called(table: object, *where: np.ndarray) -> str:
    """The table at `where`, or the message of its error."""
    try:
        return digits(table(*where))
    except ValueError as error:
        return str(error)


def main() -> None:
    """Writes both files."""
    warnings.simplefilter("ignore")
    random = np.random.default_rng(19)
    program, expected = [], []
    for case in range(40):
        x, y = axis(random), axis(random)
        method = str(random.choice(["linear", "nearest"]))
        raises = bool(random.random() < 0.3)
        fill = str(random.choice(list(FILLS)))
        settings = {"method": method, "bounds_error": raises, "fill_value": FILLS[fill]}
        shown = f'"{method}", {raises}, {fill}'
        outside = not raises or random.random() < 0.4
        px, py = calls(random, x, outside), calls(random, y, outside)
        values = random.normal(size=(len(x), len(y)) if case % 2 else len(x))
        if case % 9 == 4:
            values.flat[0] = np.inf
        if case % 7 == 3:
            values.flat[-1] = -0.0
        if case % 2:
            table = Tabular2D((x, y), values, **settings)
            program.append(
                f"grid(Tabular2D(({literal(x)}, {literal(y)}), {literal(values)}, {shown}), "
                f"{literal(px)}, {literal(py)})"
            )
            expected.append(called(table, px, py))
            expected.append(digits(np.ravel(table.bounding_box.bounding_box())))
            continue
        if random.random() < 0.6:
            values = np.sort(values)[:: random.choice([-1, 1])].copy()
        table = Tabular1D(x, values, **settings)
        program.append(f"line(Tabular1D({literal(x)}, {literal(values)}, {shown}), {literal(px)})")
        expected.append(called(table, px))
        expected.append(digits(table.bounding_box.bounding_box()))
        try:
            back = table.inverse
        except NotImplementedError:
            expected.append("no inverse")
            continue
        expected += [digits(back.points[0]), digits(back.lookup_table)]
        expected.append(called(back, np.array([values[0], values[-1], values.mean()])))
    (HERE / "tables.byn").write_text(HEAD + "".join(f"    {call}\n" for call in program))
    (HERE / "tables.txt").write_text("\n".join(expected) + "\n")


def joined():
    """Writes `joined.txt`: what `joined.byn` prints as Python."""
    program = (HERE / "joined.byn").read_text().replace("from astrobaryon", "from astropy")
    program = program.replace(" -> Raises[None, ValueError | RuntimeError]", "")
    program = program.replace("Array(", "np.array(").replace("RuntimeError", "NotImplementedError")
    names = {"np": np}
    np.set_printoptions(legacy="1.25")
    exec(program, names)
    with contextlib.redirect_stdout(io.StringIO()) as shown:
        names["main"]()
    (HERE / "joined.txt").write_text(shown.getvalue())


main()
joined()

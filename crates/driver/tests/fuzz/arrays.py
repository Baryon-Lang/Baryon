"""Array expressions and views against NumPy: arithmetic with broadcasting, reductions whole
and along an axis, slices with negative steps, `.T`, `.reshape`, new axes, and assignments and
in-place operators through views.

Even seeds use `f64` arrays and odd seeds `i64` arrays. Where NumPy raises, as for a shape
that does not broadcast, the Baryon program must panic after printing what NumPy printed
first (`EXCEPTION_MEANS_PANIC`). The twin needs NumPy.
"""

import random

EXCEPTION_MEANS_PANIC = True
"""A twin that raises means the Baryon program must panic at the same point."""

PYTHON_PRELUDE = """import warnings

import numpy as np

warnings.simplefilter("ignore")
np.seterr(all="ignore")
abs = np.abs

"""


def product(shape):
    """The number of elements of an array of `shape`."""
    count = 1
    for length in shape:
        count *= length
    return count


def broadcast(first, second):
    """The shape NumPy broadcasts `first` and `second` to, or `None` if they do not
    broadcast."""
    result = []
    for index in range(1, max(len(first), len(second)) + 1):
        a = first[-index] if index <= len(first) else 1
        b = second[-index] if index <= len(second) else 1
        if a != b and a != 1 and b != 1:
            return None
        result.append(b if a == 1 else a)
    return tuple(reversed(result))


def literal(values, shape):
    """The nested list literal of `values`, flat in row-major order, as an array of `shape`."""
    if not shape:
        return values[0]
    step = len(values) // shape[0] if shape[0] else 0
    rows = [literal(values[i * step : (i + 1) * step], shape[1:]) for i in range(shape[0])]
    return "[" + ", ".join(rows) + "]"


class Generator:
    """Writes `main` and its twin. `arrays` maps each array variable to its shape."""

    def __init__(self, seed, element):
        self.random = random.Random(seed)
        self.arrays = {}
        self.element = element

    def shape(self, rank=None):
        """A random shape of rank one to three, each length one to five."""
        rank = rank or self.random.choice([1, 1, 2, 2, 2, 3])
        return tuple(self.random.choice([1, 2, 3, 3, 4, 5]) for _ in range(rank))

    def slice(self, length, allow_index=True):
        """One subscript for an axis of `length`: an index, which drops the axis, or a slice.
        Returns the text and the length the axis keeps, `None` for an index."""
        r = self.random
        k = r.random()
        if k < 0.25 or length == 0:
            return ":", length
        if allow_index and k < 0.4:
            return str(r.randrange(-length, length)), None
        step = r.choice([1, 1, 2, -1, -1, -2, 3])
        if step > 0:
            start = r.randrange(0, length + 1)
            stop = r.randrange(start, length + 1)
            kept = len(range(start, stop, step))
            if start == 0 and r.random() < 0.5:
                start_text = ""
            else:
                start_text = str(start if r.random() < 0.7 or start == 0 else start - length)
            if stop == length and r.random() < 0.5:
                stop_text = ""
            else:
                plain = r.random() < 0.7 or stop == length or stop == 0
                stop_text = str(stop if plain else stop - length)
        else:
            start = r.randrange(0, length)
            stop = r.randrange(-1, start + 1)
            kept = len(range(start, stop, step))
            start_text = "" if (start == length - 1 and r.random() < 0.5) else str(start)
            stop_text = "" if stop == -1 else str(stop)
        step_text = "" if step == 1 and r.random() < 0.7 else f":{step}"
        return f"{start_text}:{stop_text}{step_text}", kept

    def view(self, name=None, need_slice=False):
        """A view of an array variable: the variable, `.T`, a `.reshape`, or a subscript.
        Returns its text, its shape, and the variable it views."""
        r = self.random
        name = name or r.choice(list(self.arrays))
        shape = self.arrays[name]
        text = name
        k = r.random()
        if k < 0.12 and len(shape) == 2:
            text += ".T"
            shape = shape[::-1]
            if r.random() < 0.5 and not need_slice:
                return text, shape, name
        elif k < 0.25:
            count = product(shape)
            shapes = [(count,)]
            shapes += [(i, count // i) for i in range(1, count + 1) if count % i == 0]
            shapes += [
                (i, j, count // i // j)
                for i in range(1, count + 1)
                if count % i == 0
                for j in range(1, count // i + 1)
                if (count // i) % j == 0
            ]
            shape = r.choice(shapes)
            text += ".reshape(" + ", ".join(map(str, shape)) + ")"
            if r.random() < 0.5 and not need_slice:
                return text, shape, name
        elif k < 0.45 and not need_slice:
            return text, shape, name
        parts, kept = [], []
        for length in shape:
            if r.random() < 0.12:
                parts.append("None")
                kept.append(1)
            part, length_kept = self.slice(length, allow_index=True)
            parts.append(part)
            if length_kept is not None:
                kept.append(length_kept)
        if all(":" not in part for part in parts):
            parts[-1] = ":"
            kept.append(shape[-1])
        return text + "[" + ", ".join(parts) + "]", tuple(kept), name

    def expression(self, depth=0, target=None):
        """An array expression, as `(baryon, python, shape)`. With `target`, its shape
        broadcasts to `target`."""
        r = self.random
        floats = self.element == "f64"
        for _ in range(200):
            k = r.random()
            if depth >= 2 or k < 0.35:
                if r.random() < 0.15:
                    number = r.choice(
                        ["2.0", "0.5", "-1.5", "3.0"] if floats else ["2", "-3", "7", "1"]
                    )
                    result = (number, number, ())
                else:
                    text, shape, _ = self.view()
                    result = (text, text, shape)
            elif k < 0.8:
                left, right = self.expression(depth + 1), self.expression(depth + 1)
                shape = broadcast(left[2], right[2])
                if shape is None:
                    continue
                operators = (
                    ["+", "-", "*", "/", "+", "-", "*"]
                    if floats
                    else ["+", "-", "*", "//", "%", "+", "-"]
                )
                operator = r.choice(operators)
                if operator in ("//", "%"):
                    right = (f"(abs({right[0]}) + 1)", f"(abs({right[1]}) + 1)", right[2])
                result = (
                    f"({left[0]} {operator} {right[0]})",
                    f"({left[1]} {operator} {right[1]})",
                    shape,
                )
            elif k < 0.9:
                inner = self.expression(depth + 1)
                if not inner[2]:
                    continue
                methods = (
                    ["sum", "min", "max", "mean", "prod"]
                    if floats
                    else ["sum", "min", "max", "prod"]
                )
                method = r.choice(methods)
                if method == "prod" and not floats:
                    # An integer `prod` soon passes an `i64`'s range, which panics in a debug
                    # build where NumPy wraps (seed 7041). Of values `% 3`, 0, 1 or 2, it stays
                    # below 2**62 for up to 62 of them.
                    if product(inner[2]) > 62:
                        continue
                    inner = (f"({inner[0]} % 3)", f"({inner[1]} % 3)", inner[2])
                empty = any(length == 0 for length in inner[2])
                if empty and method in ("min", "max", "mean"):
                    continue
                if len(inner[2]) == 1 or r.random() < 0.3:
                    result = (f"{inner[0]}.{method}()", f"{inner[1]}.{method}()", ())
                else:
                    axis = r.randrange(len(inner[2]))
                    shape = tuple(n for i, n in enumerate(inner[2]) if i != axis)
                    if empty and method in ("min", "max"):
                        continue
                    result = (
                        f"{inner[0]}.{method}(axis={axis})",
                        f"{inner[1]}.{method}(axis={axis})",
                        shape,
                    )
                if floats and method in ("min", "max"):
                    # Over a tie of 0.0 and -0.0 Baryon keeps the zero met first and NumPy
                    # another one, as the reference documents (roadmap 1.9.186): adding 0.0
                    # makes both 0.0, so the comparison does not report it (seed 9000).
                    result = (f"({result[0]} + 0.0)", f"({result[1]} + 0.0)", result[2])
            else:
                inner = self.expression(depth + 1)
                function = r.choice(["-", "abs"])
                if not inner[2]:
                    continue
                if function == "-":
                    result = (f"(-{inner[0]})", f"(-{inner[1]})", inner[2])
                else:
                    result = (f"abs({inner[0]})", f"abs({inner[1]})", inner[2])
            if target is not None and broadcast(result[2], target) != tuple(target):
                continue
            return result
        return ("1.0", "1.0", ()) if floats else ("1", "1", ())

    def program(self, statements=10):
        """`main` with three arrays and `statements` random statements, and its twin."""
        r = self.random
        baryon, python = ["def main():"], []
        for name in "abc":
            shape = self.shape()
            self.arrays[name] = shape
            count = product(shape)
            if self.element == "f64":
                choices = [-3, -2, -1, 0, 1, 2, 3, 4, 5, 0.5, -0.5, 1.5, 7, 10, 0.25]
                values = [repr(float(r.choice(choices))) for _ in range(count)]
            else:
                values = [str(r.randrange(-9, 10)) for _ in range(count)]
            text = literal(values, shape)
            baryon.append(f"    {name} = Array({text})")
            python.append(f"{name} = np.array({text})")
        copies = 0
        for _ in range(statements):
            k = r.random()
            if k < 0.3:
                value = self.expression()
                baryon.append(f"    print({value[0]})")
                python.append(f"print({value[1]})")
            elif k < 0.6:
                text, shape, variable = self.view(need_slice=True)
                value = self.expression(target=shape)
                operator = r.choice(["=", "=", "+=", "-=", "*="])
                baryon += [f"    {text} {operator} {value[0]}", f"    print({variable})"]
                python += [f"{text} {operator} {value[1]}", f"print({variable})"]
            elif k < 0.8:
                variable = r.choice(list(self.arrays))
                value = self.expression(target=self.arrays[variable])
                operator = r.choice(["+=", "-=", "*="])
                baryon += [f"    {variable} {operator} {value[0]}", f"    print({variable})"]
                python += [f"{variable} {operator} {value[1]}", f"print({variable})"]
            else:
                value = self.expression()
                if not value[2]:
                    continue
                variable = f"d{copies}"
                copies += 1
                baryon += [f"    {variable} = ({value[0]}).copy()", f"    print({variable})"]
                python += [f"{variable} = np.array({value[1]}).copy()", f"print({variable})"]
                self.arrays[variable] = value[2]
        return "\n".join(baryon) + "\n", PYTHON_PRELUDE + "\n".join(python) + "\n"


def program(seed):
    """The Baryon program for `seed` and its NumPy twin: `f64` for an even seed, `i64` for an
    odd one."""
    return Generator(seed, "f64" if seed % 2 == 0 else "i64").program()

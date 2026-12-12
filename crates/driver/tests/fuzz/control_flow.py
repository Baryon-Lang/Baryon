"""Scalar control flow against CPython: integers, floats and `bool`s through `if`, `elif`,
loops with `break` and `continue`, `while`, `try`, `match`, early returns and `raise`.

Two functions, one plain and one that raises, are run over a grid of arguments, and every
variable is printed. Integers stay small: each assignment takes the value modulo 100003, and
`*` multiplies only two leaves, a variable or a constant, so a product stays below about 10**10
and a whole expression, at most four products summed, below 10**11 (issue #1184). Floats stay
below 10**6, so Python's unbounded integers and Baryon's `i64` agree. An `InOut` argument,
`bump(x, d)`, becomes `x += d` in the twin, which has no `InOut`. This generator found S4,
`b = x or b` returning `x` (roadmap 1.9.167, issue #836).
"""

import random

BARYON_PRELUDE = """class E(Exception):
    code: i64

def bump(x: InOut[i64], d: i64) -> i64:
    x += d
    return x % 7

def chk(v: i64) -> Raises[i64, E]:
    if v % 5 == 0:
        raise E(v % 11)
    return v % 13

"""

PYTHON_PRELUDE = """class E(Exception):
    def __init__(self, code): self.code = code
def bump(x, d): raise NotImplementedError
def chk(v):
    if v % 5 == 0: raise E(v % 11)
    return v % 13
"""

MAIN = """def main():
    for a in range(4):
        for c in range(-1, 3):
            print(f(a, c))
            try:
                print(g(a, c))
            except E as e:
                print("E", e.code)
"""

INTEGERS = ["x0", "x1", "x2", "x3", "x4"]
FLOATS = ["y0", "y1"]
BOOLS = ["b0", "b1"]


class Generator:
    """Writes the two functions, line by line, in Baryon and in Python at once."""

    def __init__(self, seed):
        self.random = random.Random(seed)
        self.baryon = []
        self.python = []
        self.names = 0

    def emit(self, indent, line, python=None):
        """Adds `line` at `indent` to both programs, or `python` to the twin where it differs."""
        self.baryon.append("    " * indent + line)
        self.python.append("    " * indent + (line if python is None else python))

    def integer(self, depth=0):
        """A random `i64` expression."""
        r = self.random
        k = r.random()
        if depth > 2 or k < 0.3:
            return r.choice(INTEGERS) if r.random() < 0.75 else str(r.randrange(-5, 20))
        if k < 0.7:
            # Only depth 2's operands are leaves, so only there may `*` multiply them.
            operator = r.choice(["+", "-", "*", "+", "-"] if depth >= 2 else ["+", "-"])
            return f"({self.integer(depth + 1)} {operator} {self.integer(depth + 1)})"
        if k < 0.8:
            return f"({self.integer(depth + 1)} // {r.randrange(1, 9)})"
        if k < 0.88:
            return f"({self.integer(depth + 1)} % {r.randrange(2, 9)})"
        if k < 0.93:
            return (
                f"({self.integer(depth + 1)} if {self.boolean(depth + 1)} "
                f"else {self.integer(depth + 1)})"
            )
        if k < 0.96:
            return f"min({self.integer(depth + 1)}, {self.integer(depth + 1)})"
        if k < 0.98:
            return f"abs({self.integer(depth + 1)})"
        return f"(-{r.choice(INTEGERS)})"

    def float(self, depth=0):
        """A random `f64` expression."""
        r = self.random
        k = r.random()
        if depth > 2 or k < 0.3:
            if r.random() < 0.7:
                return r.choice(FLOATS)
            return r.choice(["0.5", "1.5", "2.0", "-0.25"])
        if k < 0.75:
            return f"({self.float(depth + 1)} {r.choice('+-*')} {self.float(depth + 1)})"
        if k < 0.85:
            return f"f64({self.integer(depth + 1)})"
        return (
            f"({self.float(depth + 1)} if {self.boolean(depth + 1)} else {self.float(depth + 1)})"
        )

    def boolean(self, depth=0):
        """A random `bool` expression."""
        r = self.random
        k = r.random()
        if depth > 2 or k < 0.45:
            left = self.integer(depth + 1)
            comparison = r.choice(["<", "<=", "==", "!=", ">", ">="])
            return f"{left} {comparison} {self.integer(depth + 1)}"
        if k < 0.55:
            return r.choice(BOOLS)
        if k < 0.7:
            return f"({self.boolean(depth + 1)} and {self.boolean(depth + 1)})"
        if k < 0.85:
            return f"({self.boolean(depth + 1)} or {self.boolean(depth + 1)})"
        if k < 0.92:
            return f"(not {self.boolean(depth + 1)})"
        if k < 0.96:
            return f"{self.float(depth + 1)} < {self.float(depth + 1)}"
        return f"{self.integer(depth + 1)} < {self.integer(depth + 1)} <= {self.integer(depth + 1)}"

    def block(self, indent, depth, context, count=None):
        """A block of statements, `pass` when they came out empty."""
        start = len(self.baryon)
        for _ in range(count or self.random.randrange(1, 5)):
            self.statement(indent, depth, context)
        if len(self.baryon) == start:
            self.emit(indent, "pass")

    def statement(self, indent, depth, context):
        """One random statement, compound statements included, up to four deep."""
        r = self.random
        k = r.random()
        if k < 0.25:
            name = r.choice(INTEGERS)
            self.emit(indent, f"{name} = {self.integer()}")
            self.emit(indent, f"{name} = {name} % 100003")
        elif k < 0.33:
            name = r.choice(INTEGERS)
            self.emit(indent, f"{name} {r.choice(['+=', '-=', '*='])} {self.integer(1)}")
            self.emit(indent, f"{name} = {name} % 100003")
        elif k < 0.38:
            name = r.choice(FLOATS)
            self.emit(indent, f"{name} = {self.float()}")
            self.emit(indent, f"if abs({name}) > 1e6:")
            self.emit(indent + 1, f"{name} = 1.0")
        elif k < 0.42:
            self.emit(indent, f"{r.choice(BOOLS)} = {self.boolean()}")
        elif k < 0.46:
            changed, result, step = r.choice(INTEGERS), r.choice(INTEGERS), r.randrange(1, 5)
            if changed != result:
                self.emit(
                    indent,
                    f"{result} = bump({changed}, {step})",
                    f"{changed} += {step}; {result} = {changed} % 7",
                )
        elif k < 0.60 and depth < 4:
            self.emit(indent, f"if {self.boolean()}:")
            self.block(indent + 1, depth + 1, context)
            if r.random() < 0.4:
                self.emit(indent, f"elif {self.boolean()}:")
                self.block(indent + 1, depth + 1, context)
            if r.random() < 0.5:
                self.emit(indent, "else:")
                self.block(indent + 1, depth + 1, context)
        elif k < 0.70 and depth < 4:
            self.names += 1
            index = f"i{self.names}"
            start, length, step = r.randrange(0, 3), r.randrange(1, 6), r.choice([1, 1, 2, -1])
            if step > 0:
                numbers = f"range({start}, {start + length}, {step})"
            else:
                numbers = f"range({start + length}, {start}, -1)"
            if r.random() < 0.3:
                numbers = f"range({r.choice(INTEGERS)} % 5)"
            self.emit(indent, f"for {index} in {numbers}:")
            if r.random() < 0.5:
                self.emit(indent + 1, f"{r.choice(INTEGERS)} += {index}")
            self.block(indent + 1, depth + 1, dict(context, loop=True))
        elif k < 0.77 and depth < 4:
            self.names += 1
            counter = f"w{self.names}"
            self.emit(indent, f"{counter} = 0")
            self.emit(indent, f"while {counter} < {r.randrange(1, 5)} and {self.boolean(1)}:")
            self.emit(indent + 1, f"{counter} += 1")
            self.block(indent + 1, depth + 1, dict(context, loop=True))
        elif k < 0.85 and depth < 4:
            self.emit(indent, "try:")
            self.emit(indent + 1, f"{r.choice(INTEGERS)} = chk({self.integer(1)})")
            self.block(indent + 1, depth + 1, context)
            if r.random() < 0.5:
                self.emit(indent + 1, f"{r.choice(INTEGERS)} += chk({self.integer(1)})")
            self.emit(indent, "except E as e:")
            self.emit(indent + 1, f"{r.choice(INTEGERS)} += e.code")
            self.block(indent + 1, depth + 1, context, count=r.randrange(1, 3))
        elif k < 0.90 and depth < 4:
            self.emit(indent, f"match {r.choice(INTEGERS)} % 4:")
            for case in r.sample([0, 1, 2, 3], r.randrange(1, 4)):
                self.emit(indent + 1, f"case {case}:")
                self.block(indent + 2, depth + 1, context, count=r.randrange(1, 3))
            self.emit(indent + 1, "case _:")
            self.block(indent + 2, depth + 1, context, count=1)
        elif k < 0.94 and context.get("loop"):
            self.emit(indent, f"if {self.boolean(1)}:")
            self.emit(indent + 1, r.choice(["break", "continue"]))
        elif k < 0.955 and depth > 0:
            self.emit(indent, f"if {self.boolean(1)}:")
            self.emit(indent + 1, f"return {self.integer(1)}")
        elif k < 0.97 and context.get("raises"):
            self.emit(indent, f"if {self.boolean(1)}:")
            self.emit(indent + 1, f"raise E({self.integer(1)})")
        else:
            self.emit(indent, f"print({', '.join(r.sample(INTEGERS + FLOATS + BOOLS, 3))})")

    def function(self, name, raises):
        """A function of two integers: its variables, a random body, and its prints."""
        result = "Raises[i64, E]" if raises else "i64"
        self.emit(0, f"def {name}(a: i64, c: i64) -> {result}:", f"def {name}(a, c):")
        for line in ["x0 = a", "x1 = c", "x2 = a + c", "x3 = 3", "x4 = -2", "y0 = 0.5"]:
            self.emit(1, line)
        self.emit(1, "y1 = f64(a)", "y1 = float(a)")
        self.emit(1, "b0 = a > c")
        self.emit(1, "b1 = False")
        self.block(1, 0, {"raises": raises}, count=self.random.randrange(5, 11))
        self.emit(1, "print(x0, x1, x2, x3, x4, y0, y1, b0, b1)")
        self.emit(1, "return x0 + x1 + x2")
        self.emit(0, "")


def program(seed):
    """The Baryon program for `seed` and its Python twin."""
    generator = Generator(seed)
    generator.function("f", False)
    generator.function("g", True)
    baryon = BARYON_PRELUDE + "\n".join(generator.baryon) + "\n" + MAIN
    twin = "\n".join(generator.python).replace("f64(", "float(")
    python = PYTHON_PRELUDE + twin + "\n" + MAIN + "main()\n"
    return baryon, python

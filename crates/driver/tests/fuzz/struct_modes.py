"""Structs through every parameter mode, against CPython: `Copy` structs, a `Copy` struct that
holds another and a `Fixed` vector, and a struct that owns a list and a `str`, passed
read-only, as `InOut` and as `Owned`, assigned into fields and list elements, and returned.

The twin copies a value wherever Baryon would (`cp`, a deep copy) and writes an `InOut`
argument in place (`put`), so the two agree when Baryon passes, copies and writes back every
struct as the reference says. A read-only parameter is never written, and no call passes one
variable twice where one of them is `InOut`, so every program passes the checker. This
generator found S7, a read-only `Copy` parameter written by the callee (roadmap 1.9.161,
issue #830).
"""

import random

BARYON_PRELUDE = """Vec2 = Fixed[f64, (2,)]

class C1(Struct, Copy):
    a: i64
    b: f64

class C2(Struct, Copy):
    p: C1
    k: i64
    v: Vec2

class N1(Struct):
    c: C2
    xs: list[i64]
    name: str
    cs: list[C1]

def w(a: i64) -> i64:
    return ((a + 500) % 1000) - 500

"""

PYTHON_PRELUDE = """import copy
class C1:
    def __init__(s,a,b): s.a=a; s.b=b
class C2:
    def __init__(s,p,k,v): s.p=p; s.k=k; s.v=v
class N1:
    def __init__(s,c,xs,name,cs): s.c=c; s.xs=xs; s.name=name; s.cs=cs
def Vec2(x,y): return [x,y]
def cp(x): return copy.deepcopy(x)
def put(dst,src):
    src=cp(src)
    if isinstance(dst,list): dst[:]=src
    else: dst.__dict__.update(src.__dict__)
def w(a): return ((a + 500) % 1000) - 500

"""

BARYON_TYPES = {"C1": "C1", "C2": "C2", "i64": "i64", "f64": "f64", "N1": "N1", "L1": "list[C1]"}
"""The Baryon spelling of each kind of value; `L1` is a `list[C1]`."""

MODES = {"ro": "{}", "inout": "InOut[{}]", "owned": "Owned[{}]"}
"""How a parameter of each mode spells its type."""


def root(place):
    """The variable a place such as `h.c.p` or `ls[0]` starts at."""
    return place.split(".")[0].split("[")[0]


def names(expression):
    """The variables, fields included, an expression mentions, one per token."""
    for separator in "(),":
        expression = expression.replace(separator, " ")
    return [root(token) for token in expression.split()]


class Generator:
    """Writes the functions and `main`, in Baryon and in Python at once. An environment is a
    list of `(name, kind)` pairs, the variables in scope."""

    def __init__(self, seed):
        self.random = random.Random(seed)
        self.baryon = []
        self.python = []
        self.small = []
        """Functions whose parameters are all `C1`, `C2` or numbers, callable anywhere."""
        self.large = []
        """Functions with an `N1` or `list[C1]` parameter, called from `main` only."""
        self.read_only = set()
        self.names = 0

    def emit(self, indent, line, python=None):
        """Adds `line` at `indent` to both programs, or `python` to the twin where it differs."""
        self.baryon.append("    " * indent + line)
        self.python.append("    " * indent + (line if python is None else python))

    def integer(self, environment, depth=0):
        """A random `i64` expression, kept between -500 and 500 by `w`."""
        r = self.random
        choices = [str(r.randint(-9, 9))]
        for name, kind in environment:
            if kind == "i64":
                choices.append(name)
            if kind == "C1":
                choices.append(name + ".a")
            if kind == "C2":
                choices += [name + ".k", name + ".p.a"]
            if kind == "N1":
                choices += [name + ".c.k", name + ".c.p.a", f"len({name}.xs)", f"len({name}.cs)"]
            if kind == "L1":
                choices.append(f"len({name})")
        value = r.choice(choices)
        if depth < 2 and r.random() < 0.4:
            other = self.integer(environment, depth + 1)
            return f"w({value} {r.choice('+-*')} {other})"
        return value

    def float(self, environment, depth=0):
        """A random `f64` expression."""
        r = self.random
        choices = [repr(r.choice([0.5, 1.0, -2.0, 3.25, 0.125]))]
        for name, kind in environment:
            if kind == "f64":
                choices.append(name)
            if kind == "C1":
                choices.append(name + ".b")
            if kind == "C2":
                choices += [name + ".p.b", name + ".v[0]", name + ".v[1]"]
            if kind == "N1":
                choices += [name + ".c.p.b", name + ".c.v[1]"]
        value = r.choice(choices)
        if depth < 2 and r.random() < 0.4:
            other = self.float(environment, depth + 1)
            return f"({value} {r.choice(['+', '-', '* 0.5 +'])} {other})"
        return value

    def c1(self, environment, depth=0):
        """A `C1` value, as `(baryon, python)`: built, read from a place, returned by a call,
        or chosen by a conditional."""
        r = self.random
        choices = []
        for name, kind in environment:
            if kind == "C1":
                choices.append((name, f"cp({name})"))
            if kind == "C2":
                choices.append((name + ".p", f"cp({name}.p)"))
            if kind == "N1":
                choices.append((name + ".c.p", f"cp({name}.c.p)"))
            if kind == "L1":
                choices.append((f"{name}[0]", f"cp({name}[0])"))
        k = r.random()
        if k < 0.35 or not choices:
            built = f"C1({self.integer(environment)}, {self.float(environment)})"
            return built, built
        if k < 0.5 and depth < 2:
            functions = [f for f in self.small if f[1] == "C1" and depth < 1]
            if functions:
                call = self.call(r.choice(functions), environment)
                if call:
                    return call
        if k < 0.6 and depth < 1:
            (first, first_twin), (second, second_twin) = (
                self.c1(environment, depth + 1),
                self.c1(environment, depth + 1),
            )
            condition = self.integer(environment)
            return (
                f"({first} if {condition} > 0 else {second})",
                f"({first_twin} if {condition} > 0 else {second_twin})",
            )
        return r.choice(choices)

    def c2(self, environment, depth=0):
        """A `C2` value, as `(baryon, python)`."""
        r = self.random
        choices = []
        for name, kind in environment:
            if kind == "C2":
                choices.append((name, f"cp({name})"))
            if kind == "N1":
                choices.append((name + ".c", f"cp({name}.c)"))
        k = r.random()
        if k < 0.4 or not choices:
            inner, inner_twin = self.c1(environment, depth + 1)
            number = self.integer(environment)
            x, y = self.float(environment), self.float(environment)
            return (
                f"C2({inner}, {number}, Vec2({x}, {y}))",
                f"C2({inner_twin}, {number}, Vec2({x}, {y}))",
            )
        if k < 0.55:
            functions = [f for f in self.small if f[1] == "C2" and depth < 1]
            if functions:
                call = self.call(r.choice(functions), environment)
                if call:
                    return call
        return r.choice(choices)

    def place(self, environment, kind):
        """A place of `kind` that may be written: a variable, field or element that does not
        start at a read-only parameter. `None` when there is none."""
        choices = []
        for name, held in environment:
            if name in self.read_only:
                continue
            if held == kind:
                choices.append(name)
            if kind == "C1":
                if held == "C2":
                    choices.append(name + ".p")
                if held == "N1":
                    choices += [name + ".c.p", f"{name}.cs[0]"]
                if held == "L1":
                    choices.append(f"{name}[0]")
            if kind == "C2" and held == "N1":
                choices.append(name + ".c")
            if kind == "i64":
                if held == "C1":
                    choices.append(name + ".a")
                if held == "C2":
                    choices += [name + ".k", name + ".p.a"]
                if held == "N1":
                    choices += [name + ".c.k", name + ".c.p.a", name + ".xs[0]", name + ".cs[0].a"]
            if kind == "f64":
                if held == "C1":
                    choices.append(name + ".b")
                if held == "C2":
                    choices += [name + ".p.b", name + ".v[0]"]
                if held == "N1":
                    choices += [name + ".c.v[1]", name + ".c.p.b"]
        return self.random.choice(choices) if choices else None

    def call(self, function, environment):
        """A call of `function`, as `(baryon, python)`, or `None` when its `InOut` arguments
        cannot be found or would overlap another argument."""
        name, _, parameters = function
        arguments, twin = [], []
        used = set()
        for _, kind, mode in parameters:
            if mode == "inout":
                place = self.place(environment, kind)
                if place is None:
                    return None
                if root(place) in used:
                    return None
                used.add(root(place))
                arguments.append(place)
                twin.append(place)
            else:
                if kind == "C1":
                    value, value_twin = self.c1(environment, 2)
                elif kind == "C2":
                    value, value_twin = self.c2(environment, 2)
                elif kind == "i64":
                    value = value_twin = self.integer(environment)
                else:
                    value = value_twin = self.float(environment)
                arguments.append(value)
                twin.append(value_twin)
        # An `InOut` argument's variable may not appear in any other argument.
        for variable in used:
            if sum(variable in names(argument) for argument in arguments) > 1:
                return None
        return f"{name}({', '.join(arguments)})", f"{name}({', '.join(twin)})"

    def statement(self, indent, environment, depth=0):
        """One random statement: an assignment to a place, a new variable, a call, an `if` or
        a `for`."""
        r = self.random
        k = r.random()
        if k < 0.22:
            place = self.place(environment, "i64")
            if place:
                value = self.integer(environment)
                if r.choice(["=", "=", "+="]) == "+=":
                    self.emit(indent, f"{place} = w({place} + {value})")
                else:
                    self.emit(indent, f"{place} = {value}")
                return
        if k < 0.36:
            place = self.place(environment, "f64")
            if place:
                self.emit(indent, f"{place} = {self.float(environment)}")
                return
        if k < 0.52:
            place = self.place(environment, "C1")
            if place:
                value, twin = self.c1(environment)
                # A call that reads the place's variable while the place is written would
                # overlap; a value built in place does not.
                reads_target = root(place) in names(value)
                if reads_target and "(" in value and not value.startswith("C1("):
                    return
                self.emit(indent, f"{place} = {value}", f"put({place}, {twin})")
                return
        if k < 0.62:
            place = self.place(environment, "C2")
            if place:
                value, twin = self.c2(environment)
                if root(place) in names(value) and not value.startswith("C2(C1("):
                    return
                self.emit(indent, f"{place} = {value}", f"put({place}, {twin})")
                return
        if k < 0.72:
            self.names += 1
            name = f"t{self.names}"
            value, twin = self.c1(environment)
            self.emit(indent, f"{name} = {value}", f"{name} = {twin}")
            environment.append((name, "C1"))
            return
        if k < 0.78:
            self.names += 1
            name = f"t{self.names}"
            value, twin = self.c2(environment)
            self.emit(indent, f"{name} = {value}", f"{name} = {twin}")
            environment.append((name, "C2"))
            return
        if k < 0.86 and self.small:
            function = r.choice(self.small)
            call = self.call(function, environment)
            if call:
                if function[1] is None:
                    self.emit(indent, call[0], call[1])
                else:
                    self.names += 1
                    name = f"t{self.names}"
                    self.emit(indent, f"{name} = {call[0]}", f"{name} = {call[1]}")
                    environment.append((name, function[1]))
                return
        if k < 0.93 and depth < 2:
            self.emit(indent, f"if {self.integer(environment)} > 0:")
            inner = list(environment)
            for _ in range(r.randint(1, 3)):
                self.statement(indent + 1, inner, depth + 1)
            self.emit(indent + 1, "pass")
            return
        if depth < 2:
            self.names += 1
            index = f"i{self.names}"
            self.emit(indent, f"for {index} in range({r.randint(1, 3)}):")
            inner = list(environment) + [(index, "i64")]
            self.read_only.add(index)
            for _ in range(r.randint(1, 3)):
                self.statement(indent + 1, inner, depth + 1)
            self.emit(indent + 1, "pass")

    def show(self, indent, environment):
        """Prints every number every variable holds, six to a line."""
        parts = []
        for name, kind in environment:
            if kind in ("i64", "f64"):
                parts.append(name)
            if kind == "C1":
                parts += [name + ".a", name + ".b"]
            if kind == "C2":
                parts += [name + ".p.a", name + ".p.b", name + ".k", name + ".v[0]", name + ".v[1]"]
            if kind == "N1":
                parts += [f"{name}.c.p.a", f"{name}.c.p.b", f"{name}.c.k", f"{name}.c.v[0]"]
                parts += [f"{name}.xs[0]", f"{name}.cs[0].a", f"{name}.cs[0].b"]
            if kind == "L1":
                parts += [name + "[0].a", name + "[0].b"]
        for start in range(0, len(parts), 6):
            self.emit(indent, f"print({', '.join(parts[start:start + 6])})")

    def function(self, index):
        """A function with one to four parameters of random kinds and modes."""
        r = self.random
        name = f"f{index}"
        result = r.choice([None, "C1", "C2", "i64", "C1", "C2"])
        parameters = []
        self.read_only = set()
        for number in range(r.randint(1, 4)):
            kind = r.choice(["C1", "C2", "i64", "f64", "C1", "C2", "N1", "L1"])
            mode = r.choice(["ro", "ro", "inout", "owned"])
            if kind in ("N1", "L1"):
                mode = r.choice(["ro", "inout"])
            if kind in ("i64", "f64"):
                mode = "ro"
            parameters.append((f"p{number}", kind, mode))
        signature = ", ".join(
            f"{parameter}: " + MODES[mode].format(BARYON_TYPES[kind])
            for parameter, kind, mode in parameters
        )
        arrow = {None: "", "C1": " -> C1", "C2": " -> C2", "i64": " -> i64"}[result]
        self.baryon.append(f"def {name}({signature}){arrow}:")
        self.python.append(f"def {name}({', '.join(p for p, _, _ in parameters)}):")
        environment = [(parameter, kind) for parameter, kind, _ in parameters]
        self.read_only.update(parameter for parameter, _, mode in parameters if mode == "ro")
        for _ in range(r.randint(2, 6)):
            self.statement(1, environment)
        if result == "C1":
            value, twin = self.c1(environment)
            self.emit(1, f"return {value}", f"return {twin}")
        elif result == "C2":
            value, twin = self.c2(environment)
            self.emit(1, f"return {value}", f"return {twin}")
        elif result == "i64":
            self.emit(1, f"return {self.integer(environment)}")
        else:
            self.emit(1, "pass")
        self.baryon.append("")
        self.python.append("")
        small = all(kind in ("C1", "C2", "i64", "f64") for _, kind, _ in parameters)
        (self.small if small else self.large).append((name, result, parameters))

    def call_large(self, base, environment):
        """In `main`, a call of a function that takes `h`, an `N1`, or `ls`, a `list[C1]`."""
        r = self.random
        name, result, parameters = r.choice(self.large)
        arguments, twin = [], []
        possible = True
        used = set()
        for _, kind, mode in parameters:
            if kind == "N1":
                if "h" in used:
                    possible = False
                used.add("h")
                arguments.append("h")
                twin.append("h")
            elif kind == "L1":
                if "ls" in used:
                    possible = False
                used.add("ls")
                arguments.append("ls")
                twin.append("ls")
            elif mode == "inout":
                choices = [n for n, k in base if k == kind and n not in used]
                if not choices:
                    possible = False
                    break
                chosen = r.choice(choices)
                used.add(chosen)
                arguments.append(chosen)
                twin.append(chosen)
            elif kind == "C1":
                chosen = r.choice(["x", "y"])
                arguments.append(chosen)
                twin.append(f"cp({chosen})")
            elif kind == "C2":
                chosen = r.choice(["z", "q"])
                arguments.append(chosen)
                twin.append(f"cp({chosen})")
            elif kind == "i64":
                arguments.append("3")
                twin.append("3")
            else:
                arguments.append("1.5")
                twin.append("1.5")
        # No variable may be passed twice: one of the two could be `InOut`.
        variables = [a for a in arguments if a in ("x", "y", "z", "q", "h", "ls")]
        if not possible or len(set(variables)) != len(variables):
            return
        if result is None:
            self.emit(1, f"{name}({', '.join(arguments)})", f"{name}({', '.join(twin)})")
        else:
            self.names += 1
            target = f"r{self.names}"
            self.emit(
                1,
                f"{target} = {name}({', '.join(arguments)})",
                f"{target} = {name}({', '.join(twin)})",
            )
            environment.append((target, result))
            base.append((target, result))

    def main(self):
        """`main`: its variables, then rounds of statements and calls, each round printed."""
        self.read_only = set()
        self.emit(0, "def main():")
        self.emit(1, "x = C1(1, 0.5)")
        self.emit(1, "y = C1(2, 1.5)")
        self.emit(1, "z = C2(C1(3, 2.5), 4, Vec2(1.0, 2.0))")
        self.emit(1, "q = C2(C1(5, 3.5), 6, Vec2(3.0, 4.0))")
        self.emit(1, 'h = N1(C2(C1(7, 4.5), 8, Vec2(5.0, 6.0)), [1, 2], "n", [C1(9, 5.5)])')
        self.emit(1, "ls = [C1(10, 6.5), C1(11, 7.5)]")
        environment = [
            ("x", "C1"),
            ("y", "C1"),
            ("z", "C2"),
            ("q", "C2"),
            ("h", "N1"),
            ("ls", "L1"),
        ]
        base = list(environment)
        for _ in range(self.random.randint(4, 8)):
            for _ in range(self.random.randint(1, 3)):
                self.statement(1, environment)
            if self.large and self.random.random() < 0.6:
                self.call_large(base, environment)
            self.show(1, environment)


def program(seed):
    """The Baryon program for `seed` and its Python twin."""
    generator = Generator(seed)
    for index in range(generator.random.randint(3, 6)):
        generator.function(index)
    generator.main()
    baryon = BARYON_PRELUDE + "\n".join(generator.baryon) + "\n"
    python = PYTHON_PRELUDE + "\n".join(generator.python) + "\nmain()\n"
    return baryon, python

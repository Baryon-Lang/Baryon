"""Random programs over sets, whose twin in CPython is the same program.

Each program fills three sets of one element type, integers, text or tuples that own text, and
changes them through every method and operator a set has, in helper functions too. A Python set
keeps no order and a Baryon set keeps the order its elements were added in (roadmap 1.7.97), so
the programs print sets sorted, or as a length or a sum over a loop.
"""

import random

ELEMENTS = {
    "int": ("{n} % 13", "x"),
    "str": ('f"k{{{n} % 13}}"', "len(x)"),
    "tuple[int, str]": ('({n} % 3, f"p{{{n} % 5}}")', "x[0] + len(x[1])"),
}
"""For each element type, an element made from the number `{n}`, and an integer read from an
element `x`."""

HELPERS = """\
def make(n: int) -> {T}:
    return {make}


def some(low: int, high: int) -> set[{T}]:
    return {{make(k) for k in range(low, high)}}


def total(s: set[{T}]) -> int:
    result = 0
    for x in s:
        result += {read}
    return result


def early(s: set[{T}], n: int) -> set[{T}]:
    kept: set[{T}] = set()
    for x in s:
        if len(kept) >= n and x not in kept:
            return kept & s
        kept.add(x)
    return kept


def drained(s: set[{T}], n: int) -> int:
    left = s.copy()
    for k in range(n):
        left.pop()
        left.add(make(k))
    result = 0
    while len(left) > 0:
        x = left.pop()
        if x in left or x not in s and x not in some(0, n):
            print("wrong")
        result += {read}
        if len(left) == 0 and n > 0:
            return result * 0
    return result


"""
"""The functions every program calls. Which element `pop` takes is the program's own business in
Python, so `drained` prints nothing that depends on it. `early` leaves its loop with a set alive;
which elements it kept depends on the order, so a program prints only how many."""


METHODS = ["union", "intersection", "difference", "symmetric_difference"]
"""The methods that make a set of two, as the operators do (roadmap 1.7.102)."""


class Writer:
    """Writes the statements of one program from one seed."""

    def __init__(self, seed):
        self.random = random.Random(seed)
        self.element = self.random.choice(list(ELEMENTS))

    def number(self):
        """A number an element is made from: a literal or the loop's variable moved along."""
        literal = self.random.randrange(40)
        return self.random.choice([str(literal), f"i + {literal}", f"i * {literal % 7 + 1}"])

    def value(self):
        """An element: a new one, or one a list holds."""
        if self.random.random() < 0.3:
            return f"held[{self.random.randrange(4)}]"
        return f"make({self.number()})"

    def set(self, depth=0):
        """A set: a variable, a new one, or an operator between two."""
        kind = self.random.randrange(7 if depth < 2 else 3)
        if kind == 0:
            low = self.random.randrange(20)
            return f"some({low}, {low + self.random.randrange(9)})"
        if kind == 1:
            return "{" + ", ".join(f"make({self.number()})" for _ in range(3)) + "}"
        if kind == 2 or kind == 3:
            return self.random.choice("abc")
        if kind == 4:
            return self.random.choice(["set(held)", "{x for x in held}", "c.copy()"])
        left, right = self.set(depth + 1), self.set(depth + 1)
        if self.random.random() < 0.3:
            return f"{left}.{self.random.choice(METHODS)}({right})"
        return f"({left} {self.random.choice('|&-^')} {right})"

    def statement(self):
        """One statement of the loop's body, as lines."""
        name = self.random.choice("ab")
        kind = self.random.randrange(12)
        if kind < 2:
            return [f"{name}.add({self.value()})"]
        if kind == 2:
            return [f"{name}.discard({self.value()})"]
        if kind == 3:
            return [f"one = make({self.number()})", f"if one in {name}:", f"    {name}.remove(one)"]
        if kind == 4:
            other = "b" if name == "a" else "a"
            if self.random.random() < 0.3:
                return [f"{name}.{self.random.choice(METHODS[1:])}_update({other})"]
            return [f"{name} {self.random.choice('|&-^')}= {other}"]
        if kind == 5:
            low = self.random.randrange(20)
            return [f"{name}.update(some({low}, {low + 4}))"]
        if kind == 6:
            return [f"{name} = {self.set()}.copy()"]
        if kind == 7 and self.random.random() < 0.4:
            ask = self.random.choice(["issubset", "issuperset", "isdisjoint"])
            return [f"print({self.set()}.{ask}({self.set()}))"]
        if kind == 7:
            compare = self.random.choice(["<=", "<", ">=", ">", "==", "!="])
            return [f"print({self.set()} {compare} {self.set()}, {self.value()} not in {name})"]
        if kind == 8:
            return [f"held[{self.random.randrange(4)}] = make({self.number()})"]
        if kind == 9:
            return [f"print(len(early({self.set()}, {self.random.randrange(4)})))"]
        if kind == 10:
            return [f"print(drained({name}, min(len({name}), {self.random.choice([0, 0, 2])})))"]
        return [f"if len({name}) > 9:", f"    {name}.clear()", f"print(total({self.set()}))"]


def program(seed):
    """The Baryon program for `seed`, and its twin."""
    writer = Writer(seed)
    make, read = ELEMENTS[writer.element]
    lines = [
        "def main():",
        f"    a: set[{writer.element}] = set()",
        "    b = some(0, 5)",
        "    c = some(3, 9)",
        "    held = [make(k) for k in range(4)]",
        "    for i in range(12):",
    ]
    for _ in range(14):
        lines.extend(f"        {line}" for line in writer.statement())
    lines.append("        print(sorted(a), sorted(b), len(a | b), total(c))")
    helpers = HELPERS.format(T=writer.element, make=make.format(n="n"), read=read)
    text = helpers + "\n".join(lines) + "\n"
    return text, text + "\n\nmain()\n"

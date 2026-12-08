"""Owned values through control flow, against CPython: `str`s, lists of `str`, a struct that
holds both, a `str | None`, and a context manager, moved, borrowed, appended, popped and
reassigned through `if`, loops with `break` and `continue`, `try` and `with`, early returns and
`raise`.

The generator keeps track of which variables hold a value at each point, so every program it
writes passes the ownership checker: a variable is read only while it holds a value, and a
loop that moves one assigns it again before its next pass. Under Valgrind, a program that frees
a value twice, reads one after freeing it, or leaks one fails.
"""

import random
import re

BARYON_PRELUDE = """class E(Exception):
    msg: str

class P(Struct):
    name: str
    xs: list[str]

class M(Struct):
    name: str
    def __enter__(self: Owned[Self]) -> Self:
        return self
    def __exit__(self):
        print("exit", self.name)

def mk(n: i64) -> str:
    s = ""
    for i in range(n):
        s += "ab"
    return s

def eat(s: Owned[str]) -> i64:
    return len(s)

def eatl(xs: Owned[list[str]]) -> i64:
    return len(xs)

def fail(k: i64, s: str) -> Raises[str, E]:
    if k % 3 == 0:
        raise E(s + "!")
    return s + "?"

def push(xs: InOut[list[str]], s: Owned[str], k: i64) -> Raises[i64, E]:
    if k % 4 == 1:
        raise E(s)
    xs.append(s)
    return len(xs)

"""

PYTHON_PRELUDE = """class E(Exception):
    def __init__(self, msg): self.msg = msg
class P:
    def __init__(self, name, xs): self.name = name; self.xs = xs
class M:
    def __init__(self, name): self.name = name
    def __enter__(self): return self
    def __exit__(self, *a): print("exit", self.name)
def mk(n): return "ab" * n
def eat(s): return len(s)
def eatl(xs): return len(xs)
def fail(k, s):
    if k % 3 == 0: raise E(s + "!")
    return s + "?"
def push(xs, s, k):
    if k % 4 == 1: raise E(s)
    xs.append(s)
    return len(xs)
"""

MAIN = """def main():
    for k in range(6):
        print(f(k))
        try:
            print(g(k))
        except E as e:
            print("E", e.msg)
"""

STRINGS = ["s0", "s1", "s2", "s3"]
LISTS = ["l0", "l1"]
OPTIONALS = ["o0"]
STRUCTS = ["p0"]


class Generator:
    """Writes one function at a time. `live`, passed down the statements, is the set of
    variables that hold a value at the current point."""

    def __init__(self, seed):
        self.random = random.Random(seed)
        self.lines = []
        self.names = 0
        self.trying = []
        """For each `try` whose body is being written, innermost last, the variables its body
        has moved so far."""

    def emit(self, indent, line):
        """Adds `line` at `indent`."""
        self.lines.append("    " * indent + line)

    def move(self, live, name):
        """Moves the variable `name` out: it no longer holds a value. Every `try` being
        written records it, since its handler may run after the move."""
        live.discard(name)
        for moved in self.trying:
            moved.add(name)

    def pick(self, live, names):
        """A random variable from `names` that holds a value, or `None`."""
        choices = [name for name in names if name in live]
        return self.random.choice(choices) if choices else None

    def new_string(self, live):
        """An expression for a new `str`, which may move a live string variable."""
        r = self.random
        if r.random() < 0.6:
            return f"mk({r.randrange(1, 5)})"
        name = self.pick(live, STRINGS)
        if name and r.random() < 0.5:
            self.move(live, name)
            return name
        if name:
            return f'{name} + "x"'
        return "mk(2)"

    def assign_again(self, indent, live, wanted):
        """Assigns every variable in `wanted` that `live` lacks, as a loop's next pass needs."""
        for name in sorted(wanted - live):
            if name in STRINGS:
                self.emit(indent, f"{name} = mk(1)")
            elif name in LISTS:
                self.emit(indent, f"{name} = [mk(1)]")
            elif name in OPTIONALS:
                self.emit(indent, f"{name} = None")
            elif name in STRUCTS:
                self.emit(indent, f"{name} = P(mk(1), [])")
            live.add(name)

    def block(self, indent, live, depth, context, count=None):
        """A block of statements. Returns `False` when it ends in `return`, `break`,
        `continue` or `raise`, so the code after it is not reached.

        `context` holds `loop`, the live set where the innermost loop starts, or `None`;
        `breaks`, the live sets at each `break` of that loop; and `raises`, whether the
        function may raise.
        """
        start = len(self.lines)
        for _ in range(count or self.random.randrange(1, 5)):
            if not self.statement(indent, live, depth, context):
                if len(self.lines) == start:
                    self.emit(indent, "pass")
                return False
        if len(self.lines) == start:
            self.emit(indent, "pass")
        return True

    def statement(self, indent, live, depth, context):
        """One random statement. Returns `False` when it ends the block."""
        r = self.random
        k = r.random()
        if k < 0.12:
            name = r.choice(STRINGS)
            self.emit(indent, f"{name} = {self.new_string(live)}")
            live.add(name)
        elif k < 0.20:
            name = self.pick(live, LISTS)
            if name:
                self.emit(indent, f"{name}.append({self.new_string(live)})")
        elif k < 0.26:
            name = r.choice(LISTS)
            first, second = self.new_string(live), self.new_string(live)
            self.emit(indent, f"{name} = [{first}, {second}]")
            live.add(name)
        elif k < 0.31:
            name = self.pick(live, LISTS)
            if name:
                target = r.choice(STRINGS)
                self.emit(indent, f"if len({name}) > 0:")
                self.emit(indent + 1, f"{target} = {name}.pop()")
                if target not in live:
                    self.emit(indent, "else:")
                    self.emit(indent + 1, f"{target} = mk(1)")
                live.add(target)
        elif k < 0.38:
            name = self.pick(live, STRINGS + LISTS)
            if name:
                self.emit(indent, f"n += len({name})")
        elif k < 0.43:
            name = self.pick(live, STRINGS)
            if name:
                self.emit(indent, f"n += eat({name})")
                self.move(live, name)
        elif k < 0.46:
            name = self.pick(live, LISTS)
            if name:
                self.emit(indent, f"n += eatl({name})")
                self.move(live, name)
        elif k < 0.50:
            name = self.pick(live, STRINGS)
            if name:
                self.emit(indent, f'{name} += "q"')
        elif k < 0.54:
            items = self.pick(live, LISTS)
            if items:
                name = self.new_string(live)
                self.move(live, items)
                self.emit(indent, f"p0 = P({name}, {items})")
                live.add("p0")
        elif k < 0.58:
            if "p0" in live:
                if r.random() < 0.5:
                    target = r.choice(STRINGS)
                    self.emit(indent, f"{target} = p0.name")
                else:
                    target = r.choice(LISTS)
                    self.emit(indent, f"{target} = p0.xs")
                self.move(live, "p0")
                live.add(target)
        elif k < 0.60:
            if "p0" in live:
                self.emit(indent, f"p0.name = {self.new_string(live)}")
                self.emit(indent, f"p0.xs.append({self.new_string(live)})")
                self.emit(indent, "n += len(p0.name) + len(p0.xs)")
        elif k < 0.64:
            if r.random() < 0.3:
                self.emit(indent, "o0 = None")
            else:
                self.emit(indent, f"o0 = {self.new_string(live)}")
            live.add("o0")
        elif k < 0.68:
            if "o0" in live:
                target = r.choice(STRINGS)
                self.emit(indent, "if o0 is not None:")
                if r.random() < 0.5:
                    self.emit(indent + 1, f"{target} = o0")
                    self.move(live, "o0")
                    if target not in live:
                        self.emit(indent, "else:")
                        self.emit(indent + 1, f"{target} = mk(3)")
                    live.add(target)
                else:
                    self.emit(indent + 1, "n += 2")
        elif k < 0.78 and depth < 3:
            return self.branch(indent, live, depth, context)
        elif k < 0.85 and depth < 3:
            self.loop(indent, live, depth, context)
        elif k < 0.92 and depth < 3:
            return self.try_statement(indent, live, depth, context)
        elif k < 0.95 and depth < 3:
            name = self.new_string(live)
            self.names += 1
            manager = f"m{self.names}"
            self.emit(indent, f"with M({name}) as {manager}:")
            self.emit(indent + 1, f"n += len({manager}.name)")
            inside = set(live)
            if not self.block(indent + 1, inside, depth + 1, context):
                return False
            live.clear()
            live.update(inside)
        elif k < 0.97 and context.get("loop") is not None and not context.get("nobreak"):
            if r.random() < 0.5:
                context["breaks"].append(set(live))
                self.emit(indent, "break")
            else:
                self.assign_again(indent, live, context["loop"])
                self.emit(indent, "continue")
            return False
        elif k < 0.985 and depth > 0:
            self.emit(indent, "return n")
            return False
        elif context.get("raises") and depth > 0:
            self.emit(indent, f"raise E({self.new_string(live)})")
            return False
        return True

    def branch(self, indent, live, depth, context):
        """An `if`, maybe with an `else`; after it, the variables both branches left live."""
        r = self.random
        self.emit(indent, f"if (n + k) % {r.randrange(2, 4)} == 0:")
        then = set(live)
        then_reaches = self.block(indent + 1, then, depth + 1, context)
        otherwise = set(live)
        otherwise_reaches = True
        if r.random() < 0.6:
            self.emit(indent, "else:")
            otherwise_reaches = self.block(indent + 1, otherwise, depth + 1, context)
        if then_reaches and otherwise_reaches:
            after = then & otherwise
        elif then_reaches:
            after = then
        elif otherwise_reaches:
            after = otherwise
        else:
            return False
        live.clear()
        live.update(after)
        return True

    def loop(self, indent, live, depth, context):
        """A `for` or `while` loop. Its body assigns again whatever it moved before the next
        pass; after the loop, the variables live at its start and at every `break`."""
        r = self.random
        entry = set(live)
        inner = dict(context, loop=entry, breaks=[])
        if r.random() < 0.7:
            self.emit(indent, f"for i{depth} in range({r.randrange(1, 4)}):")
        else:
            self.names += 1
            counter = f"w{self.names}"
            self.emit(indent, f"{counter} = 0")
            self.emit(indent, f"while {counter} < {r.randrange(1, 4)}:")
            self.emit(indent + 1, f"{counter} += 1")
        body = set(live)
        if self.block(indent + 1, body, depth + 1, inner):
            self.assign_again(indent + 1, body, entry)
        after = set(entry)
        for at_break in inner["breaks"]:
            after &= at_break
        live.clear()
        live.update(after)

    def try_statement(self, indent, live, depth, context):
        """A `try` whose body calls functions that raise, and an `except E as e:` that may move
        the message, run more statements, or raise again."""
        r = self.random
        entry = set(live)
        self.emit(indent, "try:")
        body = set(live)
        # The handler may run after any move in the body, even one inside a nested statement
        # that assigns the variable again, so it may read only what the body never moved.
        moved = set()
        self.trying.append(moved)
        start = len(self.lines)
        ended = False
        for count in range(r.randrange(1, 4)):
            q = r.random()
            if q < 0.5:
                target = r.choice(STRINGS)
                argument = self.pick(body, STRINGS) or "mk(1)"
                self.emit(indent + 1, f"{target} = fail(n + k + {count}, {argument})")
                body.add(target)
            elif q < 0.75 and self.pick(body, LISTS):
                items = self.pick(body, LISTS)
                name = self.new_string(body)
                self.emit(indent + 1, f"n += push({items}, {name}, n + k)")
            elif not self.statement(indent + 1, body, depth + 1, context):
                ended = True
                break
        if len(self.lines) == start:
            self.emit(indent + 1, "pass")
        self.trying.pop()
        handler = entry - moved
        self.emit(indent, "except E as e:")
        self.emit(indent + 1, "n += len(e.msg)")
        moved_message = False
        if r.random() < 0.3:
            target = r.choice(STRINGS)
            self.emit(indent + 1, f"{target} = e.msg")
            handler.add(target)
            moved_message = True
        handler_reaches = True
        if r.random() < 0.5:
            count = r.randrange(1, 3)
            handler_reaches = self.block(indent + 1, handler, depth + 1, context, count=count)
        if handler_reaches and not moved_message and context.get("raises") and r.random() < 0.15:
            self.emit(indent + 1, "raise")
            handler_reaches = False
        if not ended and handler_reaches:
            after = body & handler
        elif not ended:
            after = body
        elif handler_reaches:
            after = handler
        else:
            return False
        live.clear()
        live.update(after)
        return True

    def function(self, name, raises):
        """A function of `k`: its variables, a random body, and the lengths it adds up."""
        result = "Raises[i64, E]" if raises else "i64"
        self.emit(0, f"def {name}(k: i64) -> {result}:")
        self.emit(1, "n = 0")
        live = set()
        for variable in STRINGS[:2]:
            self.emit(1, f"{variable} = mk({self.random.randrange(1, 4)})")
            live.add(variable)
        self.emit(1, "l0 = [mk(1)]")
        live.add("l0")
        self.emit(1, "o0: str | None = None")
        live.add("o0")
        count = self.random.randrange(4, 9)
        if self.block(1, live, 0, {"loop": None, "raises": raises}, count=count):
            for variable in sorted(live):
                if variable in STRINGS + LISTS:
                    self.emit(1, f"n += len({variable})")
                elif variable == "p0":
                    self.emit(1, "n += len(p0.name) + len(p0.xs)")
            self.emit(1, "return n")
        self.emit(0, "")


def program(seed):
    """The Baryon program for `seed` and its Python twin."""
    generator = Generator(seed)
    generator.function("f", False)
    generator.function("g", True)
    body = "\n".join(generator.lines)
    baryon = BARYON_PRELUDE + body + "\n" + MAIN
    twin = body.replace("o0: str | None = None", "o0 = None")
    twin = re.sub(r"def (\w+)\(k: i64\) -> [^\n]*:", r"def \1(k):", twin)
    python = PYTHON_PRELUDE + twin + "\n" + MAIN + "main()\n"
    return baryon, python

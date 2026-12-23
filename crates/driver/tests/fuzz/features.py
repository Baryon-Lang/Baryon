"""Features combined with one another, against CPython: a struct with `__del__` and its own
`copy`, unions, optionals, generic structs and functions, `InOut` and `Owned` parameters,
tuples, dicts and lists of lists, `with`, a user iterator, `Callable` arguments, default
arguments, comprehensions, errors, and subscript assignments whose `@property` key or index
reads a value moved by the same statement (including narrowed optionals), all mixed at random
in a few functions and `main`.

The prelude, [`features_prelude.byn`](features_prelude.byn), declares the types and helpers the
programs use. The twin runs that same prelude as Python, through the shims in
[`features_shims.py`](features_shims.py), so Baryon and Python run one source. Every `Tk`
prints `new <id>` when made and `del <id>` when dropped. Python drops values at other times,
so `del` lines are left out of the comparison (`normalize`); instead every id made must be
dropped exactly once in the Baryon program, and it must drop as many `Wrap`s as the twin makes
(`check`). The generator keeps track of which variables hold a value, so its programs pass the
checker. It found T1 to T12 in the 0.4.0 hunt.

The statements are in [`features_values.py`](features_values.py),
[`features_more.py`](features_more.py), [`features_flow.py`](features_flow.py) and
[`features_statements.py`](features_statements.py).
"""

import collections
import os
import random

from features_statements import Statements

HERE = os.path.dirname(os.path.abspath(__file__))

with open(os.path.join(HERE, "features_prelude.byn"), encoding="utf-8") as _file:
    PRELUDE = _file.read()
    """The types and helpers every program uses, in Baryon, which the twin also runs."""

with open(os.path.join(HERE, "features_shims.py"), encoding="utf-8") as _file:
    _HEAD, _, _OVERRIDES = _file.read().partition("# --- after the prelude ---\n")


class Function:
    """A generated function: its name, `(name, kind, mode)` parameters, result kind (`None`
    for none) and whether it raises `Boom`."""

    def __init__(self, name, parameters, result, fallible):
        self.name = name
        self.parameters = parameters
        self.result = result
        self.fallible = fallible


class Writer(Statements):
    """Writes one program. Holds the seed's random numbers, the next id for a new `Tk`, and the
    functions written so far, which later code may call."""

    def __init__(self, seed):
        self.random = random.Random(seed)
        self.last_id = 0
        self.functions = []

    def next_id(self):
        """A new number, used as a `Tk`'s id so every value made can be told apart."""
        self.last_id += 1
        return self.last_id

    def function(self, index):
        """The lines of the function `f<index>`: one to three parameters of random kinds and
        modes, a random body, maybe an early return, and its result."""
        r = self.random
        parameters = []
        for number in range(r.randint(1, 3)):
            mode = r.choice(["borrow", "inout", "owned"])
            kind = r.choice(self.IN_OUT) if mode == "inout" else r.choice(list(self.KINDS))
            if mode == "owned" and kind == "I":
                mode = "borrow"
            parameters.append((f"p{number}", kind, mode))
        result = r.choice([None, "I", "T", "LT", "OT", "U", "W", "P", "DT", "BX", "S"])
        fallible = r.random() < 0.4
        function = Function(f"f{index}", parameters, result, fallible)
        scope = self.scope(fallible=fallible)
        scope.result = result
        for name, kind, mode in parameters:
            scope.variables[name] = kind
            if mode == "borrow":
                scope.frozen.add(name)
            if mode == "inout":
                scope.no_move.add(name)
        spelled = {"borrow": "{}", "inout": "InOut[{}]", "owned": "Owned[{}]"}
        signature = ", ".join(
            f"{name}: " + spelled[mode].format(self.KINDS[kind]) for name, kind, mode in parameters
        )
        returned = self.KINDS[result] if result else "None"
        if fallible:
            returned = f"Raises[{returned}, Boom]"
        out = [f"def f{index}({signature}) -> {returned}:"]
        count = r.randint(3, 9)
        early = r.randrange(count) if r.random() < 0.4 else -1
        for number in range(count):
            if number == early:
                out.append(f"    if {self.condition(scope)}:")
                if result is None:
                    out.append("        return")
                else:
                    out.append(f"        return {self.value(self.scope(scope), result)}")
            else:
                self.statement(scope, out, 1)
        if result is not None:
            out.append(f"    return {self.value(scope, result)}")
        self.functions.append(function)
        return out

    def body(self):
        """Two to five functions, then `main` with 15 to 40 statements."""
        lines = []
        for index in range(self.random.randint(2, 5)):
            lines += self.function(index) + ["", ""]
        out = ["def main():"]
        self.block(self.scope(), out, 1, self.random.randint(15, 40))
        return "\n".join(lines + out) + "\n"


def program(seed):
    """The Baryon program for `seed` and its Python twin."""
    body = Writer(seed).body()
    baryon = PRELUDE + "\n\n" + body
    python = _HEAD + PRELUDE + "\n" + _OVERRIDES + "\n" + body + "\n_quiet[0] = False\nmain()\n"
    return baryon, python


def normalize(output):
    """`output` without the `del` lines, which Python prints at other times than Baryon."""
    return "".join(line for line in output.splitlines(True) if not line.startswith("del"))


def check(output, twin_errors):
    """What is wrong with the Baryon program's `output` beyond its text, or `None`: an id made
    and not dropped exactly once, or a number of `Wrap`s dropped other than the twin made,
    which the twin writes to its standard error as `WRAPS <count>`."""
    balance = collections.Counter()
    for line in output.splitlines():
        words = line.split()
        if len(words) == 2 and words[0] == "new":
            balance[words[1]] += 1
        elif len(words) == 2 and words[0] == "del":
            balance[words[1]] -= 1
    unbalanced = {name: count for name, count in balance.items() if count != 0}
    if unbalanced:
        shown = ", ".join(f"{name}: {count:+d}" for name, count in sorted(unbalanced.items()))
        return f"values made and dropped other than once each (id: made minus dropped): {shown}"
    made = [line.split()[1] for line in twin_errors.splitlines() if line.startswith("WRAPS ")]
    dropped = sum(line.startswith("delw") for line in output.splitlines())
    if made and int(made[-1]) != dropped:
        return f"the twin made {made[-1]} `Wrap`s, and the program dropped {dropped}"
    return None

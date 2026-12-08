"""The kinds of value the `features` generator writes, the scopes it tracks them in, and the
expressions that make, give away and test them. The statements built from these are in
`features_statements.py`."""


class Scope:
    """The variables in scope at one point of a program, and what each may still do.

    A nested block starts from a copy of its parent's scope, so what it moves or defines is
    seen by its parent only where the parent merges it back.
    """

    def __init__(self, random, parent=None, loop=False, fallible=False):
        self.random = random
        self.variables = dict(parent.variables) if parent else {}
        """Each variable's kind, a key of `Values.KINDS`."""
        self.moved = set(parent.moved) if parent else set()
        """Variables moved out, which may not be read until assigned again."""
        self.frozen = set(parent.frozen) if parent else set()
        """Variables that may only be read: read-only parameters and what a loop iterates."""
        self.no_move = set(parent.no_move) if parent else set()
        """Variables that may not be moved or assigned whole: `InOut` parameters."""
        if parent and loop:
            self.outer = set(parent.variables)
        else:
            self.outer = set(parent.outer) if parent else set()
        """Variables from outside the innermost loop, which a pass of it may not move."""
        self.fallible = parent.fallible if parent else fallible
        """Whether a `Boom` raised here is caught or allowed to leave the function."""
        self.in_loop = loop or (parent.in_loop if parent else False)
        self.result = parent.result if parent else "NONE"
        """The function's result kind, `None` for none, or "NONE" in `main`."""
        self.depth = parent.depth + 1 if parent else 0
        self.counter = parent.counter if parent else [0]
        """The counter for new names, shared by every scope of a function."""
        self.revived = parent.revived if parent else []
        """Each variable given a new value after a move, in order, shared like `counter`, so a
        `try` can tell what its body moved even where the body assigned it again."""

    def fresh(self, prefix):
        """A new variable name starting with `prefix`."""
        self.counter[0] += 1
        return f"{prefix}{self.counter[0]}"

    def candidates(self, kind, need):
        """The variables of `kind` usable for `need`: "read", "mut" (changed in place), "move"
        (given away) or "assign" (given a new value)."""
        found = []
        for name, held in self.variables.items():
            if held != kind:
                continue
            if need == "assign":
                if name in self.frozen or name in self.no_move:
                    continue
            else:
                if name in self.moved:
                    continue
                if need in ("mut", "move") and name in self.frozen:
                    continue
                if need == "move" and (name in self.outer or name in self.no_move):
                    continue
            found.append(name)
        return found

    def pick(self, kind, need):
        """A random variable from `candidates`, or `None`."""
        found = self.candidates(kind, need)
        return self.random.choice(found) if found else None

    def define(self, name, kind):
        """Records that `name` now holds a value of `kind`."""
        self.variables[name] = kind
        self.revive(name)

    def revive(self, name):
        """Records that `name` holds a value again, noting it in `revived` if it was moved."""
        if name in self.moved:
            self.revived.append(name)
            self.moved.discard(name)


class Values:
    """Expressions, as a mixin of the generator, which supplies `random` and `next_id`."""

    KINDS = {
        "I": "i64",
        "S": "str",
        "T": "Tk",
        "LT": "list[Tk]",
        "DT": "dict[str, Tk]",
        "OT": "Tk | None",
        "P": "Pair",
        "W": "Wrap",
        "U": "Item",
        "LU": "list[Item]",
        "LOT": "list[Tk | None]",
        "BX": "Box[Tk]",
        "BL": "Box[list[Tk]]",
        "M": "Maker",
        "LS": "list[str]",
        "LL": "list[list[Tk]]",
        "DL": "dict[str, list[Tk]]",
        "OL": "list[Tk] | None",
        "OW": "Wrap | None",
        "LW": "list[Wrap]",
        "TP": "tuple[Tk, str]",
        "SH": "Shelf",
        "FD": "Feed",
    }
    """Each kind of value, by its short code, and its Baryon type. The prelude declares them."""

    OWNED = [kind for kind in KINDS if kind != "I"]
    """The kinds that own memory, so they move."""

    IN_OUT = ["T", "LT", "DT", "P", "W", "LU", "LOT", "BX", "BL", "M"]
    IN_OUT += ["LS", "LL", "DL", "LW", "SH", "FD"]
    """The kinds an `InOut` parameter may have: those Python also changes in place."""

    KEYS = ['"a"', '"b"', '"c"']
    """The keys dict statements use."""

    def scope(self, parent=None, loop=False, fallible=False):
        """A new `Scope`, nested in `parent` if one is given."""
        return Scope(self.random, parent, loop, fallible)

    def fresh_expression(self, scope, kind, depth=0):
        """An expression that builds a new value of `kind`, moving nothing."""
        r = self.random
        k = self.next_id()
        roll = r.random()
        if kind == "I":
            return str(r.randint(0, 9))
        if kind == "S":
            return r.choice(
                [
                    f'"lit{k}"',
                    f'f"s{{{r.randint(1, 99)}}}-{k}"',
                    'cp("copied text that is long enough")',
                ]
            )
        if kind == "T":
            if depth > 1 or roll < 0.5:
                return f"mk({k})"
            if roll < 0.65:
                return f"through({self.fresh_expression(scope, 'T', depth + 1)})"
            if roll < 0.8:
                return f"ident({self.fresh_expression(scope, 'T', depth + 1)})"
            first = self.fresh_expression(scope, "T", depth + 1)
            second = self.fresh_expression(scope, "T", depth + 1)
            return f"pick({first}, {second}, {r.choice(['True', 'False'])})"
        if kind == "LT":
            return r.choice(
                [
                    f"build({r.randint(0, 3)})",
                    f"[mk({k})]",
                    f"[mk({k}), mk({self.next_id()})]",
                    f"wrap_list(mk({k}))",
                    f"chain({r.randint(0, 3)}, build({r.randint(0, 2)}))",
                    f"keep_even(build({r.randint(1, 4)}))",
                ]
            )
        if kind == "OT":
            return r.choice([f"maybe_mk({k})", f"maybe_mk({k * 3})"])
        if kind == "U":
            return r.choice([f"to_item({k})", f'Named("nm{k}", [{k}, 2])'])
        if kind == "W":
            return f'Wrap(maybe_mk({k}), {self.fresh_expression(scope, "LT", 2)}, "w{k}")'
        if kind == "P":
            return f'Pair({self.fresh_expression(scope, "T", depth + 1)}, ["x{k}", "y"], {k})'
        if kind == "DT":
            return r.choice([f'{{"a": mk({k})}}', f'{{"a": mk({k}), "b": mk({self.next_id()})}}'])
        if kind == "LU":
            return f"[to_item({k}), to_item({self.next_id()})]"
        if kind == "LOT":
            return f"[maybe_mk({k}), maybe_mk({self.next_id()})]"
        if kind == "BX":
            return f"Box(mk({k}), 0)"
        if kind == "BL":
            return f"Box(build({r.randint(0, 2)}), 0)"
        if kind == "M":
            return f"Maker({k}, [])"
        if kind == "LS":
            return f'["p{k}", "q"]'
        if kind == "LL":
            return r.choice(
                [
                    f"[build({r.randint(0, 2)}), build({r.randint(0, 2)})]",
                    f"[{self.fresh_expression(scope, 'LT', 2)}]",
                ]
            )
        if kind == "DL":
            return (
                f'{{"a": build({r.randint(0, 2)}), '
                f'"b": {self.fresh_expression(scope, "LT", 2)}}}'
            )
        if kind == "OL":
            return f"maybe_list({k})"
        if kind == "OW":
            return f"maybe_wrap({k})"
        if kind == "LW":
            return f'[{self.fresh_expression(scope, "W", 2)}]'
        if kind == "TP":
            return f'(mk({k}), "tp{k}")'
        if kind == "SH":
            top = self.fresh_expression(scope, "T", depth + 1)
            return f'Shelf({top}, {self.fresh_expression(scope, "LT", 2)}, "sh{k}")'
        if kind == "FD":
            return f"Feed({r.randint(0, 4)}, {k})"
        raise KeyError(kind)

    SHOWN = {
        "I": "{v}",
        "S": "{v}",
        "T": "s_t({v})",
        "LT": "s_lt({v})",
        "DT": "s_dt({v})",
        "OT": "s_ot({v})",
        "P": "s_p({v})",
        "W": "s_w({v})",
        "U": "s_u({v})",
        "LU": "s_lu({v})",
        "LOT": "s_lot({v})",
        "BX": "s_t({v}.item), {v}.count",
        "BL": "s_lt({v}.item), {v}.count",
        "M": "s_lt({v}.made), {v}.base",
        "LS": "{v}",
        "LL": "s_ll({v})",
        "DL": "s_dl({v})",
        "OL": "s_ol({v})",
        "OW": "s_ow({v})",
        "LW": "s_lw({v})",
        "TP": "s_tp({v})",
        "SH": "{v}.show()",
        "FD": "{v}.left, {v}.base",
    }
    """How `print` shows a variable of each kind, through the prelude's `s_` helpers."""

    def value(self, scope, kind, allow_move=True):
        """An expression of `kind` to give away: a live variable, which it moves, a copy, a
        call of a `Maker`, or a new value."""
        r = self.random
        if kind == "I":
            name = scope.pick("I", "read")
            if name and r.random() < 0.5:
                return name
            return self.fresh_expression(scope, "I")
        name = scope.pick(kind, "move") if allow_move else None
        if name and r.random() < 0.6:
            scope.moved.add(name)
            return name
        if kind == "T":
            name = scope.pick("T", "read")
            if name and r.random() < 0.3:
                return f"{name}.copy()"
            maker = scope.pick("M", "mut")
            if maker and r.random() < 0.2:
                return f"{maker}({r.randint(1, 9)})"
        return self.fresh_expression(scope, kind)

    def condition(self, scope):
        """A `bool` expression over the live variables."""
        r = self.random
        roll = r.random()
        name = scope.pick("I", "read")
        if name and roll < 0.4:
            return f"{name} % {r.randint(2, 3)} == {r.randint(0, 1)}"
        items = scope.pick("LT", "read")
        if items and roll < 0.7:
            return f"len({items}) > {r.randint(0, 2)}"
        optional = scope.pick("OT", "read")
        if optional and roll < 0.85:
            return f"peek({optional}) > {r.randint(0, 5)}"
        return r.choice(["True", "False"])

    def place(self, scope, kind, need):
        """A place of `kind`: a variable, or for "mut" and "read" a field of one."""
        found = list(scope.candidates(kind, need))
        if need in ("mut", "read"):
            fields = {
                "T": [("P", ".a"), ("BX", ".item")],
                "LT": [("W", ".items"), ("BL", ".item"), ("M", ".made")],
                "LS": [("P", ".b")],
            }
            for holder, field in fields.get(kind, []):
                found += [name + field for name in scope.candidates(holder, need)]
        return self.random.choice(found) if found else None

    def statement(self, scope, out, indent):
        """Appends one random statement, possibly compound, to `out`. Each operation in
        `OPERATIONS` returns whether it wrote one; after 30 that did not, `pass`."""

        def put(line):
            out.append("    " * indent + line)

        for _ in range(30):
            self.random.random()
            operation = self.random.choice(self.OPERATIONS)
            if operation(self, scope, put, out, indent):
                return
        put("pass")

    def block(self, scope, out, indent, count):
        """Appends `count` statements."""
        for _ in range(count):
            self.statement(scope, out, indent)

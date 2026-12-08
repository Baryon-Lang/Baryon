"""The statements of the `features` generator that work on nested containers, write
expressions, use the prelude's `Shelf`, `Feed`, `Callable` and default arguments, and call
generic functions."""

from features_values import Values

ELEMENTS = {"LT": "T", "LU": "U", "LOT": "OT", "LW": "W", "LL": "LT"}
"""Each list kind the generic statements use, and the kind of its elements."""


class More(Values):
    """Operations, as a mixin of the generator. Each returns whether it wrote a statement."""

    def change_nested(self, scope, put, out, indent):
        """Changes a list of lists, a dict of lists, an optional list or `Wrap`, a list of
        `Wrap`s, a tuple, a `Wrap`, a `Pair` or a `Tk`."""
        r = self.random
        inner = "    " * (indent + 1)
        choice = r.randrange(12)
        if choice == 0:
            lists = scope.pick("LL", "mut")
            if not lists:
                return False
            index = r.randint(0, 1)
            if r.random() < 0.3:
                put(f"{lists}.append({self.value(scope, 'LT')})")
            else:
                put(f"if len({lists}) > {index}:")
                element = f"{lists}[{index}]"
                options = [
                    f"{element}.append(mk({self.next_id()}))",
                    f"grow({element}, {self.next_id()})",
                    f"{element} = build({r.randint(0, 2)})",
                    f"rotate({element})",
                    f"reset_list({element}, {self.next_id()})",
                    f"print(s_lt({element}))",
                ]
                out.append(inner + r.choice(options))
        elif choice == 1:
            lists = scope.pick("LL", "mut")
            if not lists:
                return False
            name = scope.fresh("v")
            put(f"if len({lists}) > 0:")
            out.append(inner + f"{name} = {lists}.pop()")
            options = [
                f'print("popped", s_lt({name}))',
                f"print(drain({name}))",
                f"{lists}.append(keep_even({name}))",
            ]
            out.append(inner + r.choice(options))
        elif choice == 2:
            table = scope.pick("DL", "mut")
            if not table:
                return False
            key = r.choice(self.KEYS)
            entry = f"{table}[{key}]"
            case = r.randrange(5)
            if case == 0:
                put(f"{entry} = {self.value(scope, 'LT')}")
            elif case == 1:
                put(f"if {key} in {table}:")
                options = [
                    f"{entry}.append(mk({self.next_id()}))",
                    f"grow({entry}, {self.next_id()})",
                    f"rotate({entry})",
                    f"reset_list({entry}, {self.next_id()})",
                ]
                out.append(inner + r.choice(options))
            elif case == 2:
                name = scope.fresh("v")
                put(f"if {key} in {table}:")
                out.append(inner + f"{name} = {table}.pop({key})")
                out.append(inner + f'print("popped", s_lt({name}))')
            elif case == 3:
                put(f"if {key} in {table}:")
                out.append(inner + f"del {entry}")
            else:
                put(f"{table}.clear()")
        elif choice == 3:
            optional = scope.pick("OL", "mut")
            if not optional:
                return False
            put(f"if {optional} is not None:")
            options = [
                f"{optional}.append(mk({self.next_id()}))",
                f"grow({optional}, {self.next_id()})",
                f'print("has", s_lt({optional}))',
                f"rotate({optional})",
            ]
            out.append(inner + r.choice(options))
        elif choice == 4:
            optional = scope.pick("OW", "mut")
            if not optional:
                return False
            put(f"if {optional} is not None:")
            options = [
                f"fill_wrap({optional}, {self.next_id()})",
                f"{optional}.inner = mk({self.next_id()})",
                f'{optional}.label += "o"',
                f"{optional}.items.append(mk({self.next_id()}))",
                f'print("has", s_w({optional}))',
            ]
            out.append(inner + r.choice(options))
        elif choice == 5:
            wraps = scope.pick("LW", "mut")
            if not wraps:
                return False
            index = r.randint(0, 1)
            if r.random() < 0.3:
                put(f"{wraps}.append({self.value(scope, 'W')})")
            else:
                put(f"if len({wraps}) > {index}:")
                element = f"{wraps}[{index}]"
                options = [
                    f"fill_wrap({element}, {self.next_id()})",
                    f"{element}.inner = maybe_mk({self.next_id()})",
                    f'{element}.label += "l"',
                    f"{element}.items.append(mk({self.next_id()}))",
                    f"{element} = {self.fresh_expression(scope, 'W', 2)}",
                    f"merge({element}, {self.fresh_expression(scope, 'W', 2)})",
                ]
                out.append(inner + r.choice(options))
        elif choice == 6:
            wraps = scope.pick("LW", "mut")
            if not wraps:
                return False
            name = scope.fresh("v")
            put(f"if len({wraps}) > 0:")
            out.append(inner + f"{name} = {wraps}.pop()")
            options = [f'print("popped", s_w({name}))', f'{name}.label += "p"']
            options.append(f"{wraps}.append({name})")
            out.append(inner + r.choice(options))
        elif choice == 7:
            pair = scope.pick("TP", "move")
            if not pair:
                return False
            first, second = scope.fresh("v"), scope.fresh("s")
            scope.moved.add(pair)
            put(f"{first}, {second} = {pair}")
            scope.define(first, "T")
            scope.define(second, "S")
        elif choice == 8:
            wrap = scope.pick("W", "mut")
            if not wrap:
                return False
            other = self.value(scope, "W")
            if other == wrap:
                scope.moved.discard(wrap)
                other = self.fresh_expression(scope, "W", 2)
            put(f"merge({wrap}, {other})")
        elif choice == 9:
            wrap = scope.pick("W", "mut")
            if not wrap:
                return False
            options = [
                f"{wrap}.items.append({self.value(scope, 'T')})",
                f"grow({wrap}.items, {self.next_id()})",
                f"{wrap}.items = {self.value(scope, 'LT')}",
                f'{wrap}.label = "relabel"',
            ]
            put(r.choice(options))
        elif choice == 10:
            pair = scope.pick("P", "mut")
            if not pair:
                return False
            options = [
                f'{pair}.b = ["n1", "n2"]',
                f'{pair}.a.tag += "p"',
                f'{pair}.a.tag = "short"',
            ]
            put(r.choice(options))
        else:
            tk = scope.pick("T", "mut")
            if not tk:
                return False
            options = [
                f'{tk}.tag = "replaced tag text that is long enough for the heap"',
                f'{tk}.tag = {tk}.tag + "y"',
            ]
            put(r.choice(options))
        return True

    def expression(self, scope, put, out, indent):
        """A new variable from a conditional, a comprehension, a temporary that is popped,
        taken or copied, a tuple, or a swap; or a print of temporaries."""
        r = self.random
        choice = r.randrange(13)
        k = self.next_id()
        if choice == 0:
            name = scope.fresh("v")
            first = self.value(scope, "T")
            test = self.condition(scope)
            put(f"{name} = {first} if {test} else {self.value(scope, 'T')}")
            scope.define(name, "T")
        elif choice == 1:
            name = scope.fresh("v")
            put(f"{name} = [mk({k} + j) for j in range({r.randint(0, 3)})]")
            scope.define(name, "LT")
        elif choice == 2:
            items = self.place(scope, "LT", "read")
            if not items:
                return False
            name = scope.fresh("v")
            put(f"{name} = [e.copy() for e in {items} if e.id % 2 == {r.randint(0, 1)}]")
            scope.define(name, "LT")
        elif choice == 3:
            name = scope.fresh("v")
            put(f'{name} = {{f"k{{j}}": mk({k} + j) for j in range({r.randint(0, 3)})}}')
            scope.define(name, "DT")
        elif choice == 4:
            name = scope.fresh("v")
            inner = f"[mk({k} + i + j) for j in range({r.randint(0, 2)})]"
            put(f"{name} = [{inner} for i in range({r.randint(0, 2)})]")
            scope.define(name, "LL")
        elif choice == 5:
            name = scope.fresh("v")
            put(f"{name} = build({r.randint(1, 3)}).pop()")
            scope.define(name, "T")
        elif choice == 6:
            name = scope.fresh("v")
            put(f"{name} = Box({self.value(scope, 'T')}, 0).take()")
            scope.define(name, "T")
        elif choice == 7:
            name = scope.fresh("v")
            entries = f'{{"a": {self.value(scope, "T")}, "b": mk({k})}}'
            put(f"{name} = {entries}.pop({r.choice(self.KEYS[:2])})")
            scope.define(name, "T")
        elif choice == 8:
            options = [
                f"print(len(build({r.randint(0, 3)})), s_t(build(2)[{r.randint(0, 1)}]))",
                f"print(eat(build({r.randint(1, 3)}).pop()))",
                f'print(f"{{s_t(mk({k}))}}", s_ot(maybe_mk({k})))',
            ]
            put(r.choice(options))
        elif choice == 9:
            name = scope.fresh("v")
            put(f"{name} = wrap_list({self.value(scope, 'T')})[0].copy()")
            scope.define(name, "T")
        elif choice == 10:
            first, second = scope.fresh("v"), scope.fresh("v")
            put(f"{first}, {second} = two({k})")
            scope.define(first, "T")
            scope.define(second, "LT")
        elif choice == 11:
            movable = list(scope.candidates("T", "move"))
            if len(movable) < 2:
                return False
            first, second = r.sample(movable, 2)
            put(f"{first}, {second} = {second}, {first}")
        else:
            table = scope.pick("DT", "read")
            if not table:
                return False
            name = scope.fresh("v")
            put(f"{name} = [e.copy() for k, e in {table}.items()]")
            scope.define(name, "LT")
        return True

    def more(self, scope, put, out, indent):
        """Uses a `Shelf`, iterates a `Feed`, passes a `Callable`, a `Show` list or default
        arguments, or copies a list in a comprehension."""
        r = self.random
        choice = r.randrange(13)
        k = self.next_id()
        if choice == 0:
            shelf = scope.pick("SH", "mut")
            if not shelf:
                return False
            name = scope.fresh("n")
            put(f"{name} = {shelf}.push({self.value(scope, 'T')})")
            scope.define(name, "I")
        elif choice == 1:
            shelf = scope.pick("SH", "mut")
            if not shelf:
                return False
            other = self.value(scope, "SH")
            if other == shelf:
                scope.moved.discard(shelf)
                other = self.fresh_expression(scope, "SH", 2)
            options = [
                f"{shelf}.take_from({other})",
                f"{shelf}.clear()",
                f"{shelf}.top = {self.fresh_expression(scope, 'T')}",
                f'{shelf}.name += "n"',
                f"touch({shelf}.top)",
                f"grow({shelf}.rest, {k})",
            ]
            put(r.choice(options))
        elif choice == 2:
            shelf = scope.pick("SH", "move")
            if not shelf:
                return False
            name = scope.fresh("v")
            scope.moved.add(shelf)
            if r.random() < 0.5:
                put(f"{name} = {shelf}.into_top()")
                scope.define(name, "T")
            else:
                put(f"{name} = {shelf}.into_rest()")
                scope.define(name, "LT")
        elif choice == 3:
            name = scope.fresh("v")
            shelf = self.fresh_expression(scope, "SH", 2)
            put(f"{name} = {shelf}.{r.choice(['into_top', 'into_rest'])}()")
            scope.define(name, "T" if out[-1].endswith("into_top()") else "LT")
        elif choice in (4, 5):
            if scope.depth > 2:
                return False
            feed = None
            if choice == 5:
                feed = scope.pick("FD", "mut")
                if not feed:
                    return False
            name = scope.fresh("t")
            iterated = feed or f"Feed({r.randint(0, 3)}, {k})"
            put(f"for {name} in {iterated}:")
            body = self.scope(scope, loop=True)
            if feed:
                body.frozen.add(feed)
            body.define(name, "T")
            self.block(body, out, indent + 1, r.randint(1, 3))
        elif choice == 6:
            items = self.place(scope, "LT", "mut")
            if not items:
                return False
            extra = self.value(scope, "T")
            put(f"print(keep_showing({items}, {extra}, {r.choice(['True', 'False'])}))")
        elif choice == 7:
            items = self.place(scope, "LT", "read")
            if not items:
                return False
            put(f"print(tally({r.choice(['tk_id', 'tk_len'])}, {items}))")
        elif choice == 8:
            name = scope.fresh("n")
            options = [
                f"dflt({r.randint(0, 5)})",
                f"dflt({r.randint(0, 5)}, {self.value(scope, 'T')})",
                f"dflt({r.randint(0, 5)}, {self.value(scope, 'T')}, {self.value(scope, 'LT')})",
                f"dflt({r.randint(0, 5)}, xs={self.value(scope, 'LT')})",
            ]
            put(f"{name} = " + r.choice(options))
            scope.define(name, "I")
        elif choice == 9:
            feed = scope.pick("FD", "mut")
            if not feed:
                return False
            put(r.choice([f"{feed}.left += 1", f"{feed}.left = {r.randint(0, 3)}"]))
        elif choice == 10:
            items = scope.pick("LU", "mut")
            if not items:
                return False
            put(f"print(tally(tk_id, [mk({k})]), s_lu({items}))")
        elif choice == 11:
            shelf = scope.pick("SH", "read")
            if not shelf:
                return False
            rest = f"{shelf}.rest"
            put(f"print(tally(tk_len, {rest}), show_all({rest}), s_t({shelf}.top))")
        else:
            name = scope.fresh("v")
            put(f"{name} = [e.copy() for e in {self.fresh_expression(scope, 'LT', 2)}]")
            scope.define(name, "LT")
        return True

    def generic(self, scope, put, out, indent):
        """Calls the prelude's generic functions, `wrap_list`, `last_or`, `swap_last`, `pick`
        and `ident`, and the generic struct `Box`, on lists of several element kinds."""
        r = self.random
        choice = r.randrange(6)
        kind = r.choice(list(ELEMENTS))
        element = ELEMENTS[kind]
        if choice == 0:
            name = scope.fresh("v")
            given = self.value(scope, element)
            annotated = r.random() < 0.5 or kind in ("LOT", "LU")
            annotation = f": {self.KINDS[kind]}" if annotated else ""
            new = not given.startswith(("v", "p", "t", "o", "u"))
            if "Named(" in given or (kind in ("LOT", "LU") and new):
                return False
            put(f"{name}{annotation} = wrap_list({given})")
            scope.define(name, kind)
        elif choice == 1:
            items = scope.pick(kind, "mut")
            if not items:
                return False
            given = self.value(scope, element)
            built = given.startswith(("mk(", "through(", "ident(", "pick("))
            if given == items or "Named(" in given or (element in ("OT", "U") and built):
                return False
            name = scope.fresh("v")
            put(f"{name} = {r.choice(['last_or', 'swap_last'])}({items}, {given})")
            scope.define(name, element)
        elif choice == 2:
            kind = r.choice(["T", "LT", "U", "OT", "W", "P", "DT", "SH", "LL", "TP"])
            first, second = self.value(scope, kind), self.value(scope, kind)
            if first == second or "Named(" in first + second:
                return False
            if kind in ("U", "OT") and first.isidentifier():
                # The first argument fixes `T` (docs/reference/generics.md), and a union
                # variable given a `Tk` since it was declared holds a `Tk` there, so `T` would
                # be `Tk` and the second argument the wrong type.
                return False
            name = scope.fresh("v")
            annotation = f": {self.KINDS[kind]}" if kind in ("U", "OT") else ""
            put(f"{name}{annotation} = pick({first}, {second}, {self.condition(scope)})")
            scope.define(name, kind)
        elif choice == 3:
            kinds = ["LT", "U", "OT", "W", "P", "DT", "SH", "LL", "TP", "LW", "LOT", "DL"]
            kind = r.choice(kinds + ["OL", "OW"])
            name = scope.fresh("v")
            annotation = f": {self.KINDS[kind]}" if kind in ("U", "OT", "OL", "OW") else ""
            put(f"{name}{annotation} = ident({self.value(scope, kind)})")
            scope.define(name, kind)
        elif choice == 4:
            name = scope.fresh("v")
            put(f"{name} = Box({self.value(scope, 'LT')}, 0)")
            scope.define(name, "BL")
        else:
            box = scope.pick("BL", "mut")
            if not box:
                return False
            options = [
                f"grow({box}.item, {self.next_id()})",
                f"rotate({box}.item)",
                f"{box}.item.append({self.value(scope, 'T')})",
                f"reset_list({box}.item, {self.next_id()})",
            ]
            put(r.choice(options))
        return True

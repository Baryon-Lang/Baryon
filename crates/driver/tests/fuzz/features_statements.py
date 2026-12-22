"""The statements of the `features` generator that make, show, give away and change values.
The control flow and calls are in `features_flow.py`. Each operation appends one statement,
possibly compound, and returns whether it wrote one; `OPERATIONS` weighs them."""

from features_flow import Flow


class Statements(Flow):
    """The operations, as a mixin of the generator."""

    def new_variable(self, scope, put, out, indent):
        """A new variable of a random kind, annotated where the checker needs it."""
        r = self.random
        kind = r.choice(list(self.KINDS))
        name = scope.fresh("v")
        if r.random() < 0.3:
            expression = self.value(scope, kind)
        else:
            expression = self.fresh_expression(scope, kind)
        needs = ("OT", "U", "LU", "LOT", "LS", "DT", "OL", "OW", "LL", "DL", "LW")
        annotated = kind in needs or r.random() < 0.15
        annotation = f": {self.KINDS[kind]}" if annotated else ""
        put(f"{name}{annotation} = {expression}")
        scope.define(name, kind)
        return True

    def show(self, scope, put, out, indent):
        """Prints a live variable."""
        live = [(name, kind) for name, kind in scope.variables.items() if name not in scope.moved]
        if not live:
            return False
        name, kind = self.random.choice(live)
        put(f'print("{name}", {self.SHOWN[kind].format(v=name)})')
        return True

    def assign(self, scope, put, out, indent):
        """Gives a variable a new value, sometimes one made from its old value."""
        r = self.random
        kind = r.choice(self.OWNED)
        name = scope.pick(kind, "assign")
        if not name:
            return False
        was_moved = name in scope.moved
        from_itself = not was_moved and name not in scope.outer and name not in scope.no_move
        if kind == "T" and from_itself and r.random() < 0.3:
            expression = r.choice(
                [
                    f"through({name})",
                    f"ident({name})",
                    f"pick({name}, mk({self.next_id()}), {r.choice(['True', 'False'])})",
                    f"pick(mk({self.next_id()}), {name}, {r.choice(['True', 'False'])})",
                ]
            )
        elif kind == "LT" and from_itself and r.random() < 0.3:
            expression = r.choice(
                [f"chain({r.randint(0, 2)}, {name})", f"keep_even({name})", f"ident({name})"]
            )
        elif kind in ("OT", "U", "W", "P", "DT", "LU") and from_itself and r.random() < 0.2:
            expression = f"ident({name})"
        elif kind == "OT" and r.random() < 0.3:
            expression = r.choice(["None", f"mk({self.next_id()})"])
        elif kind == "U" and r.random() < 0.3:
            expression = f"mk({self.next_id()})"
        else:
            expression = self.value(scope, kind)
            if expression == name:
                expression = self.fresh_expression(scope, kind)
        if name in scope.outer and name in scope.moved:
            return False
        put(f"{name} = {expression}")
        scope.revive(name)
        return True

    def give_away(self, scope, put, out, indent):
        """Moves a value into a container, a field, or a function that takes it."""
        r = self.random
        choice = r.randrange(14)
        if choice == 0:
            items = self.place(scope, "LT", "mut")
            if not items:
                return False
            put(f"{items}.append({self.value(scope, 'T')})")
        elif choice == 1:
            table = scope.pick("DT", "mut")
            if not table:
                return False
            put(f"{table}[{r.choice(self.KEYS)}] = {self.value(scope, 'T')}")
        elif choice == 2:
            wrap = scope.pick("W", "mut")
            if not wrap:
                return False
            options = [self.value(scope, "T"), self.value(scope, "OT"), "None"]
            put(f"{wrap}.inner = {r.choice(options)}")
        elif choice == 3:
            pair = scope.pick("P", "mut")
            if not pair:
                return False
            put(f"{pair}.a = {self.value(scope, 'T')}")
        elif choice == 4:
            items = scope.pick("LU", "mut")
            if not items:
                return False
            put(f"{items}.append({r.choice([self.value(scope, 'U'), self.value(scope, 'T')])})")
        elif choice == 5:
            items = scope.pick("LOT", "mut")
            if not items:
                return False
            options = [self.value(scope, "OT"), self.value(scope, "T"), "None"]
            put(f"{items}.append({r.choice(options)})")
        elif choice == 6:
            box = scope.pick("BX", "mut")
            if not box:
                return False
            put(f"{box}.put({self.value(scope, 'T')})")
        elif choice == 7:
            box = scope.pick("BL", "mut")
            if not box:
                return False
            put(f"{box}.put({self.value(scope, 'LT')})")
        elif choice == 8:
            name = scope.fresh("n")
            put(f"{name} = eat({self.value(scope, 'T')})")
            scope.define(name, "I")
        elif choice == 9:
            name = scope.fresh("n")
            put(f"{name} = drain({self.value(scope, 'LT')})")
            scope.define(name, "I")
        elif choice == 10:
            name = scope.fresh("n")
            given = r.choice([self.value(scope, "OT"), self.value(scope, "T")])
            put(f"{name} = absorb({given})")
            scope.define(name, "I")
        elif choice == 11:
            items = self.place(scope, "LS", "mut")
            if not items:
                return False
            put(f"{items}.append({self.value(scope, 'S')})")
        else:
            kind, result = ("BX", "T") if choice == 12 else ("BL", "LT")
            box = scope.pick(kind, "move")
            if not box:
                return False
            name = scope.fresh("v")
            scope.moved.add(box)
            put(f"{name} = {box}.take()")
            scope.define(name, result)
        return True

    def change(self, scope, put, out, indent):
        """Changes a value in place: a `Tk`, a list of them and its elements, a dict, a
        `Wrap`, a `Pair`, a list of optionals or items, a `Maker`, an optional, a number or a
        string."""
        r = self.random
        inner = "    " * (indent + 1)
        choice = r.randrange(16)
        if choice == 0:
            tk = self.place(scope, "T", "mut")
            if not tk:
                return False
            put(r.choice([f"touch({tk})", f'{tk}.tag += "x"', f"reset_tk({tk}, {self.next_id()})"]))
        elif choice == 1:
            items = self.place(scope, "LT", "mut")
            if not items:
                return False
            options = [
                f"grow({items}, {self.next_id()})",
                f"rotate({items})",
                f"reset_list({items}, {self.next_id()})",
                f"{items}.append(mk({self.next_id()}))",
            ]
            put(r.choice(options))
        elif choice == 2:
            items = self.place(scope, "LT", "mut")
            if not items:
                return False
            index = r.randint(0, 2)
            put(f"if len({items}) > {index}:")
            element = f"{items}[{index}]"
            options = [
                f"{element} = {self.fresh_expression(scope, 'T')}",
                f"touch({element})",
                f'{element}.tag += "e"',
                f"print(s_t({element}))",
                f"reset_tk({element}, {self.next_id()})",
            ]
            out.append(inner + r.choice(options))
        elif choice == 3:
            items = self.place(scope, "LT", "mut")
            if not items:
                return False
            name = scope.fresh("v")
            options = [
                f"last_or({items}, mk({self.next_id()}))",
                f"swap_last({items}, mk({self.next_id()}))",
            ]
            put(f"{name} = {r.choice(options)}")
            scope.define(name, "T")
        elif choice == 4:
            items = self.place(scope, "LT", "mut")
            if not items:
                return False
            name = scope.fresh("t")
            put(f"if len({items}) > 0:")
            out.append(inner + f"{name} = {items}.pop()")
            options = [
                f'print("popped", s_t({name}))',
                f"{items}.append(through({name}))",
                f"print(eat({name}))",
            ]
            out.append(inner + r.choice(options))
        elif choice == 5:
            return self.change_dict(scope, put, out, indent)
        elif choice == 6:
            wrap = scope.pick("W", "mut")
            if not wrap:
                return False
            options = [
                f"fill_wrap({wrap}, {self.next_id()})",
                f"{wrap}.inner = maybe_mk({self.next_id()})",
                f'{wrap}.label += "x"',
                f"{wrap}.inner = None",
            ]
            put(r.choice(options))
        elif choice == 7:
            pair = scope.pick("P", "mut")
            if not pair:
                return False
            put(r.choice([f"{pair}.n += 1", f'{pair}.b.append("z")', f"touch({pair}.a)"]))
        elif choice == 8:
            items = scope.pick("LOT", "mut")
            if not items:
                return False
            index = r.randint(0, 2)
            put(f"if len({items}) > {index}:")
            options = [
                f"{items}[{index}] = None",
                f"{items}[{index}] = mk({self.next_id()})",
                f"{items}[{index}] = maybe_mk({self.next_id()})",
            ]
            out.append(inner + r.choice(options))
        elif choice in (9, 10):
            kind, prefix, shown = ("LOT", "o", "s_ot({})") if choice == 9 else ("LU", "u", "")
            items = scope.pick(kind, "mut")
            if not items:
                return False
            name = scope.fresh(prefix)
            put(f"if len({items}) > 0:")
            out.append(inner + f"{name} = {items}.pop()")
            if choice == 9:
                out.append(inner + f'print("popped", {shown.format(name)})')
            else:
                out.append(inner + f'print("popped", s_u({name}), weigh({name}))')
        elif choice == 11:
            maker = scope.pick("M", "mut")
            if not maker:
                return False
            name = scope.fresh("v")
            put(f"{name} = {maker}({r.randint(1, 9)})")
            scope.define(name, "T")
        elif choice == 12:
            optional = scope.pick("OT", "mut")
            if not optional:
                return False
            put(f"if {optional} is not None:")
            options = [
                f'{optional}.tag += "o"',
                f'print("has", s_t({optional}))',
                f"touch({optional})",
            ]
            out.append(inner + r.choice(options))
        elif choice == 13:
            number = scope.pick("I", "assign")
            if not number or number in scope.moved:
                return False
            items = self.place(scope, "LT", "read")
            options = [f"{number} += 1", f"{number} = {number} * 2 + 1"]
            options += [f"{number} = len({items})"] if items else []
            put(r.choice(options))
        elif choice == 14:
            pair = scope.pick("P", "mut")
            if not pair or pair in scope.outer:
                return False
            name = scope.fresh("v")
            put(f"{name} = {pair}.a.copy()")
            scope.define(name, "T")
        else:
            text = scope.pick("S", "assign")
            if not text or text in scope.moved:
                return False
            put(f'{text} += "+"')
        return True

    def change_dict(self, scope, put, out, indent):
        """Pops, deletes, clears, changes or sets an entry of a `dict[str, Tk]`."""
        r = self.random
        inner = "    " * (indent + 1)
        table = scope.pick("DT", "mut")
        if not table:
            return False
        key = r.choice(self.KEYS)
        name = scope.fresh("t")
        choice = r.randrange(6)
        if choice == 0:
            put(f"if {key} in {table}:")
            out.append(inner + f"{name} = {table}.pop({key})")
            out.append(inner + f'print("popped", s_t({name}))')
        elif choice == 1:
            fallback = scope.fresh("fb")
            put(f"{fallback} = {self.fresh_expression(scope, 'T')}")
            put(f"{name} = {table}.pop({key}, {fallback})")
            scope.define(name, "T")
            scope.define(fallback, "T")
            scope.moved.add(fallback)
        elif choice == 2:
            put(f"if {key} in {table}:")
            out.append(inner + f"del {table}[{key}]")
        elif choice == 3:
            put(f"{table}.clear()")
        elif choice == 4:
            put(f"if {key} in {table}:")
            entry = f"{table}[{key}]"
            options = [
                f"touch({entry})",
                f'{entry}.tag += "d"',
                f"reset_tk({entry}, {self.next_id()})",
            ]
            out.append(inner + r.choice(options))
        else:
            put(f"{table}[{key}] = mk({self.next_id()})")
        return True

    OPERATIONS = (
        [new_variable] * 5
        + [show] * 5
        + [assign] * 4
        + [give_away] * 6
        + [change] * 8
        + [Flow.change_nested] * 6
        + [Flow.gate]
        + [Flow.leave] * 3
        + [Flow.narrow_and_move]
        + [Flow.move_by_property] * 3
        + [Flow.expression] * 6
        + [Flow.more] * 7
        + [Flow.generic] * 5
        + [Flow.branch] * 2
        + [Flow.loop] * 2
        + [Flow.drain_loop]
        + [Flow.try_statement] * 2
        + [Flow.fallible] * 2
        + [Flow.call_function] * 4
    )
    """Every operation, as many times as its weight, in the order the 0.4.0 hunt used, with
    `move_by_property` added for issue #2096 (roadmap 1.100)."""

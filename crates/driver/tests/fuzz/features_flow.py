"""The control flow of the `features` generator: `with`, early exits, `if`, `for`, `while`,
`try` and the statements that may raise, and calls of the functions it wrote earlier."""

from features_more import More


class Flow(More):
    """Operations, as a mixin of the generator. Each returns whether it wrote a statement.

    A nested block works on its own scope. What it moves is merged back into the enclosing
    scope afterwards, for the variables that scope knows, so a value moved on any path counts
    as moved after the statement.
    """

    def gate(self, scope, put, out, indent):
        """A `with Gate(...) as g:` block, which runs `__enter__` and `__exit__`."""
        if scope.depth > 2:
            return False
        r = self.random
        name = scope.fresh("g")
        put(f"with Gate({self.value(scope, 'T')}, []) as {name}:")
        body = self.scope(scope)
        options = [
            f'print("in gate", s_t({name}.held))',
            f"touch({name}.held)",
            f'{name}.notes.append("n")',
        ]
        out.append("    " * (indent + 1) + r.choice(options))
        self.block(body, out, indent + 1, r.randint(0, 2))
        scope.moved |= body.moved & set(scope.variables)
        return True

    def leave(self, scope, put, out, indent):
        """A conditional `break`, `continue` or early `return`, with whatever is alive."""
        r = self.random
        roll = r.random()
        inner = "    " * (indent + 1)
        if scope.in_loop and roll < 0.6:
            put(f"if {self.condition(scope)}:")
            out.append(inner + r.choice(["break", "continue"]))
            return True
        if scope.result != "NONE" and scope.depth > 0:
            put(f"if {self.condition(scope)}:")
            body = self.scope(scope)
            if scope.result is None:
                out.append(inner + "return")
            else:
                given = self.value(body, scope.result, allow_move=not scope.in_loop)
                out.append(inner + f"return {given}")
            return True
        return False

    def narrow_and_move(self, scope, put, out, indent):
        """`if o is not None:` and then moves `o`, narrowed to a `Tk`, somewhere."""
        optional = scope.pick("OT", "move")
        if not optional:
            return False
        put(f"if {optional} is not None:")
        items = self.place(scope, "LT", "mut")
        table = scope.pick("DT", "mut")
        options = [f"print(eat({optional}))", f'print("moved", s_t(through({optional})))']
        if items:
            options.append(f"{items}.append({optional})")
        if table:
            options.append(f'{table}["n"] = {optional}')
        out.append("    " * (indent + 1) + self.random.choice(options))
        scope.moved.add(optional)
        return True

    def move_by_property(self, scope, put, out, indent):
        """A subscript assignment whose key or index reads a `@property` (or field) of the
        value moved by the same statement, including narrowed optionals (`d[o.key] = o`,
        `xs[o.slot] = o`). Keeps every target free of calls so the borrow checker accepts
        narrowed optionals while guarding against moving the value before reading its key or
        index (issue #2096, roadmap 1.100)."""
        r = self.random
        inner = "    " * (indent + 1)
        deep = "    " * (indent + 2)
        choices = []

        opt_tk = scope.pick("OT", "move")
        table = scope.pick("DT", "mut")
        items = self.place(scope, "LT", "mut")
        opt_items = scope.pick("LOT", "mut")
        opt_wrap = scope.pick("OW", "move")
        wraps = scope.pick("LW", "mut")
        tk = scope.pick("T", "move")
        wrap = scope.pick("W", "move")

        if opt_tk and table:
            choices.extend([("opt_dict", opt_tk, table)] * 2)
        elif opt_tk:
            choices.extend([("opt_fresh_dict", opt_tk, None)] * 2)
        if opt_tk and items:
            choices.extend([("opt_list", opt_tk, items)] * 2)
        if opt_tk and opt_items:
            choices.extend([("opt_list", opt_tk, opt_items)] * 2)
        if opt_wrap and wraps:
            choices.extend([("opt_wrap_list", opt_wrap, wraps)] * 2)
        if tk and table:
            choices.extend([("tk_dict", tk, table)] * 2)
        elif tk:
            choices.append(("tk_fresh_dict", tk, None))
        if tk and items:
            choices.append(("tk_list", tk, items))
        if tk and opt_items:
            choices.append(("tk_list", tk, opt_items))
        if wrap and wraps:
            choices.append(("wrap_list", wrap, wraps))

        if not choices:
            return False

        kind, value, target = r.choice(choices)
        if kind in ("opt_fresh_dict", "tk_fresh_dict"):
            target = scope.fresh("d")
            put(f"{target}: dict[str, Tk] = {{}}")
            scope.define(target, "DT")
            kind = "opt_dict" if kind == "opt_fresh_dict" else "tk_dict"
        if kind == "opt_dict":
            put(f"if {value} is not None:")
            if r.random() < 0.5:
                out.append(inner + f"{target}[{value}.key] = mk({self.next_id()})")
            out.append(inner + f"{target}[{value}.key] = {value}")
        elif kind in ("opt_list", "opt_wrap_list"):
            put(f"if {value} is not None:")
            if r.random() < 0.5:
                out.append(inner + f"if len({target}) > 1:")
                out.append(deep + f"{target}[{value}.slot] = {value}")
            else:
                size = scope.fresh("n")
                out.append(inner + f"if len({target}) > 0:")
                out.append(deep + f"{size} = len({target})")
                out.append(deep + f"{target}[{value}.slot % {size}] = {value}")
        elif kind == "tk_dict":
            if r.random() < 0.5:
                put(f"{target}[{value}.key] = mk({self.next_id()})")
            put(f"{target}[{value}.key] = {value}")
        elif kind == "tk_list":
            if r.random() < 0.5:
                put(f"if len({target}) > 1:")
                out.append(inner + f"{target}[{value}.slot] = {value}")
            else:
                size = scope.fresh("n")
                index = f"{value}.slot" if r.random() < 0.5 else f"{value}.id"
                put(f"if len({target}) > 0:")
                out.append(inner + f"{size} = len({target})")
                out.append(inner + f"{target}[{index} % {size}] = {value}")
        else:
            if r.random() < 0.5:
                put(f"if len({target}) > 1:")
                out.append(inner + f"{target}[{value}.slot] = {value}")
            else:
                size = scope.fresh("n")
                put(f"if len({target}) > 0:")
                out.append(inner + f"{size} = len({target})")
                out.append(inner + f"{target}[{value}.slot % {size}] = {value}")
        scope.moved.add(value)
        return True

    def branch(self, scope, put, out, indent):
        """An `if`, maybe with an `else`."""
        if scope.depth > 2:
            return False
        r = self.random
        put(f"if {self.condition(scope)}:")
        then = self.scope(scope)
        self.block(then, out, indent + 1, r.randint(1, 3))
        if r.random() < 0.6:
            put("else:")
            otherwise = self.scope(scope)
            self.block(otherwise, out, indent + 1, r.randint(1, 3))
            scope.moved |= otherwise.moved & set(scope.variables)
        scope.moved |= then.moved & set(scope.variables)
        return True

    def loop(self, scope, put, out, indent):
        """A `for` over a `range`, over a list of `Tk`s, or over a dict's items."""
        if scope.depth > 2:
            return False
        r = self.random
        roll = r.random()
        if roll < 0.5:
            index = scope.fresh("i")
            put(f"for {index} in range({r.randint(0, 3)}):")
            body = self.scope(scope, loop=True)
            body.variables[index] = "I"
            body.frozen.add(index)
            self.block(body, out, indent + 1, r.randint(1, 3))
        elif roll < 0.8:
            items = self.place(scope, "LT", "read")
            if not items:
                return False
            element = scope.fresh("e")
            put(f"for {element} in {items}:")
            body = self.scope(scope, loop=True)
            body.frozen.add(items.split(".")[0])
            body.variables[element] = "T"
            body.frozen.add(element)
            self.block(body, out, indent + 1, r.randint(1, 2))
        else:
            table = scope.pick("DT", "read")
            if not table:
                return False
            key, element = scope.fresh("k"), scope.fresh("e")
            put(f"for {key}, {element} in {table}.items():")
            body = self.scope(scope, loop=True)
            body.frozen.add(table)
            body.variables[element] = "T"
            body.frozen.add(element)
            body.variables[key] = "S"
            body.frozen.add(key)
            self.block(body, out, indent + 1, r.randint(1, 2))
        return True

    def drain_loop(self, scope, put, out, indent):
        """`while len(xs) > n:` that pops an element each pass."""
        if scope.depth > 2:
            return False
        r = self.random
        items = scope.pick("LT", "mut")
        if not items or r.random() < 0.5:
            return False
        element = scope.fresh("t")
        put(f"while len({items}) > {r.randint(0, 1)}:")
        out.append("    " * (indent + 1) + f"{element} = {items}.pop()")
        body = self.scope(scope, loop=True)
        body.frozen.add(items)
        body.define(element, "T")
        self.block(body, out, indent + 1, r.randint(1, 2))
        return True

    def try_statement(self, scope, put, out, indent):
        """A `try` with one statement that may raise `Boom`, and an `except Boom as err:`.

        A variable moved anywhere in the body counts as moved in the handler and after the
        `try`, even if the body gives it a new value later, since the `Boom` may come first.
        """
        if scope.depth > 2:
            return False
        r = self.random
        put("try:")
        body = self.scope(scope)
        body.fallible = True
        count = r.randint(1, 3)
        raising = r.randrange(count)
        mark = len(body.revived)
        for number in range(count):
            if number == raising:
                self.fallible_statement(body, out, indent + 1)
            else:
                self.statement(body, out, indent + 1)
        lost = body.moved | set(body.revived[mark:])
        error = scope.fresh("err")
        put(f"except Boom as {error}:")
        out.append("    " * (indent + 1) + f'print("boom", {error}.code)')
        handler = self.scope(scope)
        handler.moved |= lost & set(scope.variables)
        if r.random() < 0.4:
            self.block(handler, out, indent + 1, 1)
        scope.moved |= (lost | handler.moved) & set(scope.variables)
        return True

    def fallible_statement(self, scope, out, indent):
        """A statement that may raise `Boom`: a call of `risky`, `maybe` or `risky_list`, a
        `raise`, or a call of a generated function that raises."""
        r = self.random

        def put(line):
            out.append("    " * indent + line)

        choice = r.randrange(5)
        k = self.next_id()
        if choice == 0:
            name = scope.fresh("v")
            put(f"{name} = risky({r.randint(0, 5)}, {self.value(scope, 'T')})")
            scope.define(name, "T")
        elif choice == 1:
            name = scope.fresh("n")
            put(f"{name} = maybe({r.randint(0, 7)})")
            scope.define(name, "I")
        elif choice == 2:
            items = self.place(scope, "LT", "mut")
            if items:
                name = scope.fresh("n")
                put(f"{name} = risky_list({k}, {items})")
                scope.define(name, "I")
            else:
                put(f"print(maybe({r.randint(0, 7)}))")
        elif choice == 3 and scope.fallible:
            put(f"if {self.condition(scope)}:")
            out.append("    " * (indent + 1) + f"raise Boom({k})")
        else:
            raising = [function for function in self.functions if function.fallible]
            if not raising or not self.call(scope, put, r.choice(raising)):
                put(f"print(maybe({r.randint(0, 7)}))")

    def fallible(self, scope, put, out, indent):
        """A statement that may raise, where a `Boom` may leave the function."""
        if not scope.fallible:
            return False
        self.fallible_statement(scope, out, indent)
        return True

    def call(self, scope, put, function):
        """A call of `function`: an `InOut` argument is a live variable, a read-only one a
        live variable or a new value, and an `Owned` one a variable it moves or a new value.
        Returns `False` when no variable can take an `InOut` parameter."""
        r = self.random
        arguments = []
        used = set()
        for _, kind, mode in function.parameters:
            if mode == "inout":
                found = [name for name in scope.candidates(kind, "mut") if name not in used]
                if not found:
                    arguments.append(None)
                    break
                name = r.choice(found)
                used.add(name)
                arguments.append(name)
            elif mode == "borrow":
                found = [name for name in scope.candidates(kind, "read") if name not in used]
                if found and r.random() < 0.7:
                    name = r.choice(found)
                    used.add(name)
                    arguments.append(name)
                else:
                    arguments.append(self.fresh_expression(scope, kind))
            else:
                found = [name for name in scope.candidates(kind, "move") if name not in used]
                if kind != "I" and found and r.random() < 0.6:
                    name = r.choice(found)
                    used.add(name)
                    scope.moved.add(name)
                    arguments.append(name)
                else:
                    arguments.append(self.fresh_expression(scope, kind))
        if None in arguments:
            return False
        expression = f"{function.name}({', '.join(arguments)})"
        if function.result is None:
            put(expression)
        else:
            name = scope.fresh("v")
            put(f"{name} = {expression}")
            scope.define(name, function.result)
        return True

    def call_function(self, scope, put, out, indent):
        """A call of a generated function that does not raise."""
        functions = [function for function in self.functions if not function.fallible]
        if not functions:
            return False
        return self.call(scope, put, self.random.choice(functions))

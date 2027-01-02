# How strict the compiler is

This page is for a reader who knows Python and wants to know which Python habits the compiler
refuses, and why. Each section is a short program with the mistakes a Python programmer makes
first, the errors `baryon check` prints for it, and the fix. CI checks every program and message
on this page exactly as shown.

Baryon refuses a program in two cases:

- **What it means is not clear.** A value whose type cannot be known, a variable that may be
  `None` or unassigned where it is read, an error nobody handles. Python finds out when the line
  runs, perhaps hours into a simulation; Baryon says so before anything runs.
- **Memory could go wrong.** Baryon has no garbage collector, so the compiler works out where
  every value is freed, and refuses a program that could use a value after it was freed or moved,
  or change an array through one name while reading it through another.
  [Ownership errors and how to fix them](ownership-rules.md) covers these rules.

It does not police style: there is no rule on names, line length or unused variables. Mistakes
that depend on values, such as an index computed from data, are checked while the program runs;
[What is checked when a program runs](runtime-checks.md) lists them.
[Differences from Python](../reference/differences-from-python.md) lists every difference with
its reason; this page shows the ones that are errors.

## 1. Types

A variable keeps the type of its first value, every parameter's type is written, and numbers of
different sizes, or a `bool` and a number, do not mix without a conversion. A condition must be a
`bool`.

File `types/main.byn`:

```python
def double(x):
    return x * 2


def area(radius: f64) -> f64:
    return 3.14159 * radius * radius


def counts():
    x = 1
    x = "one"
    total = True + 1
    print(x, total)


def sizes(a: f32, b: f64):
    print(a + b, area("2"))


def main():
    items = [1.0, 2.0]
    if items:
        print(items)
    table = {0.5: "half"}
    print(table)
```

```text
$ baryon check types
error: parameter `x` needs a type
 --> main.byn:1:12
  |
1 | def double(x):
  |            ^ no type annotation
  = note: every parameter's type is written: `x: f64`

error: `x` has type `i64`, so it cannot hold `str`
  --> main.byn:11:9
   |
11 |     x = "one"
   |         ^^^^^ type `str`
   = note: a variable keeps one type for its whole scope; give this value a new name

error: `+` cannot mix `bool` and `i64`
  --> main.byn:12:13
   |
12 |     total = True + 1
   |             ^^^^^^^^ `bool` is not a number
   = note: convert one side so both are the same type, such as `i64(x)`

error: `+` cannot mix `f32` and `f64`
  --> main.byn:17:11
   |
17 |     print(a + b, area("2"))
   |           ^^^^^ different number types
   = note: convert one side so both are the same type, such as `f64(x)`

error: `radius` has type `f64`, found `str`
  --> main.byn:17:23
   |
17 |     print(a + b, area("2"))
   |                       ^^^ type `str`

error: a condition must be a `bool`, found `list[f64]`
  --> main.byn:22:8
   |
22 |     if items:
   |        ^^^^^ not a `bool`
   = note: write the test: `len(items) > 0`

error: `f64` cannot be a dict key
  --> main.byn:24:14
   |
24 |     table = {0.5: "half"}
   |              ^^^ a float key
   = note: floats are not compared exactly: `0.1 + 0.2` is not `0.3`. Bin the value to an integer first, such as `int(x / width)`

checked 1 file(s): 7 error(s)
```

| Python habit | Write instead |
| --- | --- |
| `def double(x):` | `def double(x: f64) -> f64:`; a function may be [generic](../reference/generics.md), `def double[T: Number](x: T) -> T:`, to take any number type |
| `x = 1` then `x = "one"` | A new name for the new value |
| `True + 1` | `i64(flag) + 1`, which says what `True` counts as |
| `a + b` with `a: f32` and `b: f64` | `f64(a) + b`; a conversion is a call to the type |
| `area("2")` | `area(float("2"))`, which raises `ValueError` for text that is not a number |
| `if items:` | `if len(items) > 0:`; for a number, `if n != 0:` |
| A float dict key | An integer key, such as `int(x / width)` for a histogram bin |

An integer literal where a float is expected is fine, `x: f64 = 1`, and so is `n / 2` on two
integers, which gives an `f64` as in Python. What is refused is mixing two values whose types
differ, since one of them would have to lose precision without the code saying so.

## 2. Values that may be `None`

A function that may have no answer returns `T | None`, as in typed Python. Using the result as a
`T` before checking it is an error, where Python would raise `TypeError` at that line when it
ran.

File `maybe/main.byn`:

```python
def find(names: list[str], wanted: str) -> int | None:
    for i in range(len(names)):
        if names[i] == wanted:
            return i
    return None


def load(ok: bool) -> list[str] | None:
    if ok:
        return ["H", "He"]
    return None


def main():
    position = find(["H", "He", "Li"], "He")
    print(position + 1)
    names = load(True)
    print(len(names), "He" in names)
```

```text
$ baryon check maybe
error: `position` may be `None`
  --> main.byn:16:11
   |
16 |     print(position + 1)
   |           ^^^^^^^^ has type `i64 | None`
   = note: check it first: `if position is not None:`

error: `names` may be `None`
  --> main.byn:18:15
   |
18 |     print(len(names), "He" in names)
   |               ^^^^^ has type `list[str] | None`
   = note: check it first: `if names is not None:`

error: `names` may be `None`
  --> main.byn:18:31
   |
18 |     print(len(names), "He" in names)
   |                               ^^^^^ has type `list[str] | None`
   = note: check it first: `if names is not None:`

checked 1 file(s): 3 error(s)
```

The fix is the check the note suggests. After `if position is not None:`, `position` is an `int`
for the rest of the branch, and after `if position is None: return`, for the rest of the
function. A few uses need no check, because each gives the same answer Python does: `==`,
`print`, `str`, and `in` with the value that may be `None` on the left of a list, a dict or an
array.

File `maybe/main.byn`:

```python
def find(names: list[str], wanted: str) -> int | None:
    for i in range(len(names)):
        if names[i] == wanted:
            return i
    return None


def main():
    position = find(["H", "He", "Li"], "He")
    print(position, position == 1, position in [0, 1])
    if position is not None:
        print(position + 1)
```

```text
$ baryon run maybe
1 True True
2
```

The uses that need a check are a number operation, `len`, `min`, a number conversion, a loop, a
format specification, `in` on text, and a container that may be `None` on the right of `in`.
[Optional values](../reference/collection-types.md#optional-values) has the full rule.

## 3. Every path

A variable is read only where every path to the read has assigned it, a function that returns a
value returns one on every path, and a `match` handles every value of its subject. Python finds
each of these only on the path that misses, with `UnboundLocalError`, a `None` that appears from
nowhere, or a case that silently does nothing.

File `paths/main.byn`:

```python
class Phase(Enum):
    SOLID = 1
    LIQUID = 2
    GAS = 3


def sign(x: f64) -> f64:
    if x > 0.0:
        return 1.0
    elif x < 0.0:
        return -1.0


def describe(p: Phase) -> str:
    match p:
        case Phase.SOLID:
            return "solid"
        case Phase.LIQUID:
            return "liquid"


def main():
    n = 3
    if n > 2:
        label = "big"
    print(label, sign(2.0), describe(Phase.GAS))
```

```text
$ baryon check paths
error: `sign` can reach its end without returning a value
 --> main.byn:7:5
  |
7 | def sign(x: f64) -> f64:
  |     ^^^^ returns `f64`
  = note: add a `return` at the end, or make every branch end in `return` or `raise`

error: this `match` does not handle `Phase.GAS`
  --> main.byn:15:11
   |
15 |     match p:
   |           ^ not every value is handled
   = note: add `case Phase.GAS:`, or `case _:` for every value not matched yet; a `case` with an `if` guard may not match, so it does not count

error: `describe` can reach its end without returning a value
  --> main.byn:14:5
   |
14 | def describe(p: Phase) -> str:
   |     ^^^^^^^^ returns `str`
   = note: add a `return` at the end, or make every branch end in `return` or `raise`

error: `label` may not be assigned here
  --> main.byn:26:11
   |
26 |     print(label, sign(2.0), describe(Phase.GAS))
   |           ^^^^^ read here
  ::: main.byn:24:8
   |
24 |     if n > 2:
   |        ----- not assigned when this is false
   = note: give it a value before the branch or loop, or assign it on every path that reaches this read

checked 1 file(s): 4 error(s)
```

The fixes: give `label` a value before the `if`, end `sign` with `return 0.0`, and add
`case Phase.GAS:` to the `match`. Adding the case fixes the second error about `describe` too.

## 4. Errors a function can raise

A function that can fail says so in its return type, `Raises[T, E]`, and every caller either
catches the error or passes it on in its own `Raises`. An error nobody handles is a compile
error, where Python would print a traceback when it happened.

File `raising/main.byn`:

```python
class ConvergenceError(Exception):
    steps: int


def solve(x: f64) -> Raises[f64, ConvergenceError]:
    if x < 0.0:
        raise ConvergenceError(0)
    return x


def main():
    print(solve(2.0))
```

```text
$ baryon check raising
error: `solve` can fail with `ConvergenceError`, which is not handled here
  --> main.byn:12:11
   |
12 |     print(solve(2.0))
   |           ^^^^^^^^^^ can fail with `ConvergenceError`
   = note: catch it with `try:` and `except ConvergenceError:`, or let it pass on by declaring `-> Raises[None, ConvergenceError]`

checked 1 file(s): 1 error(s)
```

A bug, such as an index out of range, is not an error a caller can catch: it is a panic, which
ends the program. [Errors and panics](../reference/errors.md) explains the difference.

## 5. Classes and modules

A class is a struct, an error type, an enum or a trait, with no inheritance. Its fields are
declared, and `__init__`, if it has one, sets every field. A module holds only definitions:
functions, classes and `Final` constants, each name defined once. Imports name modules from the
package root, and a name that starts with `_` stays inside its module.

File `shapes/physics.byn`:

```python
def _drag(v: f64) -> f64:
    return 0.1 * v * v


def force(v: f64) -> f64:
    return _drag(v)
```

File `shapes/main.byn`:

```python
from physics import _drag

count = 0


class Body(Struct):
    mass: f64


class Planet(Body):
    radius: f64


class Node(Struct):
    value: f64
    next: Node


def main():
    print(_drag(2.0), count)
```

```text
$ baryon check shapes
error: module-level variables are not supported
 --> main.byn:3:1
  |
3 | count = 0
  | ^^^^^^^^^ a variable at the top level of a module
  = note: a module-level variable is shared mutable state, which a parallel loop could race on
  = note: mark a constant with `Final`: `count: Final = ...`

error: `_drag` is private to module `physics`
 --> main.byn:1:21
  |
1 | from physics import _drag
  |                     ^^^^^ private name
  = note: a name starting with `_` can only be used in its own module

error: a class cannot inherit from `Body`
  --> main.byn:10:14
   |
10 | class Planet(Body):
   |              ^^^^ not a trait
   = note: there is no class inheritance (decision 0015); to share behavior, declare `class Body(Protocol)` with the methods, and to share fields, hold a `Body` as a field or embed it: `base: Embed[Body]` (decision 0031)

error: `Node` contains itself, so it would be infinitely large
  --> main.byn:14:7
   |
14 | class Node(Struct):
   |       ^^^^
   = note: through the field `next`; hold it through a `list`, a `dict` or `Node | None` instead

checked 2 file(s): 4 error(s)
```

A whole Python script, statements from top to bottom with no function around them, gets one error,
at its first statement. A function of the script that reads the script's variables gets one too,
once they stand in `main`:

File `script/main.byn`:

```python
def advance(u):
    return u[1:] * speed


speed = 2.5
u = Array.linspace(0.0, 1.0, 5)
print(advance(u))
```

```text
$ baryon check script
error: a program's statements stand in a function
 --> main.byn:5:1
  |
5 | speed = 2.5
  | ^^^^^^^^^^^ the first statement outside a function
  = note: the program starts at its `main` function: write `def main():` above this line, and indent this line and every other statement that is not an import, a function or a class
  = note: a function sees only what it is given: pass it what `main` works out, and keep a constant that several functions read above them, as `LIMIT: Final = 10`

error: parameter `u` needs a type
 --> main.byn:1:13
  |
1 | def advance(u):
  |             ^ no type annotation
  = note: every parameter's type is written: `u: Array[f64, 1]`

checked 1 file(s): 2 error(s)
```

| Python habit | Write instead |
| --- | --- |
| `count = 0` at the top of a module | `COUNT: Final = 0` for a constant; anything that changes is passed as a parameter |
| A script without functions | `def main():` above its first statement, and its statements indented |
| A function that reads a variable of the script | A parameter for it, or `SPEED: Final = 2.5` above the functions when it never changes |
| `class Planet(Body):` | A trait, `class Body(Protocol)`, for shared methods; a field `body: Body`, or `base: Embed[Body]`, for shared fields ([decision 0015](../decisions/0015-no-class-inheritance.md)) |
| `next: Node` | `next: Node \| None`, or a `list[Node]` of children |
| An `__init__` that leaves a field unset | Set every field on every path; the error names the field |
| A second `def` of the same name | One definition per name and module; the error points at both |
| `from physics import _drag` | Import a public name, here `force`, or rename the function without the `_` |
| `from . import physics` | `import physics`, or the full name from the package root, such as `from physics import force` |

## 6. Coming

Some Python features are not in version 0 of the language: nested functions, `yield`,
`global` and `nonlocal`, `:=`, and the rest listed in
[Differences from Python](../reference/differences-from-python.md#what-python-has-that-version-0-does-not).
Each is a compile error with a note on what to write instead; none is silently ignored.

File `later/main.byn`:

```python
def apply(f: Callable[[f64], f64], x: f64) -> f64:
    return f(x)


def main():
    if (n := 3) > 2:
        square = lambda x: x * x
        print(apply(square, 3.0))
        print(n)
```

```text
$ baryon check later
error: assignment expressions `:=` are not supported
 --> main.byn:6:9
  |
6 |     if (n := 3) > 2:
  |         ^^^^^^
  = note: assign on the line before: `n = 3`

error: a `lambda` is written as an argument of a call
 --> main.byn:7:18
  |
7 |         square = lambda x: x * x
  |                  ^^^^^^^^^^^^^^^
  = note: `sorted(words, key=lambda word: len(word))` runs it and lets go of it; a function to keep, store or return is defined with `def` at the top level of the module

checked 1 file(s): 2 error(s)
```

A few things pass `baryon check` and stop when the program is built instead, because the
language allows them and the code generator does not handle them yet. Changing a list picked by a
conditional expression is one; the message names the form, and
[What works and what is coming](../reference/status.md) lists every such gap.

File `rows/main.byn`:

```python
def main():
    evens = [2, 4]
    odds = [1, 3]
    number = 5
    (evens if number % 2 == 0 else odds).append(number)
    print(evens, odds)
```

```text
$ baryon run rows
error: the compiler cannot handle changing the value of a conditional expression yet
 --> main.byn:5:6
  |
5 |     (evens if number % 2 == 0 else odds).append(number)
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
  = note: this is a gap in the compiler, not a mistake in the program: write this part another way for now

```

## What next

[Ownership errors and how to fix them](ownership-rules.md) covers the other half of the
compiler's checks: who owns a value, who may change it, and what that means for functions passed
as arguments and parallel loops. [What is checked when a program runs](runtime-checks.md) covers
the checks that wait for the values.

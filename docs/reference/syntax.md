# Syntax

[What works and what is coming](status.md#syntax) says which parts of this chapter the compiler
builds into programs yet.

Every program is valid Python 3.12 syntax ([decision 0004](../decisions/0004-python-syntax.md)).
The grammar is Python's own, published as the
[Python 3.12 grammar](https://docs.python.org/3.12/reference/grammar.html); this chapter does not
repeat it. What this chapter defines is which parts of that grammar the language accepts, and the
names it adds where Python has no spelling.

## Source files

- A source file is UTF-8 text with `\n` line endings. Source files end in `.byn`
  ([decision 0023](../decisions/0023-language-name-baryon.md)).
- One file is one module. A directory of modules is a package; it needs no `__init__` file.
- A module holds only these at its top level: imports, `Final` constants, type aliases, functions
  and classes. There is no other top-level code and there are no module-level variables. A program
  starts at its `main` function, which takes no parameters and is defined in `main.byn` at the
  package's root. No other module may define a function named `main`.
- Python's `if __name__ == "__main__": main()` may be a file's last statement, so one file can run in
  both languages. It says what happens anyway. Any other body, place or use of `__name__` is an
  error: code that should run belongs in `main`.

  Why: top-level statements and global variables are shared mutable state, which a parallel loop
  could race on. Without them, every function's inputs are its parameters.

- Each top-level name is defined once per module. Defining a function, class, constant or alias
  twice is an error, where Python would let the second silently replace the first. Two
  `import a.b` and `import a.c` both binding `a` are not a clash.
- Top-level names are visible throughout their module, in any order, because a module holds only
  definitions.
- Imports name modules from the package root: `from physics.nbody import step`. Relative imports,
  `from . import x` and `from .nbody import step`, are not supported, so a module's imports read
  the same wherever the file sits.
- `import physics.nbody` binds `physics`, and `physics.nbody.step(...)` names what is in the module.
  The same holds for what only holds modules of the standard library: `import urllib.parse`,
  `import xml.etree.ElementTree`, `import astrobaryon.units`. `import urllib` alone is an error,
  for there is no such module.
- Importing a name its module does not have is an error at the import, whether or not the program
  uses the name, for the standard library's modules and the program's own. The error shows the
  nearest name, so `from math import sqtr` answers "did you mean `sqrt`?". A name that Python's
  module has and Baryon's does not yet says so, with what to write instead where there is
  something.
- A name starting with `_` is private to its module: importing it, or reading it as
  `module._name`, is an error.
- A name a module imports can be imported from that module in turn, as in Python. The standard
  library is stricter: a library file's imports stay its own unless written as a re-export,
  `from special_gamma import gamma as gamma`, Python's spelling of one, so `special` offers
  `gamma` but not the `exp` its files import from `math`
  ([decision 0062](../decisions/0062-standard-library-reexports.md)).

- A string literal as the first statement of a module, function or class is its documentation, as
  in Python. A string literal right after a `Final` constant or a field documents that constant or
  field. Documentation tools read both.

### Documentation strings

A documentation string is written in Markdown: backticks around code, `-` before list items, a
blank line between paragraphs. Its first line is a one-sentence summary that stands alone. Its
indentation in the source is removed before it is read, as Python's `inspect.cleandoc` does.

```python
def kinetic_energy(velocities: Array[Vec3, 1]) -> f64:
    """The total kinetic energy of the atoms, in reduced units.

    Every atom has mass 1, so this is half the sum of `|v|²` over `velocities`.
    """
```

`baryon doc <directory> <output>` writes a package's documentation as Markdown: one page per module,
named after it (`physics.nbody.md`), and an `index.md` listing every module with its summary. A
page gives the module's documentation, then each public constant, type alias, function and
class in source order, with its signature as written and its documentation; a class's fields
and methods follow it. Names starting with `_` are private and left out. An item with no
documentation string is still listed, with its signature.

## Statements

The compiler reports every construct in a "no" row below, and every rule in the notes that can be
seen from the syntax alone, with a message that names it, says why and, where there is one, gives
the spelling to use instead.

| Statement | Accepted | Notes |
| --- | --- | --- |
| Expression statement | yes | Only a call or a documentation string. A bare `x == 1` is an error, which catches it written for `x = 1` |
| Assignment `x = e` | yes | Moves or copies; see [Values and references](values-and-references.md) |
| Assignment to several targets `x = y = e` | yes | Computes `e` once; only for a value [copied by its bits](values-and-references.md#several-targets) |
| Annotated assignment `x: T = e` | yes | Declares the variable's type |
| Augmented assignment `x += e` | yes | Every operator Python has: `+= -= *= /= //= %= **= @= &= \|= ^= <<= >>=` |
| Tuple assignment `a, b = e` | yes | Evaluates the whole right side before assigning; see [moves](values-and-references.md#tuple-assignment) |
| `_` as a target, `_ = e`, `a, _ = e`, `for _ in e` | yes | Holds nothing: takes a value of any type, and cannot be read; see [the name `_`](#the-name-_) |
| Star targets `a, *rest = e` | yes | In the outer names of an assignment: `rest` is a new list of the items the other names leave; see [star targets](collection-types.md#star-targets) |
| `if`, `elif`, `else` | yes | The condition must be a `bool`; see [Types](types.md#bool) |
| `while` | yes | With [`else`](#else-on-a-loop) or without |
| `for x in e` | yes | Over `range`, `prange`, `simd`, an array, a list, a string or a tuple of one type, over [`enumerate`, `zip` and `reversed`](#enumerate-zip-and-reversed) of these, over a `dict`, a file and `enumerate` of either, and over a class with `__next__` or `__iter__`, see [iterators](#iterators), or with [`__len__` and `__getitem__`](class-indexing.md#loops). With [`else`](#else-on-a-loop) or without |
| `break`, `continue`, `pass`, `return` | yes | `break` and `return` are not allowed in a `prange` body |
| `def` | yes | At module level, and as methods inside a class. Nested functions are not in version 0 |
| `class` | yes | Only with the base `Struct` (optionally with `Copy`), `Exception`, `Enum` or `Warning` ([warning categories](warnings.md#categories)). No inheritance, by [decision 0015](../decisions/0015-no-class-inheritance.md); see [Types](structs.md#structs) |
| `import m`, `from m import x`, `as` | yes | No `from m import *`, no relative imports; see [Source files](#source-files) |
| `raise E(...)`, `raise E` | yes | Only inside a function that declares it can fail; see [Errors](errors.md). No `raise ... from`: errors do not chain, so keep a cause in a field ([decision 0034](../decisions/0034-no-error-chaining.md)) |
| `try` with `except` | yes | Each `except` names the error types it handles. No bare `except:` |
| `try` with `else` | yes | The block runs when the `try` body finished with no error; see [Errors](errors.md#code-for-when-nothing-failed) |
| `try` with `finally` | yes | The block runs on [every way out](errors.md#cleaning-up-with-finally); `return`, `break` and `continue` cannot leave it |
| `with` | yes | `with unsafe:`, `with open(...) as f:` and the other files, and any class with `__enter__` and `__exit__`; see [`with` and context managers](#with-and-context-managers). The name after `as` is one name |
| `match` | yes | Literal, such as `0` or `"stop"`, enum, tuple, [list](#patterns-on-lists), [class](structs.md#unions-of-structs) and wildcard patterns; must be exhaustive |
| `assert cond, message` | yes | Checked in every build; a false condition panics with the [value of the message](errors.md#the-message-of-an-assert) |
| `del d[k]`, `del xs[i]`, `del xs[i:j]` | yes | Removes one [dict](collection-types.md#dictionaries) entry, one [list](collection-types.md#lists) element or a range of them. On a class, calls its [`__delitem__`](class-indexing.md). `del x` is an error: a value is destroyed when its owner goes out of scope |
| `global`, `nonlocal` | no | There are no module-level variables |
| `async`, `await`, `yield` | no | |
| `type X = ...` | no | Write a type alias as `X = ...`, one spelling for one thing |

Cleanup is mostly automatic: every value is destroyed when its owner goes out of scope, on every
path out of a function. `finally` is for the steps no value stands for.

### Patterns on lists

A `case` takes a list apart by its length and its items:

```python
def follow(line: str) -> str:
    match line.split():
        case []:
            return "say something"
        case ["look"]:
            return "a dark room"
        case ["go", where]:
            return f"you go {where}"
        case ["take", first, *rest]:
            return f"you take the {first} and {len(rest)} more"
        case _:
            return "what?"


def main():
    for line in ["", "look", "go north", "take lamp rope map", "sing"]:
        print(follow(line))
```

- **`[a, b]`** matches a list of that length whose items match the patterns inside. `(a, b)` means
  the same, as in Python.
- **`[first, *rest]`** matches a list with room for the items around the `*`, which may also stand
  first or in the middle. `rest` is a new list, as in Python, so its items are copied, as those of a
  slice are: numbers and text are, and other items that own memory are a compile error
  ([Lists](collection-types.md#lists)). `*_` matches the same and copies nothing. The name cannot be
  the matched variable's own, `match xs:` with `case [*xs, last]:`, since the pattern still reads
  `xs`.
- **An item's name** borrows the item for the case, as every capture that is not a number does
  ([Unions](structs.md#unions-of-structs)).
- **Every length needs a case.** `case []:` and `case [first, *rest]:` cover all lists between them;
  without the first, the error says that `[]` is not handled.

An array has no such patterns: test its `size` instead.

### `with` and context managers

A *context manager* is a value whose class defines `__enter__` and `__exit__`, Python's two
methods for "set up, then always tear down"
([decision 0053](../decisions/0053-with-and-for-on-user-classes.md)).
`with manager as name:` calls `__enter__`, binds what it returns to `name` for the block, and
calls `__exit__` on it when the block ends, however it ends:

```python
class EnergyAudit(Struct):
    label: str
    state: Oscillator
    start: f64

    def __enter__(self: Owned[Self]) -> Self:
        self.start = self.state.energy()
        return self

    def __exit__(self):
        drift = (self.state.energy() - self.start) / self.start
        print(f"{self.label}: relative energy drift {drift:.3e}")


def main():
    with EnergyAudit("leapfrog", Oscillator(1.0, 0.0), 0.0) as audit:
        leapfrog(audit.state, 0.01, 1000)
```

The whole program is the example [`energy_audit.byn`](../examples/energy_audit.byn).

- **`__enter__(self: Owned[Self]) -> Self`** takes the value and gives it back, which is
  Python's `return self` under the [ownership rules](values-and-references.md): a method can
  return `self` only when it owns it. It may fail, `-> Raises[Self, E]`; then the block does not
  run and `__exit__` is not called.
- **Several items share one `with`**, `with Gate("a"), open(path) as f:`, managers and files in any
  order. Each is entered inside the one before it, so a later one may use an earlier one's name, and
  the last ends first.
- **`__exit__(self)`** takes `self` in any mode and returns `None`, or `Raises[None, E]`. Taking
  `self` as `Owned` consumes the value, so reading `name` after the block is an error; a plain or
  `InOut` `self` leaves it there, as Python leaves the name bound.
- **`__exit__` runs on every way out of the block:** its end, `return`, `break`, `continue`, and
  an error raised in it or passed on from a call. A `return` computes its value first, then
  calls `__exit__`. A panic runs nothing.
- **An error from `__exit__` is an error of the `with` statement**, which the function must
  allow or a `try` around the `with` must handle. If the block was leaving with another error,
  the one from `__exit__` replaces it, as in Python. The handler sees what the block did before
  it ended: a value the block moved, or the name an `Owned` `__exit__` took, cannot be read
  there (roadmap 1.9.391). That holds on every way out of the block: falling through, `break`,
  `continue`, `return`, an error raised inside it, a later item of the same `with` that fails to
  enter, and the failing end of a block inside it (1.9.401). The same holds for the close of a `with
  open(...)` file, for a loop's next value, a class's `__next__`, a file's next line or a `while`
  condition, which runs after each pass, and for any error raised inside a loop on a later pass,
  which sees what the earlier passes moved (1.9.392).
- **The name after `as` may be a variable declared before with a wider type,** as in
  `g: Gate | None = None` then `with Gate() as g:`. The block's end reads the `Gate` in it. In the
  block `g` is what an assignment would make it: a `Gate` when declared `Gate | None`, and a
  `Gate | Door`, which a `match` takes apart, when declared so.
- **The name after `as` may not be an `InOut` parameter when the block's end consumes it,**
  through an `Owned` `__exit__` or the close of a file: the caller still reads and frees that
  value after the call, so the block would free it twice (roadmap 1.9.1170). A manager whose
  `__exit__` leaves the value may still bind one.
- **`__exit__` takes nothing but `self`.** Python passes the error and lets `__exit__` swallow it
  by returning true; Baryon errors are handled by `try`, where the reader sees them. Python's
  `__exit__(self, exc_type, exc, tb)` is an error that says so.
- **The name stays put in the block.** It may be read, passed to a call and changed in place,
  as `leapfrog(audit.state, ...)` changes it, but not moved away or assigned a new value, since
  `__exit__` must find it there:

  ```text
  error: `audit` is held by a `with` block, so it cannot be moved
    --> main.byn:47:20
     |
  47 |             kept = audit
     |                    ^^^^^ moved here
    ::: main.byn:46:74
     |
  46 |         with EnergyAudit(f"{steps} steps", Oscillator(1.0, 0.0), 0.0) as audit:
     |                                                                          ----- `__exit__` is called on `audit` when the block ends
     = note: keep a copy instead: `audit.copy()`
  ```

- **Several managers nest:** `with a as x, b as y:` is `with a as x:` around `with b as y:`, so
  `y` exits first. Without `as`, a hidden variable holds the value until `__exit__`.
- The class must define both methods itself; one reached through an `Embed` field does not
  count. A generic function cannot yet bound a type parameter by "any context manager" (idea
  I.59).

### Iterators

An *iterator* is a value whose class defines `__next__`, Python's method for "give me the next
value". `for x in iterator:` calls it once a pass and ends the loop when it raises
`StopIteration`, an error type the language provides, with no fields
([decision 0053](../decisions/0053-with-and-for-on-user-classes.md)):

```python
class Samples(Struct):
    state: Oscillator
    dt: f64
    t: f64
    left: int

    def __next__(self: InOut[Self]) -> Raises[tuple[f64, f64], StopIteration]:
        if self.left == 0:
            raise StopIteration
        self.left -= 1
        leapfrog(self.state, self.dt, 1)
        self.t += self.dt
        return (self.t, self.state.x)


def main():
    worst = 0.0
    for t, x in Samples(Oscillator(1.0, 0.0), 0.01, 0.0, 1000):
        worst = max(worst, abs(x - cos(t)))
```

The whole program is the example [`energy_audit.byn`](../examples/energy_audit.byn).

- **`__next__(self: InOut[Self]) -> Raises[T, StopIteration]`.** The loop variable owns each `T`,
  so it may be kept, and after the loop it holds the last one, as in Python. Ending the loop
  costs one branch on the returned value, the same as any call that can fail. A `__next__` that
  cannot raise `StopIteration` is an error, since the loop could never end.
- **Other errors pass on.** `Raises[str, StopIteration | OSError]` makes the `for` statement
  fail with `OSError`, which the function must allow or a `try` must handle.
- **The loop uses the iterator itself.** Python calls `__iter__` first, and an iterator's
  `__iter__` returns `self`; Baryon skips the call, so `__iter__` need not be written. A
  variable is borrowed for the loop: the body may read it but not change or move it, and it
  keeps its state afterwards, so a second loop goes on where a `break` left the first. A
  temporary, such as `Samples(...)` above, is freed when the loop ends.
- **An iterable gives an iterator.** A class that defines `__iter__` and not `__next__` is
  *iterable*: the loop calls `__iter__` once, in the mode it declares, and loops over the
  iterator it returns. A container can hand out a new iterator each time and keep its data.
- **A comprehension follows the same rules.** `[x for t, x in Samples(...)]` makes the list a loop
  that appends would, at the same cost, and an error other than `StopIteration` is an error of the
  statement the comprehension stands in.
- **`next(it)` takes one value**, and is `it.__next__()`: it raises `StopIteration` when the
  iterator has none left, which a `try` handles or the function declares. A header before a loop
  is its usual use, `header = next(rows)`.
- **`next(it, default)` gives `default` at the end** and raises no `StopIteration`. The default has
  the type of the values, or is `None`, which makes the result a `T | None`:
  `next(rows, None)` skips a header that may be missing. It is computed whether it is used or not,
  as every argument is. With a default, `it` may be a
  [generator](built-in-functions.md#generators), which finds the first value
  that passes a test: `next((s.name.copy() for s in stars if s.flux < 0), "none")`. The
  value is the program's to keep, so text or an array that a list still owns is copied, as in a
  list comprehension; a number needs no copy.

### `else` on a loop

The `else` of a `for` or a `while` runs when the loop ends without `break`: when the `for` has
gone over everything, or the condition of the `while` is false. It is the usual way to say what
happens when a search finds nothing:

```python
def smallest_factor(n: i64) -> i64:
    for d in range(2, n):
        if n % d == 0:
            break
    else:
        return n
    return d
```

Rules:

- A loop that runs zero times runs its `else`. `continue` does not skip it; `break`, `return` and
  an error that leaves the loop do.
- A `break` or `continue` inside the `else` belongs to the loop around this one, as the `else` runs
  after the loop. With no loop around it, it is an error.
- A variable has a value after the loop when the `else` and every `break` give it one, so
  `result` needs no first value above the loop:

  ```python
  while tries < 5:
      tries += 1
      if good(tries):
          result = "found"
          break
  else:
      result = "gave up"
  ```

- A `prange` or `simd` loop has no `else`: no `break` can end it, so the lines go after the loop.

## Expressions

| Expression | Accepted | Notes |
| --- | --- | --- |
| Number, string, `True`, `False`, `None` literals | yes | `1_000_000`, `0x1F`, `1e-10`, `2j`; see [number literals](types.md#number-literals) |
| f-strings with format specifications | yes | `f"{energy:10.4f}"`, `f"{energy:{width}.4f}"`, `f"{energy=}"` and `f"{name!r}"`; see [`str`](types.md#indexing-slicing-and-methods) |
| Arithmetic `+ - * / // % **` and unary `-` `+` | yes | See [number mixing](types.md#number-mixing) |
| Matrix product `@` | yes | On rank-2 arrays and `Fixed` matrices |
| Bitwise `& \| ^ ~ << >>` | yes | Integers only |
| Comparisons, chained: `0 <= i < n` | yes | As in Python, each operand is evaluated once |
| `and`, `or`, `not` | yes | Operands are `bool` |
| `is None`, `is not None` | yes | `is` and `is not` compare only with `None` |
| `in`, `not in` | yes | On lists, strings, tuples, dicts and sets; [on a tuple](collection-types.md#comparing-tuples-and-lists), an item of any type |
| Conditional `a if c else b` | yes | |
| Calls with positional and keyword arguments | yes | Each keyword at most once, and [`/` and `*` in a definition](function-types.md#parameters-passed-only-by-position-or-only-by-name) as in Python; `f(x, *args)` only on a tuple, last, to call a `Callable` (see [Extra arguments for a callback](function-types.md#extra-arguments-for-a-callback)); no `*args` in definitions and no `**kwargs` |
| Attributes `a.b`, subscripts `a[i, j]`, slices `a[1:n, ::2]` | yes | See [Arrays](arrays.md); on a class, [Indexing on classes](class-indexing.md) |
| Tuples and lists `(a, b)`, `[a, b]` | yes | |
| List comprehensions `[f(x) for x in xs if p(x)]` | yes | Produce a `list` |
| Dict displays `{k: v}` | yes | Produce a `dict`. See [Dictionaries](collection-types.md#dictionaries) |
| Dict comprehensions `{k: v for x in e if c}` | yes | Produce a `dict`. See [Dictionaries](collection-types.md#dictionaries) |
| Set displays `{1, 2}`, set comprehensions | yes | [Sets](collection-types.md#sets) |
| Generator expressions `f(x) for x in xs if p(x)` | in part | Only as the first argument of `sum`, `any`, `all`, `next`, `list`, `sorted`, `set`, `dict`, `min`, `max`, `Counter` or the `join` of a `str`. See [Generators](built-in-functions.md#generators) |
| Assignment expressions `x := e` | no | |
| `lambda x: e` | yes | Only as an argument of a call, such as `sorted(words, key=lambda word: len(word))`; it reads the variables around it. See [A `lambda`](function-types.md#a-lambda) |

## Names the language adds

Python has no spelling for these, so the language gives them Python-shaped names. They are always
in scope, with no import.

| Name | What it is | Defined in |
| --- | --- | --- |
| `f64`, `f32`, `i64`, `i32`, `i16`, `i8`, `u64`, `u32`, `u16`, `u8`, `complex64`, `complex128` | Sized number types | [Types](types.md#numbers) |
| `Final` | Marks a constant: `N: Final = 64` | [Types](types.md#constants) |
| `Struct` | Base that makes a class a struct | [Types](structs.md#structs) |
| `Copy` | Base that makes a struct copy instead of move | [Values and references](values-and-references.md#copy-types) |
| `Array`, `Fixed` | The two array types | [Arrays](arrays.md) |
| `DataFrame` | A table of named columns, each an array | [DataFrames](dataframes.md) |
| `concat` | Stacks frames, `concat([a, b])`, or puts them side by side with `axis=1` | [DataFrames](dataframe-operations.md#stacking-frames) |
| `InOut`, `Owned` | Parameter modes | [Values and references](values-and-references.md#parameters) |
| `Self` | The type of the struct a method belongs to | [Values and references](values-and-references.md#methods) |
| `Raises` | Return type of a function that can fail | [Errors](errors.md) |
| `prange`, `simd` | Parallel and vectorized loops | [Parallel and vector loops](parallel-loops.md) |
| `unsafe` | Context for operations the compiler cannot check | [Arrays](arrays.md#unchecked-access) |
| `test`, `bench` | Decorators marking test and benchmark functions | Roadmap 1.11 |
| `layout` | Decorator that pins a struct's field order: `@layout("C")` | [Types](structs.md#field-layout) |
| `default_types` | Decorator that gives a generic class its default type arguments: `@default_types(f64)` | [Types](generics.md#default-type-arguments) |
| `elementwise` | Decorator, in the standard library only, that applies a function of numbers to arrays element by element; a compile error in a program's own files | [Math functions on arrays](array-functions.md#on-arrays) |
| `builtin` | Decorator, in the standard library only, that declares a function the runtime implements; a compile error in a program's own files | [Decision 0072](../decisions/0072-builtin-declarations.md) |
| `Callable` | The type of a function passed as an argument | [Types](function-types.md#functions-as-arguments) |
| `Number`, `Float`, `VectorSpace`, `Hashable` | Standard traits that bound a type parameter, as in `def rk4_step[S: VectorSpace](...)` | [Types](generics.md#traits) |
| `Protocol` | Base that makes a class a trait: `class Body(Protocol)` | [Types](generics.md#declaring-a-trait) |
| `Embed` | A struct field whose fields and methods the outer struct reaches: `particle: Embed[Particle]` | [Types](generics.md#embedded-structs) |
| `File` | An open text file, the type `open` returns | [Files and processes](files-and-processes.md) |
| `Dyn` | Reserved for a value of any type with a trait, `Dyn[Body]`; an error until roadmap 3.5 | [Types](generics.md#declaring-a-trait) |

Python's own built-in names that the language keeps, with their Python meaning where it applies:
`print`, `len`, `range`, `round`, `abs`, `min`, `max`, `sum`, `any`, `all`, `chr`, `ord`,
`enumerate`, `zip`, `sorted`, `reversed`, `int`, `float`, `complex`, `bool`, `str`, `list`, `tuple`, `True`, `False`, `None`,
`Exception`, `Warning` and the [warning categories](warnings.md#categories), `Enum` and `open`,
which [Files and processes](files-and-processes.md) describes.
[Everyday built-in functions](built-in-functions.md) shows those that have no chapter of their own.

`print(a, b, ...)` writes its arguments to standard output as Python does: separated by one space,
followed by a line end. A float prints as Python's `repr` writes it, with the fewest digits that
read back as the same value: `0.1`, `2.0`, `0.30000000000000004`, and an exponent below `1e-4` or
from `1e16` up, as in `1.5e-05` and `1e+16`. An `f32` prints the fewest digits that read back as
the same `f32`, so `f32(0.1)` prints `0.1`. When two strings of that length both read back, the
one nearer the value wins, and a value halfway between them takes the even last digit, as in
Python and NumPy: `f32(45635.3125)` prints `45635.312`. As NumPy prints a `float32`, an `f32`
takes an exponent from `1e6` up, not `1e16`, so `f32(-2147483648)` prints `-2.1474836e+09`
rather than digits it does not hold, and below `1e-4`. An f-string with no presentation letter,
`f"{x}"` or `f"{x:>14}"`, writes an `f32` the same way. A `bool` prints `True` or `False`.

```python
def main():
    print("mean:", (1.0 + 2.0) / 2.0)  # mean: 1.5
    print(1e16, 3 > 2)                 # 1e+16 True
```

### What `print` writes for each value

| Value | Printed |
| --- | --- |
| A number or a `bool` | As above: `1.5`, `-3`, `True` |
| A `str` | Its characters, without quotes |
| `None` | `None` |
| A `T \| None` | The `T` when there is one, else `None` |
| A [union](structs.md#unions-of-structs) | The member it holds, as that member prints: `Dirichlet(value=300.0)` |
| A tuple | `(1, 2.5)`; one item keeps its comma, `(1,)`; the empty tuple is `()` |
| An enum member | The enum's name and the member's: `Phase.GAS` |
| An error | Its message, as Python's `str(error)`; one inside a list or a tuple as its `repr`, `ValueError('no such mass')` ([What an error prints](errors.md#what-an-error-prints)) |
| A struct | The type's name, then each field by name, in declaration order: `Point(x=1.0, y=2.0)`, as a Python dataclass prints; or what its class's [`__str__` or `__repr__`](structs.md#how-a-class-prints-__str__-and-__repr__) returns |
| A list | `[1, 2, 3]`; the empty list is `[]` |
| A dict | `{'a': 1, 'b': 2}`, its entries in insertion order; the empty dict is `{}` |
| A set | `{1, 2}`, its elements in the order they were added; the empty set is `set()` |
| An `Array` or `Fixed` array | As NumPy prints an `ndarray`: `[1.  2.5]`, rows on their own lines, only the corners of more than 1000 elements ([Printing arrays](array-functions.md#printing)) |

Inside a tuple, a struct, a list, a dict or a set, each item, field, element, key and value is written as Python's `repr` writes it, so a
`str` is quoted: `('argon', 39.95)`, `Atom(name='argon')`, `['He', 'Ne']`, `{'Ar': 39.948}`. A string holding a single quote and
no double quote is quoted with double quotes, `"it's"`, as in Python. A generic struct prints
without its type arguments, `Pair(first=1, second=2)`, and an enum member prints `Phase.GAS`
everywhere, where Python's `repr` inside a container would write `<Phase.GAS: 3>`
([Differences from Python](differences-from-python.md)). An array prints as NumPy prints an
`ndarray` there too, `Grid(cells=[1. 2. 3.])`
([decision 0033](../decisions/0033-printing-arrays.md)).

Printing costs one call into the runtime per number, `bool` or `str` it writes; a struct of ten
fields is ten calls and its punctuation, all chosen when the program is compiled. A list or a
dict is a loop that runs when the program does: one call per element and per `, `, plus, for a
dict, one call per entry to find the next. An array is one call, which formats at most 1000
elements.

### `sep=` and `end=`

`sep=` replaces the space between values and `end=` replaces the line end, each with a `str`.
`None` keeps the default, as in Python. A `sep=` or `end=` of another type is a compile error.
`file=` sends the output to a file or to standard error, and `flush=True` writes it out at once:
see [Standard streams](files-and-processes.md#standard-streams). Any other keyword is a compile
error.

```python
class Point(Struct, Copy):
    x: f64
    y: f64


def main():
    print(Point(1.0, 2.0))                # Point(x=1.0, y=2.0)
    print(("argon", 39.95), None)         # ('argon', 39.95) None
    print(1, 2, 3, sep=", ")              # 1, 2, 3
    print("step", 4, end=": ")
    print("done")                         # step 4: done
```

Output that `end=` leaves without a line end still appears when the program ends, and before the
message of a panic.

### `enumerate`, `zip` and `reversed`

These three walk sequences in a `for` loop or a comprehension, as in Python. The sequences are
those a `for` loop takes: arrays, lists, strings, tuples of one type, `range` and a class with
[a length and an index](class-indexing.md#loops). `enumerate` also goes over a set, a `dict`, its
`keys()`, `values()` and `items()`, a file and an [iterator](#iterators), as in
`for i, (name, mass) in enumerate(masses.items()):`, when the target takes the count and the value
apart and `start` is a number or a variable. `zip` and `reversed` of these are errors for now: put
a `dict`'s keys in a list first, `[key.copy() for key in d]`.

- `enumerate(values)` gives `(count, value)` pairs, counting from 0, or from `start` when given:
  `enumerate(values, 1)` or `enumerate(values, start=1)`. The count is an `int`, and one past
  the largest `int` panics in a debug build, as any `+` does.
- `zip(a, b, ...)` gives a tuple of one element from each sequence, and stops at the end of the
  shortest, as Python does. With `strict=True`, sequences of different lengths panic before the
  first pass, where Python raises `ValueError` after the last whole one. It takes at least one
  sequence.
- `reversed(values)` gives the elements from the last to the first. It takes a sequence whose
  length is known, so not `enumerate` or `zip`; reverse the sequences inside instead,
  `zip(reversed(a), reversed(b))`. Of a `str` it gives the characters from the last, from a copy
  of the text turned round once before the loop, as `text[::-1]` makes; of anything else it copies
  nothing.
- A `range` inside them may have a step known only when the program runs; a step of zero panics,
  as in a plain loop.

```python
def main():
    names = ["argon", "neon", "xenon"]
    masses = Array([39.948, 20.180, 131.29])
    for i, (name, mass) in enumerate(zip(names, masses), start=1):
        print(i, name, mass)          # 1 argon 39.948, then 2 neon 20.18, ...
    for k in reversed(range(3)):
        print(k)                      # 2, then 1, then 0
    spectra = {"Vega": "A0", "Sun": "G2"}
    for i, (star, kind) in enumerate(spectra.items()):
        print(i, star, kind)          # 0 Vega A0, then 1 Sun G2
```

None of them builds a list or copies a sequence: the loop reads each sequence in place at its own
position, `reversed` from the end, so they cost no more than indexing by hand. A loop over
elements that are not copied, such as the `str`s above, borrows each one, as a plain `for` loop
does ([values and references](values-and-references.md)).

## Names and style

Names follow Python's rules. By convention, functions, variables and modules are `snake_case`,
types are `CapWords` and constants are `UPPER_CASE`; the formatter and linter enforce what Python
tools already enforce. A name starting with `_` is private to its module.

## The name `_`

`_` stands for a value the program does not need. It holds nothing, as in `case _:`, so each `_`
may be given a value of another type, where any other name keeps one type for its whole function:

```python
def main():
    total = 0.0
    for _ in range(3):
        total += 0.5
    slope, _ = (total, "metres")
    print(slope)
```

```text
1.5
```

- **Reading it is an error**, `print(_)`, `_ += 1` and a parameter named `_` included:

  ```text
  error: `_` holds nothing, so it cannot be read
   --> main.byn:3:15
    |
  3 |         print(_)
    |               ^ read here
    = note: `_` stands for a value the program does not need; to use the value, write a name such as `value` in place of `_`, where it is set and here
  ```

- **The value is dropped at once** in `_ = e` and `a, _ = e`, as a call on its own line drops its
  result. Give it a name to keep it to the end of the function. A loop's `_` holds its value for
  the pass, and `with open(path) as _:` keeps the file open for the block.
- **Everything else is as for a name.** `_ = xs` moves `xs`, `_: int = e` checks the type, and a
  call that can raise must still be handled.
- Only `_` itself is special. `__` and `_count` are ordinary names.

The rule is [decision 0113](../decisions/0113-underscore-holds-nothing.md).

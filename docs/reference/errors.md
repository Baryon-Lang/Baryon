# Errors and panics

[What works and what is coming](status.md#errors-and-panics) says which parts of this chapter the
compiler builds into programs yet.

A program meets two kinds of failure, and the language keeps them apart:

- An **error** is a failure the program expects and can handle: a solver that does not converge, a
  file that does not exist. Errors use Python's `raise` and `try`, but compile to ordinary return
  values ([decision 0005](../decisions/0005-error-handling.md)).
- A **panic** is a bug: an index out of range, a failed `assert`. It stops the program and cannot
  be caught.

## Declaring an error type

An error type is a class with the base `Exception`. Its fields are declared like a struct's:

```python
class ConvergenceError(Exception):
    """Conjugate gradient did not reach the tolerance within the allowed iterations."""

    iterations: int
    residual: f64
```

`ConvergenceError(1000, 3.2e-6)` builds one, with arguments in field order. An error type is not
part of a hierarchy ([decision 0015](../decisions/0015-no-class-inheritance.md)): `Exception`
is a marker, as `Struct` is, and an error type cannot have another error type as its base. Where
Python code would catch a base class, list the error types instead: in `Raises` as a union, and
in `except` as a tuple.

### Error types the language provides

Eight error types need no declaration or import, as in Python. Each is an ordinary class of the
standard library's own Baryon source ([decision 0038](../decisions/0038-standard-library-in-baryon.md)),
so it is raised, caught and read like one of the program's own.

| Type | Fields | Raised by |
| --- | --- | --- |
| `ValueError` | `message: str = ""` | `int(text)` and `float(text)` of text that is not a number ([decision 0037](../decisions/0037-reading-numbers-from-text.md)), a subscript of a NetCDF variable or an HDF5 dataset with a step of zero, or a negative step for HDF5, with the package's message ([Data files](hdf5-files.md)), and any program that raises it |
| `OSError` | `kind`, `errno`, `strerror`, `filename` | Files, the environment and processes ([Files and processes](files-and-processes.md)) |
| `EOFError` | none | `input()` at the end of standard input ([Standard streams](files-and-processes.md#standard-streams)) |
| `KeyError` | `message: str = ""` | Reading a FITS header's card that is missing or of another type ([Data files](data-files.md#headers), [decision 0044](../decisions/0044-fits-images-and-headers.md)), or a NetCDF file's variable or dimension that is missing ([decision 0047](../decisions/0047-netcdf-classic-files.md)), or an HDF5 file's object or attribute that is missing, with h5py's message ([decision 0052](../decisions/0052-hdf5-files.md)), and any program that raises it. A `dict`'s missing key panics instead |
| `IndexError` | `message: str = ""` | A subscript of a NetCDF variable or an HDF5 dataset with an index out of bounds, with `netCDF4`'s or h5py's message ([Data files](data-files.md#netcdf-files), [decision 0047](../decisions/0047-netcdf-classic-files.md), [decision 0052](../decisions/0052-hdf5-files.md)), and any program that raises it. A list's or an array's index out of bounds panics instead |
| `StopIteration` | none | A class's `__next__`, to end the `for` loop over it ([Iterators](syntax.md#iterators), [decision 0053](../decisions/0053-with-and-for-on-user-classes.md)) |
| `AttributeError` | `message: str = ""` | Reading an attribute of a NetCDF file or variable that is missing, with `netCDF4`'s message, or of another type ([Data files](data-files.md#netcdf-files), [decision 0047](../decisions/0047-netcdf-classic-files.md)), and any program that raises it |
| `RuntimeError` | `message: str = ""` | A root finder of `optimize` that runs out of iterations, with SciPy's message ([Root finding](optimize.md#failures), [decision 0071](../decisions/0071-optimize-api.md)), and any program that raises it |

```python
def positive(mass: f64) -> Raises[f64, ValueError]:
    if mass <= 0.0:
        raise ValueError("mass must be positive")
    return mass
```

A module that declares its own class of the same name uses its own, since the library never
hides a program's names.

### What an error prints

`print(error)`, `str(error)` and `f"{error}"` write what they write in Python: the error's message.

```python
def main() -> None:
    try:
        mass = float("heavy")
    except ValueError as error:
        print(error)          # could not convert string to float: 'heavy'
        print(f"{error!r}")   # ValueError("could not convert string to float: 'heavy'")
```

| Error | Written as | `{error!r}` |
| --- | --- | --- |
| `ValueError`, `IndexError`, `AttributeError`, `RuntimeError` | Its message | `ValueError('no such mass')` |
| `KeyError` | Its message in quotes, `'MASS'`, as Python writes the key | `KeyError('MASS')` |
| `OSError` | `[Errno 2] No such file or directory: 'heat.toml'`, without the number or the path when there is none, and with the path once when the message starts with it | `OSError(2, 'No such file or directory')` |
| `EOFError`, `StopIteration` | Nothing | `EOFError()` |
| A class of a program or a library | What its [`__str__`](structs.md#how-a-class-prints-__str__-and-__repr__) returns; without one, its `message`, when it has a field `message: str`; without that, its fields, `ConfigError(line=3, path='heat.toml')` | What its `__repr__` returns, or its fields |

An error with a `message` and other fields prints the message alone. To show the others, define
`__str__`, or print them: `print(error, error.iterations)`.

## Functions that can fail

A function that can fail says so in its return type with `Raises[T, E]`: it returns a `T`, or fails
with an `E`. Several error types are written as a union, `Raises[T, ParseError | IOError]`, or as
an alias of one, `ReadErrors = ParseError | IOError`, and a function that returns nothing on
success uses `Raises[None, E]`. A function raises at most 256 error types; join related ones
into one type with a field that tells them apart.

```python
def solve(
    matrix: CsrMatrix, b: Array[f64, 1], tolerance: f64, max_iterations: int
) -> Raises[Array[f64, 1], ConvergenceError]:
    ...
    raise ConvergenceError(max_iterations, sqrt(residual_squared))
```

- `raise E(...)` inside the function returns the error to its caller. Nothing unwinds: the error
  travels back as a return value, and every local value is destroyed on the way out, as on any
  return.
- `raise` is allowed only in a function whose `Raises` lists that error type.
- `raise StopIteration`, the class alone, is `raise StopIteration()`, as in Python: the error is
  built with no arguments, so each of its fields needs a default. `raise ValueError` has the empty
  text as its message.

### A constructor that raises

A struct's `__init__` may raise as a function does: `def __init__(self, d: f64) ->
Raises[None, OutOfRange]` makes calling the class raise `OutOfRange`, handled as any raising
call is
([decision 0068](../decisions/0068-struct-init.md#amendment-2026-12-09-a-constructor-may-raise)).
A raise part way builds nothing: the fields already set are dropped once, and `__del__` does
not run.

## Calling a function that can fail

Inside a function that can fail, calling another fallible function passes its errors on
automatically, as an exception would propagate in Python. Every error type the callee can raise
must be in the caller's `Raises`, or be handled by a `try` around the call; the compiler checks
this and names the error type that is not covered.

A function that cannot fail must handle every error of every fallible call it makes:

```python
def main():
    try:
        x = solve(matrix, b, 1e-10, 1000)
        print(f"converged; centre value {x[centre]:.6f}")
    except ConvergenceError as error:
        print(f"no convergence after {error.iterations} iterations")
```

- Each `except` names one error type, or a parenthesized tuple of them, and may bind the error to a
  name with `as`. A name bound by a tuple `except` has no single type yet, so reading it, even to
  print it, is a compile error; give each error type its own `except` to use the error. A bare
  `raise` still raises it again.
- The name `as` binds belongs to its `except` block, as in Python, which deletes it when the block
  ends. Each `except` of a `try` can use the same name, `except ValueError as error:` and
  `except ConvergenceError as error:`, each with its own type, and the name is not defined after
  the block. Unlike Python, a variable of the same name outside the block keeps its value. The
  error is dropped when the block ends, so its `__del__` runs there, unless the block moved it.
- `raise e` moves `e` into the error, as `return e` moves a value out of a function, so the
  rules of moves apply to it: a parameter taken read-only, a list element or a field of a struct
  with `__del__` cannot be raised this way, and a variable raised is moved for any code after
  the `try` that caught it. Raise a new error, `raise MyError(e.msg)`, or take the parameter as
  `Owned[...]`.
- A bare `raise` inside an `except` block raises the caught error again, so the function must
  declare it in its `Raises` or a `try` around the block must handle it. When the block names the
  error, `except E as e:`, a bare `raise` moves `e` as `raise e` does, so after the block moved
  `e` or a field of it, `m = e.msg`, a bare `raise` is the error "`e` was moved". After the
  block assigns `e` a new value, a bare `raise` is an error too, since Python would raise the
  error caught, which the block no longer holds: write `raise e`, or give the new value another
  name. The bare `raise` moves `e` even inside a `try` that catches it again, so a later
  `saved = e` is the error "`e` was moved": read what you need from `e` first. For the same
  reason a bare `raise` inside a loop in the block, caught by a `try` inside that loop so the
  loop goes on, is an error: the next pass would raise the moved error again (roadmap
  1.9.1174). A loop that leaves after it, by `break` or by letting the error out, is fine.
- A call computes its arguments left to right, and an `Owned` argument moves only when the call
  starts, also when it is converted to a wider parameter type, `Cat` into `Cat | None`, or chosen
  by a conditional of names, fields or literals. So when a later argument fails, a handler can
  still read the variable, and a later argument that changes it changes what the call receives,
  as in Python (roadmap 1.9.403); a field passed `Owned` beside a later argument that changes
  its owner, `take_text(cat.name, rename(cat))`, is a compile error, since Python passes the field
  as it was before the change (roadmap 1.9.414). A conditional with a branch that calls something,
  `Cat(name) if fresh else cat`, is built where it stands, since that call runs in its place: its
  variables move there, and a later argument that uses one is a compile error for now.
- An assignment computes its value before its target, as Python does: in `d[key(s)] = load()`,
  `header[take(s)] = value()` or `f.attrs[take(s)] = value()`, an error from the value reaches
  the handler before the key has moved `s` (roadmap 1.9.1179).
- Errors do not chain: `raise ... from` is an error. An error that needs the one that led to it
  keeps it in a field, `raise LoadError(path, cause=error)`, where a handler can read it
  ([decision 0034](../decisions/0034-no-error-chaining.md)).
- A `try` handles the errors of the calls in its body; an error type no `except` names passes on to
  the caller, which must allow it.
- `try` and `except` compile to a branch on the returned value. When no error occurs, the cost is
  that one branch per fallible call, the same as checking a `Result` in Rust.

Reading a [property that raises](properties.md#properties-that-raise), `star.distance`, follows
the same rules as a call.

The editor marks every call that can fail, because the source alone does not show which calls may
return early.

## Code for when nothing failed

An `else` block after the `except` clauses runs when the `try` body finished with no error:

```python
def doubled(text: str) -> str:
    try:
        number = int(text)
    except ValueError:
        return f"{text!r} is not a number"
    else:
        return f"twice {text} is {number * 2}"


def main():
    print(doubled("21"))     # twice 21 is 42
    print(doubled("one"))    # 'one' is not a number
```

It keeps the `try` body to the one call that may fail. As in Python, the `except` clauses do not
catch an error raised in `else`: it goes to a `try` further out or to the caller. A `return`,
`break` or `continue` in the body skips `else`, and `finally` runs after it. What the body assigned
is known in it. It compiles to what the same lines at the end of the body do.

## Cleaning up with `finally`

A `finally` block runs when its `try` ends, however it ends:

```python
class Refused(Exception):
    reason: str


def measure(volts: f64) -> Raises[f64, Refused]:
    print("shutter open")
    try:
        if volts > 5.0:
            raise Refused("too bright")
        return volts * 2.0
    finally:
        print("shutter closed")


def main():
    for volts in [1.5, 9.0]:
        try:
            print(measure(volts))
        except Refused as error:
            print(error.reason)
```

This prints `shutter open`, `shutter closed`, `3.0`, then `shutter open`, `shutter closed`,
`too bright`: the block runs after `return` has computed its value and before the caller sees it.
Memory and files opened by `with` need no `finally`, since every value is freed when its owner goes
out of scope. Use it for a step that is not tied to one value; when it is, a
[context manager](syntax.md#with-and-context-managers) keeps the step in one place.

- **It runs on every way out:** falling through, an error no `except` of this `try` catches, one
  raised in an `except` block, `return`, and `break` or `continue` of a loop around it. Nested
  blocks run from the inside out, `with` blocks among them. `except` clauses are optional.
- **An error it raises replaces the one on its way out,** as in Python, and the function must allow
  it or handle it further out.
- **`return`, `break` and `continue` cannot leave it.** They would hide the error on its way out;
  Python 3.14 warns about them for that reason. A loop inside the block may use its own.
- **A bare `raise` cannot be in it.** The error on its way out goes on by itself.
- **It sees what every way in agrees on.** A variable is assigned in the block only when no error
  can come before the assignment, and one that any way moved cannot be read. `return words` moves
  `words`, so a block that reads it needs `return words.copy()`; Python shares the list instead.
- **A panic does not run it.** A panic is a bug and stops the program where it is
  ([Panics](#panics)); Python runs `finally` for an `AssertionError` or an `IndexError`.

The block is built once however many calls in the `try` can fail, so it adds one stored number and
one branch to each way out. A program without `finally` is unchanged.

## `main`

`main` may fail: `def main() -> Raises[None, ConfigError]`. An error that reaches the end of `main`
prints the calls it left, then its class and [its text](#what-an-error-prints), as Python's
traceback does, and ends the program with exit status 1. This program reads a number from a word:

File `weigh/main.byn`:

```python
def weight(text: str) -> Raises[float, ValueError]:
    return float(text)


def total(line: str) -> Raises[float, ValueError]:
    result = 0.0
    for word in line.split():
        result += weight(word)
    return result


def main() -> Raises[None, ValueError]:
    print(total("7.8 heavy 2.7"))
```

```text
$ baryon run weigh
backtrace, most recent call last:
  main.main at ./weigh/main.byn:13:11
  main.total at ./weigh/main.byn:8:19
  main.weight at ./weigh/main.byn:2:12
error: ValueError: could not convert string to float: 'heavy'
```

Read it from the bottom: the error, then the line that raised it, then who called that. All of it
goes to standard error, so what the program prints to a file stays clean.

- The last call is where the error was raised first, also when an `except` block raises it again
  with a bare `raise` or `raise error`. A new error raised there starts at its own `raise`.
- An error kept in a list, a field or an `E | None` variable and raised later starts at that later
  `raise`. This is where Python differs: a loop that tries a download three times, keeps the error
  with `last = error` and ends with `raise last` shows the line of `raise last`, and Python also
  shows where the error came from. Print the error where it is caught to see that.
- The calls are listed as [a panic's are](#the-backtrace). A thread remembers the last 256 steps of
  its errors; of a longer way the list keeps both ends and says how many calls it leaves out.
  After that many, an error caught and raised again with a bare `raise` shows the line of that
  `raise` for the function that caught it, not of the call inside `try`.
- **Only a debug build lists the calls**, which `baryon run` and `baryon test` make. A program built
  with `--release` prints the `error:` line alone: noting the calls would cost time in every loop
  that raises errors. Run it without `--release` to see them.
- What it costs a debug build: about 5 ns for each error raised and 5 ns for each function it passes
  through, and no memory. A million errors raised and caught took 8.5 ms in place of 3.8 for a small
  class of one's own, 91 ms before and after for `int("x")`, and 104 ms in place of 91 when that
  error passed through three functions first. Python 3.13 takes 245, 660 and 840 ms.
- The `error:` line comes last and the exit status is 1 in every build. How the calls are written
  may change in any 1.x release, so a script should not read them.

An error whose text would leave out a field, one with more than a `message` and no `__str__`, is
printed with all its fields instead:

```text
error: ConfigError(line=3, strict=True, path='heat.toml')
```

Under a file that is not there, a second line says where it was looked for, which is the folder the
program was started in and not the one its source is in:

```text
error: OSError: [Errno 2] No such file or directory: 'm31.fits'
  = note: there is no such file in /home/ada/night, where the program was started
```

When the folder itself is missing, as for a plot saved to `plots/m31.png`, the line names the folder;
`os.makedirs("plots", exist_ok=True)` makes it.

## Panics

These panic:

| Failure | Message names |
| --- | --- |
| Index out of range | The index, the dimension and its length |
| A list or an array unpacked into another number of names, `a, b = [1, 2, 3]`, where Python raises `ValueError` | Both counts: `too many values to unpack (expected 2, got 3)` |
| Slice out of range | Its start and stop, the dimension and its length |
| A slice step of zero | Nothing more: `slice step cannot be zero`, as Python says |
| Array shapes that do not match in whole-array arithmetic | Both shapes |
| `assert` with a false condition | The value of its [message](#the-message-of-an-assert), or the condition's source when it has none |
| Integer division or `%` by zero | The operation |
| A conversion that cannot hold the value, such as `u8(300)` | The value and the target type |
| Integer overflow, in debug builds ([Types](types.md#integer-overflow)) | The operation and its operands |
| A negative exponent in integer `**` | The exponent |
| A `range` whose step is zero, where Python raises `ValueError` | Nothing more: the step is zero |
| [Too many nested calls](#too-many-nested-calls), as when a function calls itself without an end, where Python raises `RecursionError` | The function that has the most calls open |

A panic prints its message and the source location, a [backtrace](#the-backtrace) and, for the
failures a Python programmer may not expect, a last line that starts with `note:` and says what to
do: which indices would have been right, or that `d.get(key)` gives `None` for a missing key. The
texts of all of these may change in any 1.x release. It ends the
program with exit status 101, so a script can tell a panic from an error that reached the end of
`main` (status 1). A panic in any iteration of a parallel loop ends the whole
program.

### The message of an `assert`

`assert condition, message` prints the message's value when the condition is false, as Python
does. The message is any value `print` can show: text, an f-string, a number, a list, a struct.

```python
def mean_age(ages: list[f64]) -> f64:
    total = 0.0
    for i, age in enumerate(ages):
        assert age >= 0.0, f"the age at {i} is {age}, which is below zero"
        total += age
    assert len(ages) > 0
    return total / f64(len(ages))
```

`mean_age([31.0, -4.0])` ends the program with

```text
panic: assertion failed: the age at 1 is -4.0, which is below zero
  --> main.byn:4:9
```

and `mean_age([])`, whose `assert` has no message, with `panic: assertion failed: len(ages) > 0`.

- **The message costs nothing while the condition holds.** It is computed only when the condition
  is false, so it may call a function, and an `assert` inside a loop costs its condition alone.
- **What the condition rules out holds in the message.** In `assert x is None, f"x is {x:.2f}"`,
  `x` is a number in the message.
- **A message that fails gives its own failure**, as in Python: one that raises raises its error in
  place of the panic, and the function declares that error or catches it as for any call.
- **In a [loop on a GPU](gpu.md#loops-on-the-gpu)** a message that is plain text is printed. Any
  other is not computed there, and the panic shows the source of the condition and the message.

### Too many nested calls

A function that never stops calling itself fills the stack, the memory that holds the open calls.
The program then ends with status 101 and says which function it was:

```python
def countdown(n: int) -> int:
    rest = [n]
    return countdown(n - 1) + rest[0]


def main():
    print(countdown(3))
```

```text
panic: too many nested calls of `main.countdown`: the stack ran out
backtrace, most recent call last:
  main.main at /home/ada/heat/main.byn:7:11
  main.countdown at /home/ada/heat/main.byn:3:12
  main.countdown at /home/ada/heat/main.byn:3:12
  main.countdown at /home/ada/heat/main.byn:3:12
  [previous line repeated 65319 more times]
  main.countdown at /home/ada/heat/main.byn:2:12
```

- **There is no fixed number of calls**, where Python stops at 1,000. The more locals a function has,
  the fewer of its calls fit. The function above has room for about 65,000 in a debug build and more
  in a release build. The main thread's stack is 8 MB on most systems, `ulimit -s` shows and changes
  it, and the other threads of a `prange` loop have 4 MB each.
- **Rarely, the message comes alone**, after about ten seconds and without a function's name: when
  the stack ran out inside a function of the system that the report needs too, which may happen on
  macOS. On a machine that is busy with other programs the report takes longer and is whole.
  There the last line, the place where the stack ran out, may also be missing.
- **It cannot be caught**, as no panic can. A function that may go deep on real data, such as one that
  walks a tree of any depth, is better written as a loop with a list of what is left to do.
- **Calls cost nothing for it.** The processor notices the end of the stack.
- A release build can turn such recursion into a loop, as in `return down(n + 1)` and
  `return down(n + 1) + 1`, which then runs without an end in place of stopping.

### The backtrace

The backtrace lists the calls that led to the panic, most recent last as Python's traceback does,
each as the function and its file, line and column. Calls the optimizer inlined keep their own
line:

```text
panic: index 4 is out of range for dimension 0 of length 4
  --> main.byn:2:19
backtrace, most recent call last:
  main.main at /home/ada/heat/main.byn:11:11
  main.total at /home/ada/heat/main.byn:7:12
  main.pick at /home/ada/heat/main.byn:2:19
note: the indices go from 0 to 3
```

A call that repeats, as in recursion, is listed three times with a line that counts the rest, as in
Python, and a list still longer than 20 entries shows the first ten and the last ten.

Debug and release builds both include the debug information a backtrace needs
([`baryon build`](commands.md#debug-and-release-builds)), so every panic prints one. A program without that information
prints the message and location only.

In a release build the optimizer can join calls of one function from two lines, such as those of an
`if` and its `else`, into one call that belongs to neither line. The check that failed always keeps
its line; a caller whose line was lost this way is listed as `main.main at an unknown line`, and
one joined from two calls on the same line has no column. A debug build has them all.

The body of a `prange` loop is a function of its own in the list, `main.fill.body0` for the first
such loop of `main.fill`. It comes without its callers when another thread than theirs ran it.

Panics cannot be caught, by `try` or anything else. A bug that could be caught would be a bug that
could be ignored, and a simulation that ignores an index error produces wrong numbers that look
right. This is the largest difference from Python, where every failure is an exception.

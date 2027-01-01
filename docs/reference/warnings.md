# Warnings

[What works and what is coming](status.md#warnings) says which parts of this chapter the compiler
builds into programs yet.

A warning tells the person running a program that a result is suspect, without stopping it: a
date past the leap-second table, an integral that did not converge to the asked tolerance, a
function that will go away. Baryon's `warnings` module has Python's names and prints Python's
lines ([decision 0082](../decisions/0082-warnings.md)).

| Name | What it does |
| --- | --- |
| [`warn(message, category=UserWarning, stacklevel=1)`](#warn) | Issues a warning |
| [`simplefilter(action, category=Warning, lineno=0, append=False)`](#filters) | Adds a filter for a category |
| [`filterwarnings(action, message="", category=Warning, module="", lineno=0, append=False)`](#filters) | Adds a filter for a message, a category, a module and a line |
| [`resetwarnings()`](#filters) | Removes every filter, the defaults included |
| [`@deprecated(message)`](#deprecations) | Marks a function, method or class whose every call is a compiler warning |
| [`catch_warnings(record=False)`](#catch_warnings) | A `with` block whose filter changes end with it, and which can keep its warnings |

## Categories

A category is a class with the base `Warning`, a marker the way `Exception` is one for errors.
Its body holds a docstring and nothing else: the category names a kind of warning, and the
message says what happened.

```python
import warnings


class ErfaWarning(Warning):
    """An ERFA routine gave a result outside the range it is accurate in."""


def main():
    warnings.warn("dubious year", ErfaWarning)
```

Python's built-in categories are there without an import: `UserWarning`, `DeprecationWarning`,
`PendingDeprecationWarning`, `FutureWarning`, `RuntimeWarning`, `ResourceWarning` and
`ImportWarning`. Categories do not inherit from one another
([decision 0015](../decisions/0015-no-class-inheritance.md)), so a filter for `Warning` matches
every category and a filter for any other category matches that one alone.

A field or a method in a category's body is an error:

```text
error: a warning category has no fields or methods
 --> main.byn:4:5
  |
4 |     steps: int
  |     ^^^^^^^^^^ not allowed in a category
```

## `warn`

`warn(message, category=UserWarning, stacklevel=1)` sends the warning through the
[filters](#filters). If they show it, it goes to standard error as one line, the file, the line
of the `warn` call, the category and the message, as Python prints it without the source line
Python adds below:

```text
main.byn:9: ErfaWarning: dubious year
```

`stacklevel=2` blames the line that called the function instead, as a library function does
to point at the user's call rather than at itself:

```python
import warnings


def checked_steps(steps: int) -> int:
    if steps > 1000:
        warnings.warn("many steps", RuntimeWarning, stacklevel=2)
    return steps


def main():
    checked_steps(5000)
```

This prints `main.byn:11: RuntimeWarning: many steps`. The compiler passes each call's line to
the function as a hidden argument, so it costs nothing until a warning is shown. Not built
yet, each an error that says so (roadmap 1.7.23): `stacklevel` above 2; `stacklevel=2` in
`main` or a `@test` function, which no function calls, in a special method such as
`__init__`, which the language calls for you, in a method of a class that implements a trait,
or inside a `prange` or `simd` loop; and passing such a function as a `Callable`.

## Filters

Each warning is checked against the filters, newest first, and the first that matches decides
its action. A filter matches when each of its fields does: `message` the start of the warning's
text, ignoring case; `category` the warning's category, or any of a tuple of them, such as
`(ErfaWarning, RuntimeWarning)`; `module` the start of the name of the module the `warn` call is
in, such as `main` or `erfa`, where Python's `__main__` names `main` too; and `lineno` its line,
where 0 matches every line and a negative number panics, as Python raises. A standard module
kept in several files counts as one: `erfa` matches a warning shown at `<std>/erfa_common.byn`.
With no matching filter the action is `"default"`.

| Action | The warning is |
| --- | --- |
| `"default"` | Shown the first time for each line, category and text |
| `"once"` | Shown the first time for each category and text, wherever it is issued |
| `"module"` | Shown the first time for each module, category and text |
| `"always"` | Shown every time |
| `"ignore"` | Never shown |
| `"error"` | A panic with the warning's line, category and message |

`simplefilter` and `filterwarnings` put a filter first, or last with `append=True`. A filter equal
to one already there moves to the front, and with `append=True` stays where it is. Any change to the
filters forgets what the `"default"`, `"once"` and `"module"` actions have shown, as in Python, so a
warning shown once shows again. Entering or leaving a [`catch_warnings`](#catch_warnings) block is
such a change.
`resetwarnings()` removes every filter, the defaults below too.

A program starts with Python's default filters: `DeprecationWarning` is shown in `main` and
ignored elsewhere, and `PendingDeprecationWarning`, `ImportWarning` and `ResourceWarning` are
ignored. The `BARYON_WARNINGS` environment variable adds filters before the program runs, in the
syntax of Python's `PYTHONWARNINGS`: entries `action:message:category:module:line` separated by
commas, the later winning, so `BARYON_WARNINGS=error::RuntimeWarning` turns every
`RuntimeWarning` into a panic. A category is given by its class name alone, whatever module it is
from, as in `ignore::NoDetectionsWarning`. A module is the whole name of a module or of the package
it is in, not the start of one. An entry that cannot be read is skipped, and the first use of the
filters says so on standard error, `Invalid -W option ignored: invalid action: 'eror'`, in Python's
words; a category no program has is not noticed. `-W` on
[`baryon run` and `baryon test`](commands.md#warnings-filters)
adds filters the same way.

```python
import warnings


def main():
    warnings.warn("shown once")
    warnings.filterwarnings("ignore", message="noisy")
    warnings.warn("Noisy step")
    warnings.simplefilter("error", RuntimeWarning)
    warnings.warn("bad result", RuntimeWarning)
```

This prints `main.byn:5: UserWarning: shown once` to standard error, hides the second warning,
whose text starts with `noisy` ignoring case, and panics at the third:

```text
panic: RuntimeWarning: bad result (a warning the "error" filter turned into an error)
  --> main.byn:9:5
```

## `catch_warnings`

`with warnings.catch_warnings():` saves the filters when its block starts and puts them back
when the block ends, however it ends, so a block can silence a warning without changing the rest
of the program:

```python
import warnings


def main():
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        warnings.warn("hidden")
    warnings.warn("shown")
```

With `record=True` the block keeps the warnings its filters would show instead of printing
them, a block inside it included, and `records()` gives them as a `list[WarningMessage]`,
oldest first, during the block and after it. A loop over the block's value gives them one at
a time. A block that does not record gives none.

```python
import warnings


def main():
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        warnings.warn("kept")
    for w in caught:
        print(w.message, w.filename, w.lineno)
```

This prints `kept main.byn 7`. A `WarningMessage` has Python's fields `message`, the text
passed to `warn`; `category`, the warning's category; `filename` and `lineno`, the place the
warning names.

`category` holds the category's class name as text, such as `"ErfaWarning"`, which prints as
Python prints a category's `__name__`. To test it, write `warnings.is_category(w.category,
ErfaWarning)` rather than comparing the text: the compiler checks that `ErfaWarning` is a
category, so a misspelt name is an error instead of a test that is never true. Every category
passes `is_category` against `Warning`, as a filter for `Warning` matches every one
([decision 0082](../decisions/0082-warnings.md)).

## Warnings in parallel loops

A `prange` loop's iterations run on several threads at once, so a warning in its body is not
shown the moment it happens. Each thread starts with the filters the loop's thread had when the
loop began and holds back what they do not ignore. When the loop ends, the held warnings are
shown, recorded or turned into a panic in iteration order, exactly as a plain `for` loop over
`range` would have done, so the output is the same on one core and on a hundred
([decision 0082](../decisions/0082-warnings.md)).

```python
import warnings


def step(i: int) -> float:
    if i % 400 == 7:
        warnings.warn(f"slow convergence at step {i}", RuntimeWarning)
    return 1.0


def main():
    total = 0.0
    for i in prange(1000):
        total += step(i)
    print(total)
```

This prints `main.byn:6: RuntimeWarning: slow convergence at step 7`, then the lines for steps
407 and 807, then `1000.0`. A `catch_warnings(record=True)` block around the loop records the
loop's warnings, and one inside the body records that iteration's own. The body can read the
block around the loop too: its `records()` are those from before the loop, the same in every
iteration, and the loop's own join them when it ends, where a plain loop would add each at once.
With the `"error"` action, the panic names the first matching warning in iteration order, after the
warnings before it are shown.

A `simd` body cannot call `warnings.warn`: its iterations run several at a time in one
instruction. Count what you would warn about with a reduction, and warn once after the loop.
Libraries warn once for a loop too (decision 0082, rule 8), since one warning with a count says
more than a thousand lines. The warnings of [`erfa`](erfa.md#errors-and-warnings) count
themselves: a `prange` loop over a thousand dates of which 512 are doubtful shows one warning,
`ERFA function "dat" yielded 512 of "dubious year (Note 1)"`, as `pyerfa` does for an array of
them, where the first of them was issued.

## Warnings of the libraries

[`erfa`](erfa.md), AstroBaryon and Photutils-Baryon warn where `pyerfa`, AstroPy and Photutils do,
with the same text, and return the same values, but for two: `WCSAxes` changes a tick spacing that
its format cannot write without a warning, and `WCS(header)` gives no `FITSFixedWarning`. Their
categories are:

| Category | From | Given for |
| --- | --- | --- |
| `ErfaWarning` | `erfa` | A date or place outside the range a routine is accurate in |
| `AstropyUserWarning` | `astrobaryon.utils.exceptions` | Values that were left out, changed or not usable, and a fit that may have failed: most warnings of both libraries |
| `AstropyDeprecationWarning` | `astrobaryon.utils.exceptions` | A use AstroPy means to stop allowing: `LMLSQFitter` on a model with bounds |
| `NoDetectionsWarning`, `DeblendWarning` | `photutils.utils` | No source or peak found; a source deblended in another mode than the one asked for |
| `VerifyWarning` | `fits` | A FITS card that does not meet the standard, or was changed to |
| `IERSDegradedAccuracyWarning` | `astrobaryon.utils.iers` | A time outside the Earth orientation table, when the table's setting is `"warn"` |
| `AstropyDatetimeLeapSecondWarning` | `astrobaryon.time` | A leap second moved to the next second by `to_datetime` |
| `IllegalHourWarning`, `IllegalMinuteWarning`, `IllegalSecondWarning` | `astrobaryon.coordinates` | An angle text with 24 hours, or 60 minutes or seconds |

In Python most of these are subclasses of `AstropyWarning`, and a filter on it covers them all.
Categories here are flat, so there is no `AstropyWarning`: a filter names each category it means,
several in a tuple.

```python
import warnings

from astrobaryon.stats import sigma_clipped_stats
from astrobaryon.utils.exceptions import AstropyUserWarning
from math import nan
from photutils.utils import NoDetectionsWarning


def main() -> Raises[None, ValueError]:
    data = Array([1.0, 2.0, nan, 3.0])
    print(sigma_clipped_stats(data))
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", (AstropyUserWarning, NoDetectionsWarning))
        print(sigma_clipped_stats(data))
```

The first call warns that `Input data contains invalid values (NaNs or infs), which were
automatically clipped.`, and the second is silent. The place a library's warning names is inside
the library, `<std>/astrobaryon_stats_clip.byn:57`, and a `module` filter matches it by the start
of that file's name.

A warning says what the library noticed, not how to go on, so a program that has to act reads
the result: `None`, a flag or a NaN, as each page says.

## Deprecations

`@deprecated(message)`, or `@warnings.deprecated(message)`, before a `def` or a `class` marks a
function, method or class that is going away, as Python 3.13's `warnings.deprecated` does. Each
call of it, a class's construction included, is a compiler warning that gives the message,
which `baryon check` and the editor show. `baryon build -W error` makes the warnings errors, so a
project can keep its own code free of deprecated calls. Nothing happens when the program runs.

```python
from warnings import deprecated


@deprecated("use `step` instead")
def old_step(x: float) -> float:
    return x + 1.0


def main():
    print(old_step(1.0))
```

`baryon check` prints:

```text
warning: `old_step` is deprecated: use `step` instead
  --> main.byn:10:11
   |
10 |     print(old_step(1.0))
   |           ^^^^^^^^ deprecated
   = note: `@deprecated` marks it; `baryon build -W error` makes this an error (decision 0082)
```

The message is a string written out, since it is read when the program is compiled.

## Methods that are never called

Python calls `__post_init__`, `__setattr__`, `__hash__` and some more methods by itself. Here
nothing does, so a class that defines one gets a compiler warning that says what to write
instead. `baryon check`, the editor, and `baryon build`, `run`, `test` and `watch` show it:

```text
warning: `__post_init__` is never called
 --> main.byn:4:9
  |
4 |     def __post_init__(self) -> None:
  |         ^^^^^^^^^^^^^ Python calls it by itself, Baryon does not
  = note: write `__init__`, which can check and compute: see `__init__` in the reference's page on structs
```

- **The program builds and runs as before.** The warning goes to standard error, and the output
  and the exit status stay as they are. `baryon run` shows it on every run, also when it starts the
  program it kept. Its `-W` filters are for the warnings of the running program, so `-W ignore`
  does not hide this one. `baryon build -W error` shows it and stops, as for
  [any warning of the compiler](commands.md#baryon-build).
- **It goes away** when the method is removed or renamed, or when a file of the program calls it by
  its name, `sample.__post_init__()`. A special method of an [enum](structs.md#enums) cannot be
  called by name either, so there it goes away with the method.
- **The methods** are in the table of
  [Methods that Python calls and Baryon does not](structs.md#methods-that-python-calls-and-baryon-does-not).
  A method that works, such as `__eq__` or `__len__`, gets none, and neither does a method with a
  name of your own.

## Differences from Python

| Python | Here | Why |
| --- | --- | --- |
| The `"error"` action raises the warning as an exception | It panics | A filter set while the program runs cannot add a type to the `Raises` the compiler checked ([decision 0082](../decisions/0082-warnings.md)) |
| A category is a subclass of `Warning`, and a filter matches its subclasses | Categories are flat: a filter for `Warning` matches every category, any other filter its category alone | Baryon has no class inheritance ([decision 0015](../decisions/0015-no-class-inheritance.md)) |
| `message` and `module` are regular expressions matched at the start | Both are plain text matched at the start, `message` ignoring case | Plain text is what the ported libraries pass; filters that take patterns, now that there is [`re`](regular-expressions.md), are a later step (roadmap 3.26) |
| The main script's module is `__main__` | It is `main`, the module `main.byn` holds; a `module` filter of `"__main__"` or `"main"` matches it | A Baryon program's entry module is `main`, and ported filters spell it `__main__` |
| A shown warning is followed by its source line | Only the first line is printed | Reading the source back needs the file at run time |
| `catch_warnings(record=True) as w` makes `w` a list, read as `len(w)` and `w[0]` | `w` is the block, and `w.records()` gives the list: `len(w.records())`, `w.records()[0]`; `for x in w:` works as in Python | The list is filled by the runtime as the block runs |
| A `WarningMessage`'s `message` is the warning object, printed as its text | `message` is the text | A compiled program makes no warning object |
| A `WarningMessage`'s `category` is the class, tested with `issubclass(w.category, C)` | `category` is the class name as text, tested with `warnings.is_category(w.category, C)` | A class is not a value in Baryon; the test checks `C` when compiling ([decision 0082](../decisions/0082-warnings.md)) |
| `@deprecated` also warns with a `DeprecationWarning` each time the program calls the function | It warns once, when the program is compiled, at each call in the source | The compiler sees every call, so the warning comes before the program runs, at no cost to it ([decision 0082](../decisions/0082-warnings.md)) |
| A test checks a warning with `pytest.warns(Category, match=pattern)` | `bytest.warns(Category, match=start)`, the category checked when compiling and `match=` the start of the message | Baryon's adaptations drop "py" from Python libraries' names; filters match messages by their start too ([Tests](tests.md#checking-a-warning)) |
| A filter's `category` is one class | It may also be a tuple of categories, any of which matches | Categories do not inherit, so a tuple stands in for a common parent |
| Threads share one set of filters, which `catch_warnings` changes for all of them | Each thread has its own; a `prange` loop's threads start with its thread's, and their warnings come in iteration order after the loop | A filter change on one thread cannot race another's, and the output does not depend on the thread count |

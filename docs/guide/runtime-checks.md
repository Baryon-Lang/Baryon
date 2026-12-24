# What is checked when a program runs

[How strict the compiler is](compiler-checks.md) lists the mistakes Baryon refuses before a
program runs. Some mistakes depend on values the compiler cannot know, such as an index read from
a file or a sum that grows past 64 bits. This page lists the checks that wait for those values.
CI runs every program on this page and checks that it prints what is shown.

A failed check is a *panic*: the program prints what went wrong and where, with a backtrace, and
ends with exit status 101. A panic cannot be caught, by `try` or anything else, because a
simulation that carries on past an index error produces wrong numbers that look right. That is the
largest difference from Python, where every failure is an exception.

## Indices

File `bounds/main.byn`:

```python
def main():
    a = [1.0, 2.0, 3.0]
    print(a[-1])
    i = len(a) - 4
    print(a[i])
```

```text
$ baryon run bounds
3.0
panic: index -1 is out of range for dimension 0 of length 3
  --> main.byn:5:13
backtrace, most recent call last:
  ...
note: the indices go from 0 to 2; only a negative number written out, as in `a[-1]`, counts from the end, not one the program works out
```

The literal `a[-1]` reads the last element, as in Python, but a negative index computed while the
program runs is a panic, since in a stencil `u[i - 1]` at `i = 0` is a bug, not a wrap-around.
The backtrace, shown here as `...`, lists each call that led to the panic with its file, line and
column, most recent last, as Python's traceback does. The last line says what to do about it.

## Integers

`int` is a 64-bit integer, not Python's integer of any size. Arithmetic that overflows it panics
in a debug build, which `baryon run` and `baryon test` make:

File `overflow/main.byn`:

```python
def double(n: int) -> int:
    return n + n


def main():
    print(double(4611686018427387904))
```

```text
$ baryon run overflow
panic: integer overflow in `+`
  --> main.byn:2:12
backtrace, most recent call last:
  ...
note: the result does not fit in the integer's type; an `int` goes up to 9223372036854775807, and a `float` goes further, with about 16 digits
```

A release build, `baryon build --release`, wraps around as C does instead, to keep the check out
of inner loops ([decision 0030](../decisions/0030-integer-overflow.md)). Test with a debug build,
which catches the overflow. Float arithmetic never panics: `1.0 / 0.0` is `inf` and `0.0 / 0.0`
is NaN, as in NumPy.

## Every check

| Checked when the program runs | Python does |
| --- | --- |
| An index or a slice out of range, for arrays, lists and `str`s; a negative index computed at run time | Raises `IndexError` for an index; wraps a computed `-1`; cuts a slice past the end short |
| Integer overflow of `+`, `-`, `*`, `**` and `-x`, in a debug build | Grows the integer without limit |
| Integer `//` or `%` by zero, and a negative exponent in integer `**` | Raises `ZeroDivisionError`; gives a float |
| A conversion that cannot hold the value, such as `u8(300)` | Has no sized integers |
| A missing key in `d[k]` | Raises `KeyError` |
| `remove` or `index` of a value that is not in the list | Raises `ValueError` |
| `pop()` from an empty list, and `min` or `max` of an empty list | Raises `IndexError` or `ValueError` |
| Array shapes that do not match in whole-array arithmetic | NumPy raises `ValueError` |
| A `range` or a slice whose step is zero | Raises `ValueError` |
| `assert` with a false condition, in every build | Removes `assert` under `python -O` |

[Errors and panics](../reference/errors.md#panics) lists what each message names.

## Turning a bounds check off

Bounds checks stay on in every build. Where a loop is known to be correct and the check costs
time, `a.unchecked[i]` inside `with unsafe:` skips it for that one access
([Unchecked access](../reference/arrays.md#unchecked-access)). It is the only way to turn a
check off, and the word `unsafe` marks the first place to look when something goes wrong. Every
other rule still holds for an unchecked access: it is the same element to the ownership and
parallel-loop checks.

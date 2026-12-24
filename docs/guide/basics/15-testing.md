# 15. Testing your code

How do you know that a program is right? You try it. A *test* is a trial that is written down, so
that the computer can repeat it whenever you like. This chapter is short, and it may save you more
time than any other.

## A first test

File `leap/main.byn`:

```python
def is_leap(year: int) -> bool:
    return year % 4 == 0 and year % 100 != 0


def main():
    print(is_leap(2024))


@test
def test_ordinary_years():
    assert is_leap(2024)
    assert not is_leap(2023)


@test
def test_centuries():
    assert not is_leap(1900)
    assert is_leap(2000), "2000 was a leap year"
```

```text
$ baryon test leap
running 2 tests
test main.test_ordinary_years ... ok
test main.test_centuries ... FAILED

failures:

---- main.test_centuries ----
panic: assertion failed: is_leap(2000), "2000 was a leap year"
  --> main.byn:18:5
backtrace, most recent call last:
  ...

test result: FAILED. 1 passed; 1 failed
```

A test is a function with `@test` on the line above it. It takes nothing and returns nothing. It
says what should be true with `assert`. `baryon test` finds all the tests, runs each on its own, and
reports.

One of ours failed, and it is right to complain: every fourth century is a leap year after all, and
the function forgot. Fix it and run the tests again:

File `leap/main.byn`:

```python
def is_leap(year: int) -> bool:
    return year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)


def main():
    print(is_leap(2024))


@test
def test_ordinary_years():
    assert is_leap(2024)
    assert not is_leap(2023)


@test
def test_centuries():
    assert not is_leap(1900)
    assert is_leap(2000), "2000 was a leap year"
```

```text
$ baryon test leap
running 2 tests
test main.test_ordinary_years ... ok
test main.test_centuries ... ok

test result: ok. 2 passed; 0 failed
```

The tests stay in the program. They cost nothing when it runs, because `baryon run` and
`baryon build` leave them out. Next month, when you change the function, one command tells you
whether it still works.

> **In Python**
>
> The most used tool for this is `pytest`, which has to be installed. Its tests are functions whose
> names start with `test_`, and they use `assert` in the same way. In Baryon testing is built in,
> and `@test` marks a test.

## What to test

You cannot try every input. Choose the ones where mistakes like to hide:

- **An ordinary case** that you worked out by hand.
- **The edges**: zero, one, the empty list, the first and the last item, a value exactly on a limit.
- **What went wrong before.** Each bug you fix gets a test that would have caught it.
- **What must be refused.** If a function should raise an error, check that it does.

File `stats/median.byn`:

```python
"""The median of a list."""


def median(values: list[f64]) -> Raises[f64, ValueError]:
    """The middle value, or the average of the two middle ones."""
    if len(values) == 0:
        raise ValueError("no values")
    ordered = sorted(values)
    middle = len(ordered) // 2
    if len(ordered) % 2 == 1:
        return ordered[middle]
    return (ordered[middle - 1] + ordered[middle]) / 2.0
```

File `stats/tests.byn`:

```python
from median import median


@test
def test_odd_and_even() -> Raises[None, ValueError]:
    assert median([3.0, 1.0, 2.0]) == 2.0
    assert median([4.0, 1.0, 2.0, 3.0]) == 2.5


@test
def test_one_value() -> Raises[None, ValueError]:
    assert median([7.0]) == 7.0


@test
def test_no_values():
    nothing: list[f64] = []
    try:
        print(median(nothing))
        assert False, "an empty list should be refused"
    except ValueError as error:
        assert error.message == "no values"
```

```text
$ baryon test stats
running 3 tests
test tests.test_odd_and_even ... ok
test tests.test_one_value ... ok
test tests.test_no_values ... ok

test result: ok. 3 passed; 0 failed
```

Tests can stand next to the code they check or in a file of their own, as here. A test that calls
something that can fail says `Raises`, like any function, and an error that comes out of it counts
as a failure.

Look at the last test. If `median` returns normally, the line after it is reached, and
`assert False` always fails. That is how you test that something is refused.

## Floats in tests

Chapter 3 showed that `0.1 + 0.2` is not quite `0.3`. A test that asks for exact equality of floats
fails for no good reason. Ask whether the answer is close enough:

File `orbit/main.byn`:

```python
from math import pi, sqrt


def orbital_period(radius: f64) -> f64:
    """The time for one orbit around the Earth, in seconds, at `radius` meters from its center."""
    return 2.0 * pi * sqrt(radius ** 3 / 3.986004418e14)


def close(a: f64, b: f64, tolerance: f64) -> bool:
    return abs(a - b) <= tolerance


@test
def test_geostationary():
    # A satellite at this distance stays above one place: one orbit per turn of the Earth.
    assert close(orbital_period(42164000.0), 86164.0, 5.0)


@test
def test_farther_is_slower():
    assert orbital_period(8.0e6) > orbital_period(7.0e6)
```

```text
$ baryon test orbit
running 2 tests
test main.test_geostationary ... ok
test main.test_farther_is_slower ... ok

test result: ok. 2 passed; 0 failed
```

The second test is of a useful kind. It does not know the right answer. It knows something that must
be true of any right answer: a wider orbit takes longer. Other examples are that a sorted list has
the same length as before, that converting there and back gives the original value, and that a total
does not depend on the order.

## Writing the test first

Try this once. Before you write a function, write a test for it. You are forced to decide what the
function should do before you think about how. Suppose a function makes initials of a name. What
should it do with small letters, with two spaces, with no name at all? The test says so:

File `initials/main.byn`:

```python
def initials(name: str) -> str:
    return ""


@test
def test_initials():
    assert initials("") == ""
    assert initials("Ada Lovelace") == "A.L."
    assert initials("ada  lovelace ") == "A.L."
```

```text
$ baryon test initials
running 1 test
test main.test_initials ... FAILED

failures:

---- main.test_initials ----
panic: assertion failed: initials("Ada Lovelace") == "A.L."
  --> main.byn:8:5
backtrace, most recent call last:
  ...

test result: FAILED. 0 passed; 1 failed
```

The function is only a stand-in, and the test fails, as it should. A test that you have never seen
fail may be testing nothing. Now write the function until the test passes:

File `initials/main.byn`:

```python
def initials(name: str) -> str:
    return "".join([word[0].upper() + "." for word in name.split()])


@test
def test_initials():
    assert initials("") == ""
    assert initials("Ada Lovelace") == "A.L."
    assert initials("ada  lovelace ") == "A.L."
```

```text
$ baryon test initials
running 1 test
test main.test_initials ... ok

test result: ok. 1 passed; 0 failed
```

When it passes, you are done. `split()` treats any run of spaces as one, which is what the third
line asked for.

## How do I run only some of the tests?

**Problem.** There are fifty tests, and you are working on one thing.

**Solution.** `-k` and a part of the name:

```text
$ baryon test -k centuries leap
running 1 test
test main.test_centuries ... ok

test result: ok. 1 passed; 0 failed; 1 filtered out
```

**Discussion.** Run all of them before you stop for the day. The failures that surprise you are the
ones far from where you were working.

## How do I test a program that prints?

**Problem.** The interesting part of the program is what it prints, and a test cannot see that.

**Solution.** Let a function make the text and another print it. Test the first:

File `table/main.byn`:

```python
def row(name: str, amount: f64) -> str:
    return f"{name:<8}{amount:>8.2f}"


def main():
    print(row("bread", 7.2))
    print(row("milk", 2.3))


@test
def test_row():
    assert row("milk", 2.3) == "milk        2.30"
    assert len(row("bread", 1234.5)) == 16
```

```text
$ baryon test table
running 1 test
test main.test_row ... ok

test result: ok. 1 passed; 0 failed
```

**Discussion.** The same idea helps with files. The functions that calculate take and return values,
and only a thin layer around them touches the outside world. That layer is too simple to be wrong,
and everything else can be tested.

## What you learned

- `@test` marks a test, `assert` says what must be true, and `baryon test` runs them all.
- Test an ordinary case, the edges, past bugs, and what should be refused.
- Compare floats with a tolerance.
- Functions that return values are easy to test. Functions that print are not.

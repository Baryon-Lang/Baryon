# Everyday built-in functions

Python's small built-in functions that have no chapter of their own. They need no import, and they
give what Python gives, but where this page says otherwise. The rest are described with what they
work on: `sum`, `min`, `max` and `sorted` with [lists](collection-types.md#lists), `round` with
[numbers](types.md#rounding), `enumerate`, `zip` and `reversed` with
[loops](syntax.md#enumerate-zip-and-reversed), and `open` and `input` with
[files](files-and-processes.md).

## `str`

`str(x)` is the text of `x`, the same text that `print(x)` writes:

```python
def main():
    price = 1.5
    print("It costs " + str(price) + " euros")  # It costs 1.5 euros
    print(len(str(2026)))                       # 4
    print(", ".join([str(n) for n in [1, 2]]))  # 1, 2
```

`x` may be any value `print` writes: a number, a `bool`, `None`, text, a list, a tuple, a `dict`,
an array, a struct, an enum member, a quantity with its unit, a `Path` or a frame.
[What `print` writes for each value](syntax.md#what-print-writes-for-each-value) lists them. `x` is
only read, so it stays usable. An f-string, `f"It costs {price} euros"`, says the same with fewer
quotes, and can choose the number of digits.

`str(f)` of an open file is a compile error that says to write `f.read()`, and so is `str` of a
function. `str()` with nothing in the brackets is an error too: write `""`.

## `any` and `all`

`any(values)` is `True` when at least one of the values is `True`, and `all(values)` when every one
is. Give them a list or a rank-1 array of `bool`s, or a generator, the test written once with a
loop beside it:

```python
def main():
    masses = [0.8, 1.4, 21.0]
    print(any(mass > 8.0 for mass in masses))  # True
    print(all(mass > 1.0 for mass in masses))  # False
    print(any([False, False]), all([True]))    # False True
```

- **They stop early.** `any` stops at the first `True` and `all` at the first `False`, as in Python,
  so the tests after it do not run. A whole array is read to its end, several elements at a time.
- **With no values,** `any` is `False` and `all` is `True`.
- **The values must be `bool`s.** Python also counts a number that is not zero, and text that is not
  empty, as true. Here you write the test that you mean, `any(n != 0 for n in counts)`, as in an
  `if`.
- An array of rank 2 or more has the methods [`a.any()` and `a.all()`](array-methods.md#methods).

## Generators in `sum`, `any` and `all`

A generator is a list comprehension without the square brackets. `sum`, `any` and `all` take one as
their first argument, and use each value as the loop makes it. No list is built, so the sum of a
billion terms needs no memory:

```python
def main():
    xs = [3.0, 4.0]
    print(sum(x * x for x in xs))                          # 25.0
    print(sum(1 for x in xs if x > 3.5))                   # 1
    print(sum(x > 3.5 for x in xs))                        # 1
    print(sum(i * j for i in range(4) for j in range(i)))  # 11
    print(sum((x for x in xs), 10.0))                      # 17.0
```

- **The loops** are those of a [list comprehension](collection-types.md#lists): any number of `for`
  clauses and `if` conditions, over what a comprehension loops over.
- **`sum` adds** as it adds a [list's elements](collection-types.md#lists), so
  `sum(f(x) for x in xs)` and `sum([f(x) for x in xs])` are equal bit for bit, and equal to
  CPython's. Of `bool`s it counts the `True`s.
- **A start** follows the generator, which then needs brackets of its own, as in Python. The start
  may not call a function: compute it on the line before.
- **Anywhere else** a generator is a compile error, so it cannot be stored in a variable or given to
  another function. Write a list comprehension there.
